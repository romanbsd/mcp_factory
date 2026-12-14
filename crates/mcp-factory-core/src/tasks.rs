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
