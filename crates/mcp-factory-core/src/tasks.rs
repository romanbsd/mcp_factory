//! SEP-2663 task lifecycle (`io.modelcontextprotocol/tasks`).
//!
//! A provider opts a tool in with [`TaskSpec`]; when the client declared the
//! extension, the server returns a `CreateTaskResult` and runs the call through
//! rmcp's [`TaskManager`], answering `tasks/get`, `tasks/update` and
//! `tasks/cancel` from the same manager.
//!
//! Tasks live in this process. A restart loses them, which is acceptable for a
//! local stdio server; a horizontally scaled HTTP deployment would need a
//! durable store behind the same interface.

use std::collections::HashMap;

use crate::resources::SessionId;

pub use rmcp::model::{
    CancelTaskParams, CreateTaskResult, GetTaskParams, GetTaskResult, Task, UpdateTaskParams,
};
pub use rmcp::task_manager::{TaskContext, TaskExit, TaskManager, TaskOptions};

/// Whether a tool may run as a background task.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskMode {
    /// The call always runs inline; the tool is not task-eligible.
    #[default]
    Forbidden,
    /// Run as a task when the client declared the extension, inline otherwise.
    Optional,
    /// Only run as a task. A client that did not declare the extension gets a
    /// missing-capability error instead of a silent foreground run.
    Required,
}

/// Per-tool task configuration.
///
/// The default TTL is rmcp's five minutes, which is shorter than many
/// background operations. The TTL also bounds execution: once it elapses, the
/// next task operation aborts the running work and records the task as
/// `failed`. Choose a TTL that exceeds the expected runtime. `build` rejects a
/// TTL of zero.
#[derive(Clone, Debug)]
pub struct TaskSpec {
    pub mode: TaskMode,
    pub options: TaskOptions,
}

impl Default for TaskSpec {
    fn default() -> Self {
        Self {
            mode: TaskMode::Forbidden,
            options: TaskOptions::default(),
        }
    }
}

impl TaskSpec {
    pub fn optional() -> Self {
        Self {
            mode: TaskMode::Optional,
            ..Self::default()
        }
    }

    pub fn required() -> Self {
        Self {
            mode: TaskMode::Required,
            ..Self::default()
        }
    }

    /// How long the task stays resolvable, counted from creation. rmcp's
    /// default is five minutes; a cold full sync needs more.
    pub fn with_ttl_ms(mut self, ttl_ms: u64) -> Self {
        self.options = self.options.with_ttl_ms(ttl_ms);
        self
    }

    pub fn with_poll_interval_ms(mut self, poll_interval_ms: u64) -> Self {
        self.options = self.options.with_poll_interval_ms(poll_interval_ms);
        self
    }

    pub fn with_status_message(mut self, message: impl Into<String>) -> Self {
        self.options = self.options.with_status_message(message);
        self
    }

    pub fn is_enabled(&self) -> bool {
        self.mode != TaskMode::Forbidden
    }
}

/// Prune expired owners and count running tasks for this session. The caller
/// holds the ownership lock through the limit check and task registration.
pub(crate) fn count_in_flight(
    manager: &TaskManager,
    owners: &mut HashMap<String, SessionId>,
    owner: &SessionId,
) -> usize {
    // rmcp get_task sweeps the manager and copies the payload. Do that
    // once per retained id, including for sessions that never poll again.
    let mut in_flight = 0;
    owners.retain(|id, session| {
        let Ok(task) = manager.get_task(id) else {
            return false;
        };
        if session == owner && !task.status().is_terminal() {
            in_flight += 1;
        }
        true
    });
    in_flight
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::{CallToolResult, ContentBlock};
    use std::time::{Duration, Instant};

    #[tokio::test]
    async fn admission_keeps_completed_tasks_and_prunes_missing_owners() {
        let manager = TaskManager::new();
        let owner = SessionId::stdio();
        let other = SessionId::new("other");
        let finished = manager.spawn(TaskOptions::default(), |_| {
            Box::pin(async { Ok(CallToolResult::success(vec![])) })
        });
        let running = manager.spawn(TaskOptions::default(), |_| Box::pin(std::future::pending()));
        while manager.running_task_count() > 1 {
            tokio::task::yield_now().await;
        }
        let mut owners = HashMap::from([
            (finished.task_id.clone(), owner.clone()),
            (running.task_id.clone(), other.clone()),
            ("expired".into(), other.clone()),
        ]);
        assert_eq!(count_in_flight(&manager, &mut owners, &owner), 0);
        assert_eq!(count_in_flight(&manager, &mut owners, &other), 1);
        assert_eq!(owners.len(), 2);
        assert_eq!(owners.get(&finished.task_id), Some(&owner));
        assert_eq!(owners.get(&running.task_id), Some(&other));
        manager.shutdown();
    }

    // cargo test -p mcp-factory-core --release --lib bench_task_admission -- --ignored --nocapture
    #[tokio::test]
    #[ignore = "manual task admission benchmark"]
    async fn bench_task_admission() {
        for retained in [16, 128, 512] {
            let manager = TaskManager::new();
            let owner = SessionId::stdio();
            let mut owners = HashMap::new();
            for index in 0..retained {
                let task = manager.spawn(TaskOptions::default(), move |_| {
                    Box::pin(async move {
                        if index < 8 {
                            std::future::pending::<()>().await;
                        }
                        Ok(CallToolResult::success(vec![ContentBlock::text(
                            "x".repeat(4096),
                        )]))
                    })
                });
                owners.insert(task.task_id, owner.clone());
            }
            while manager.running_task_count() > 8 {
                tokio::task::yield_now().await;
            }

            let owners = std::sync::Mutex::new(owners);
            let measure = || {
                let start = Instant::now();
                let count = count_in_flight(&manager, &mut owners.lock().unwrap(), &owner);
                let elapsed = start.elapsed();
                assert_eq!(count, 8);
                elapsed
            };
            for _ in 0..5 {
                measure();
            }
            let mut samples: Vec<Duration> = (0..51).map(|_| measure()).collect();
            samples.sort_unstable();
            println!(
                "retained={retained} median={:?} p95={:?}",
                samples[25], samples[48]
            );
            manager.shutdown();
        }
    }
}
