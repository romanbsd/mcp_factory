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

use crate::error::ProxyError;
use rmcp::task_manager::TaskFuture;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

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

/// rmcp sweeps all retained entries on every lookup. Isolating managers lets
/// admission count running tasks in one sweep without copying any results.
#[derive(Default)]
pub(crate) struct TaskSessions {
    table: Mutex<SessionTable>,
}

#[derive(Default)]
struct SessionTable {
    sessions: HashMap<SessionId, Arc<SessionTasks>>,
    last_sweep: Option<Instant>,
}

#[derive(Default)]
struct SessionTasks {
    manager: TaskManager,
    // Serialize the check and spawn only within this session.
    admission: Mutex<Retention>,
}

#[derive(Default)]
struct Retention {
    longest_ttl: Duration,
    idle_since: Option<Instant>,
}

impl SessionTasks {
    fn expired(&mut self, now: Instant) -> bool {
        let state = self
            .admission
            .get_mut()
            .unwrap_or_else(|err| err.into_inner());
        // A TTL can start again when the last operation becomes terminal,
        // including when rmcp first observes an overdue running task. Only
        // start the retention clock after observing an idle manager.
        if self.manager.running_task_count() != 0 {
            state.idle_since = None;
            return false;
        }
        let idle = *state.idle_since.get_or_insert_with(Instant::now);
        now.saturating_duration_since(idle) >= state.longest_ttl
    }
}

impl SessionTable {
    fn sweep(&mut self, now: Instant) {
        // Amortize cleanup across admissions. Never detach a manager while a
        // caller holds a reference to it between lookup and registration.
        if self
            .last_sweep
            .is_some_and(|last| now.duration_since(last) < Duration::from_secs(30))
        {
            return;
        }
        self.last_sweep = Some(now);
        self.sessions
            .retain(|_, session| Arc::get_mut(session).is_none_or(|tasks| !tasks.expired(now)));
    }
}

impl TaskSessions {
    fn session(&self, owner: &SessionId) -> Arc<SessionTasks> {
        let mut table = self.table.lock().unwrap_or_else(|err| err.into_inner());
        table.sweep(Instant::now());
        if let Some(session) = table.sessions.get(owner) {
            return session.clone();
        }
        let session = Arc::new(SessionTasks::default());
        table.sessions.insert(owner.clone(), session.clone());
        session
    }

    pub(crate) fn manager(&self, owner: &SessionId) -> Option<TaskManager> {
        let table = self.table.lock().unwrap_or_else(|err| err.into_inner());
        table
            .sessions
            .get(owner)
            .map(|session| session.manager.clone())
    }

    fn with_admission<R>(
        &self,
        owner: &SessionId,
        check: impl FnOnce(&TaskManager, usize, &mut Retention) -> R,
    ) -> R {
        let session = self.session(owner);
        let mut state = session
            .admission
            .lock()
            .unwrap_or_else(|err| err.into_inner());
        check(
            &session.manager,
            session.manager.running_task_count(),
            &mut state,
        )
    }

    pub(crate) fn spawn(
        &self,
        owner: &SessionId,
        limit: usize,
        options: TaskOptions,
        start: impl FnOnce(TaskContext) -> TaskFuture,
    ) -> Result<Task, ProxyError> {
        self.with_admission(owner, |manager, in_flight, state| {
            if in_flight >= limit {
                return Err(ProxyError::Validation(format!(
                    "too many in-flight tasks for this session (limit {limit})"
                )));
            }
            let ttl = options
                .ttl_ms
                .map(Duration::from_millis)
                .unwrap_or(Duration::MAX);
            state.longest_ttl = state.longest_ttl.max(ttl);
            state.idle_since = None;
            Ok(manager.spawn(options, start))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::model::{CallToolResult, ContentBlock};

    #[tokio::test]
    async fn admission_is_scoped_and_keeps_terminal_results() {
        let sessions = TaskSessions::default();
        let owner = SessionId::stdio();
        let other = SessionId::new("other");
        let pending = |_| Box::pin(std::future::pending()) as TaskFuture;
        let task = sessions
            .spawn(&owner, 1, TaskOptions::default(), pending)
            .unwrap();
        assert!(sessions
            .spawn(&owner, 1, TaskOptions::default(), pending)
            .is_err());
        let finished = sessions
            .spawn(&other, 1, TaskOptions::default(), |_| {
                Box::pin(async { Ok(CallToolResult::success(vec![])) })
            })
            .unwrap();
        let manager = sessions.manager(&other).unwrap();
        tokio::task::yield_now().await;
        assert!(manager.get_task(&task.task_id).is_err());
        assert_eq!(manager.running_task_count(), 0);
        sessions
            .spawn(&other, 1, TaskOptions::default(), pending)
            .unwrap();
        assert!(manager
            .get_task(&finished.task_id)
            .unwrap()
            .status()
            .is_terminal());
        sessions.manager(&owner).unwrap().shutdown();
        manager.shutdown();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn concurrent_admission_respects_each_sessions_limit() {
        let sessions = Arc::new(TaskSessions::default());
        let mut calls = tokio::task::JoinSet::new();
        for index in 0..32 {
            let sessions = sessions.clone();
            calls.spawn(async move {
                let owner = SessionId::new(format!("session-{}", index % 2));
                sessions.spawn(&owner, 4, TaskOptions::default(), |_| {
                    Box::pin(std::future::pending())
                })
            });
        }
        let mut admitted = 0;
        while let Some(result) = calls.join_next().await {
            match result.unwrap() {
                Ok(_) => admitted += 1,
                Err(ProxyError::Validation(_)) => (),
                Err(error) => panic!("unexpected admission error: {error}"),
            }
        }
        assert_eq!(admitted, 8);
        for id in ["session-0", "session-1"] {
            let manager = sessions.manager(&SessionId::new(id)).unwrap();
            assert_eq!(manager.running_task_count(), 4);
            manager.shutdown();
        }
    }

    #[tokio::test]
    async fn idle_session_sweep_respects_result_retention() {
        let sessions = TaskSessions::default();
        let id = SessionId::stdio();
        let task = sessions
            .spawn(&id, 1, TaskOptions::default(), |_| {
                Box::pin(async { Ok(CallToolResult::success(vec![])) })
            })
            .unwrap();
        tokio::task::yield_now().await;
        let now = Instant::now() + Duration::from_secs(31);
        sessions.table.lock().unwrap().sweep(now);
        assert!(sessions
            .manager(&id)
            .unwrap()
            .get_task(&task.task_id)
            .is_ok());
        sessions
            .table
            .lock()
            .unwrap()
            .sweep(now + Duration::from_secs(3600));
        assert!(sessions.manager(&id).is_none());
    }

    #[tokio::test]
    async fn sweep_preserves_pinned_sessions_and_unlimited_results() {
        let sessions = TaskSessions::default();
        let id = SessionId::stdio();
        let pinned = sessions.session(&id);
        let now = Instant::now() + Duration::from_secs(31);
        sessions.table.lock().unwrap().sweep(now);
        assert!(Arc::ptr_eq(&pinned, &sessions.session(&id)));
        drop(pinned);
        let task = sessions
            .spawn(&id, 1, TaskOptions::new().with_ttl_ms(None), |_| {
                Box::pin(async { Ok(CallToolResult::success(vec![])) })
            })
            .unwrap();
        tokio::task::yield_now().await;
        for seconds in [60, 3600] {
            sessions
                .table
                .lock()
                .unwrap()
                .sweep(now + Duration::from_secs(seconds));
        }
        assert!(sessions
            .manager(&id)
            .unwrap()
            .get_task(&task.task_id)
            .is_ok());
    }

    // cargo test -p mcp-factory-core --release --lib bench_task_admission -- --ignored --nocapture
    #[tokio::test]
    #[ignore = "manual task admission benchmark"]
    async fn bench_task_admission() {
        for sessions in [1, 8] {
            for retained in [16, 128, 512] {
                let registry = TaskSessions::default();
                let sessions: Vec<_> = (0..sessions)
                    .map(|i| SessionId::new(format!("bench-{i}")))
                    .collect();

                for index in 0..retained {
                    let session = registry.session(&sessions[index % sessions.len()]);
                    session.manager.spawn(TaskOptions::default(), move |_| {
                        Box::pin(async move {
                            if index < 8 {
                                std::future::pending::<()>().await;
                            }
                            Ok(CallToolResult::success(vec![ContentBlock::text(
                                "x".repeat(4096),
                            )]))
                        })
                    });
                }
                while sessions
                    .iter()
                    .map(|id| registry.manager(id).unwrap().running_task_count())
                    .sum::<usize>()
                    > 8
                {
                    tokio::task::yield_now().await;
                }

                let measure = |index: usize| {
                    let owner = &sessions[index % sessions.len()];
                    let start = Instant::now();
                    let count = registry.with_admission(owner, |_, count, _| count);
                    let elapsed = start.elapsed();
                    assert_eq!(count, 8 / sessions.len());
                    elapsed
                };
                for index in 0..5 {
                    measure(index);
                }
                let mut samples: Vec<Duration> = (0..51).map(measure).collect();
                samples.sort_unstable();
                println!(
                    "sessions={} retained={retained} median={:?} p95={:?}",
                    sessions.len(),
                    samples[25],
                    samples[48]
                );
                for id in &sessions {
                    registry.manager(id).unwrap().shutdown();
                }
            }
        }
    }
}
