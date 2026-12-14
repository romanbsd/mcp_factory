use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use rmcp::model::{
    ElicitRequestParams, ElicitationAction, ElicitationSchema, ElicitationSchemaBuilder,
};
use rmcp::service::{ElicitationMode, RequestContext, RoleServer};
use serde_json::Value;

use crate::error::ProxyError;
use crate::tools::{ToolHints, ToolResult};
use rmcp::task_manager::TaskContext;
use tokio_util::sync::CancellationToken;

/// Internal capabilities exposed to handwritten orchestration tools.
/// Read-only calls and response streams require read-only operations; mutations
/// additionally require a mutating caller and the runtime's safety permission.
#[async_trait]
pub trait OperationInvoker: Send + Sync {
    async fn invoke_read_only(
        &self,
        name: &str,
        arguments: Value,
    ) -> Result<ToolResult, ProxyError>;

    /// Open a generated read-only REST response for bounded binary/report processing.
    /// Implementations retain schema validation and read-only enforcement.
    async fn stream_read_only(
        &self,
        name: &str,
        _arguments: Value,
    ) -> Result<reqwest::Response, ProxyError> {
        Err(ProxyError::Validation(format!(
            "streaming read-only operation unavailable: {name}"
        )))
    }

    /// Invoke any generated tool, including ones that change upstream state.
    /// The server grants this only to custom tools that are not themselves
    /// declared read-only; every other invoker refuses.
    async fn invoke_mutating(
        &self,
        name: &str,
        _arguments: Value,
    ) -> Result<ToolResult, ProxyError> {
        Err(ProxyError::Validation(format!(
            "read-only custom tools may not invoke mutating tools: {name}"
        )))
    }
}

/// Async implementation for a handwritten MCP tool.
#[async_trait]
pub trait CustomToolHandler: Send + Sync {
    async fn call(
        &self,
        invoker: &dyn OperationInvoker,
        arguments: Value,
    ) -> Result<ToolResult, ProxyError>;
}

/// Metadata and implementation for one handwritten MCP tool.
#[derive(Clone)]
pub struct CustomToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub hints: ToolHints,
    pub handler: Arc<dyn CustomToolHandler>,
}

/// What a tool call may ask the client to do.
#[derive(Debug, Clone, PartialEq)]
pub enum ElicitationOutcome {
    /// The client accepted and returned data matching the requested schema.
    /// `Value::Null` means the client accepted without sending content.
    Accepted(Value),
    /// The user declined; the operation should stop without treating it as an error.
    Declined,
    /// The user cancelled the whole operation.
    Cancelled,
    /// The client did not declare the elicitation capability.
    Unsupported,
}

/// Cancellation token for a task-backed call, cancelled by `tasks/cancel`.
///
/// Deliberately not tied to the originating request: that request's token is
/// cancelled as soon as the task handle is returned, and a task outlives it.
pub(crate) struct TaskCancellation {
    token: CancellationToken,
    watcher: tokio::task::JoinHandle<()>,
}

impl TaskCancellation {
    pub(crate) fn token(&self) -> CancellationToken {
        self.token.clone()
    }
}

// Abort on drop so the watcher stops however the call ends: normal return,
// handler panic, or the future being dropped when the manager aborts the task.
impl Drop for TaskCancellation {
    fn drop(&mut self) {
        self.watcher.abort();
    }
}

pub(crate) fn task_cancellation(task: &TaskContext) -> TaskCancellation {
    let token = CancellationToken::new();
    // The handle reaches the client before this future is polled, so a
    // `tasks/cancel` may already have landed; the watcher's first await would
    // otherwise only see future changes.
    if task.is_cancel_requested() {
        token.cancel();
    }
    let task_ct = task.clone();
    let out = token.clone();
    let watcher = tokio::spawn(async move {
        task_ct.cancelled().await;
        out.cancel();
    });
    TaskCancellation { token, watcher }
}

/// Per-call context handed to [`ContextualToolHandler`].
///
/// Wraps the runtime request so a tool can check cancellation, report progress,
/// and (when the client declared the capability) ask the user for confirmation
/// without any server-specific types.
pub struct ToolContext {
    request: RequestContext<RoleServer>,
    cancellation: CancellationToken,
    task: Option<TaskContext>,
}

impl ToolContext {
    pub fn new(request: RequestContext<RoleServer>) -> Self {
        let cancellation = request.ct.clone();
        Self {
            request,
            cancellation,
            task: None,
        }
    }

    /// Context for a call running as a task. Cancellation observes
    /// `tasks/cancel` only: the originating request ends when the handle is
    /// returned, so wiring its token in would abort every task immediately.
    pub(crate) fn for_task(
        request: RequestContext<RoleServer>,
        cancellation: CancellationToken,
        task: TaskContext,
    ) -> Self {
        Self {
            request,
            cancellation,
            task: Some(task),
        }
    }

    pub fn peer(&self) -> &rmcp::service::Peer<RoleServer> {
        &self.request.peer
    }

    pub fn request_id(&self) -> &rmcp::model::RequestId {
        &self.request.id
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancellation.is_cancelled()
    }

    /// Cancellation for the current call.
    ///
    /// Inline: cancelled when the client cancels the request. Task-backed: the
    /// originating request has already finished, so this observes
    /// `tasks/cancel` only — a disconnect does not stop the task.
    pub fn cancellation(&self) -> tokio_util::sync::CancellationToken {
        self.cancellation.clone()
    }

    /// The task this call is running as, if any.
    ///
    /// A handler can report progress text and observe cooperative cancellation
    /// through it. Returning normally still settles a cancelled task as
    /// completed, per SEP-2663.
    pub fn task(&self) -> Option<&TaskContext> {
        self.task.as_ref()
    }

    /// Update the task's status message; a no-op for an inline call.
    pub fn report_status(&self, message: impl Into<String>) {
        if let Some(task) = &self.task {
            task.set_status_message(message);
        }
    }

    /// True only when the client accepts the form mode this crate sends.
    pub fn supports_elicitation(&self) -> bool {
        self.request
            .peer
            .supported_elicitation_modes()
            .contains(&ElicitationMode::Form)
    }

    /// Ask the user to confirm or fill a form described by `schema`.
    ///
    /// Returns [`ElicitationOutcome::Unsupported`] when the client did not
    /// declare elicitation, so a caller can keep a documented
    /// explicit-parameter fallback instead of failing.
    pub async fn elicit(
        &self,
        message: impl Into<String>,
        schema: ElicitationSchema,
    ) -> Result<ElicitationOutcome, ProxyError> {
        if !self.supports_elicitation() {
            return Ok(ElicitationOutcome::Unsupported);
        }
        let result = self
            .request
            .peer
            .create_elicitation(ElicitRequestParams::FormElicitationParams {
                meta: None,
                message: message.into(),
                requested_schema: schema,
            })
            .await
            .map_err(|error| ProxyError::Other(format!("elicitation failed: {error}")))?;
        let outcome = match result.action {
            ElicitationAction::Accept => {
                ElicitationOutcome::Accepted(result.content.unwrap_or(Value::Null))
            }
            ElicitationAction::Decline => ElicitationOutcome::Declined,
            ElicitationAction::Cancel => ElicitationOutcome::Cancelled,
            _ => {
                return Err(ProxyError::Other(
                    "client returned an unknown elicitation action".into(),
                ))
            }
        };
        Ok(outcome)
    }
}

/// One-field confirmation schema: `{"confirm": true}`.
pub fn confirmation_schema() -> Result<ElicitationSchema, ProxyError> {
    ElicitationSchemaBuilder::new()
        .required_bool("confirm")
        .title("Confirm")
        .build()
        .map_err(|error| ProxyError::Config(format!("invalid confirmation schema: {error}")))
}

/// Async implementation for a handwritten MCP tool that needs request context.
#[async_trait]
pub trait ContextualToolHandler: Send + Sync {
    async fn call(
        &self,
        context: &ToolContext,
        invoker: &dyn OperationInvoker,
        arguments: Value,
    ) -> Result<ToolResult, ProxyError>;
}

/// Metadata and implementation for one context-aware handwritten tool.
#[derive(Clone)]
pub struct ContextualToolSpec {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub hints: ToolHints,
    pub handler: Arc<dyn ContextualToolHandler>,
}

/// Compile the input schema and validate the declared output schema once, so a
/// registration-time mistake fails before any tool is listed.
fn compile_validator(
    name: &str,
    input_schema: &Value,
    hints: &ToolHints,
) -> Result<jsonschema::Validator, ProxyError> {
    let validator = jsonschema::validator_for(input_schema).map_err(|error| {
        ProxyError::Validation(format!("invalid schema for tool {name}: {error}"))
    })?;
    if let Some(output_schema) = &hints.output_schema {
        if !output_schema.is_object() {
            return Err(ProxyError::Validation(format!(
                "invalid output schema for tool {name}: output_schema must be an object"
            )));
        }
        jsonschema::validator_for(output_schema).map_err(|error| {
            ProxyError::Validation(format!("invalid output schema for tool {name}: {error}"))
        })?;
    }
    Ok(validator)
}

#[derive(Default)]
pub(crate) struct CustomToolRegistry {
    tools: HashMap<String, CustomToolSpec>,
    contextual: HashMap<String, ContextualToolSpec>,
    validators: HashMap<String, jsonschema::Validator>,
}

impl CustomToolRegistry {
    /// Reject duplicates and store the compiled validator; the caller then
    /// inserts the spec into its own map.
    fn admit(
        &mut self,
        name: &str,
        input_schema: &Value,
        hints: &ToolHints,
    ) -> Result<(), ProxyError> {
        if self.contains(name) {
            return Err(ProxyError::DuplicateTool(name.to_string()));
        }
        let validator = compile_validator(name, input_schema, hints)?;
        self.validators.insert(name.to_string(), validator);
        Ok(())
    }

    pub(crate) fn register(&mut self, tool: CustomToolSpec) -> Result<(), ProxyError> {
        self.admit(&tool.name, &tool.input_schema, &tool.hints)?;
        self.tools.insert(tool.name.clone(), tool);
        Ok(())
    }

    pub(crate) fn register_many(
        &mut self,
        tools: impl IntoIterator<Item = CustomToolSpec>,
    ) -> Result<(), ProxyError> {
        for tool in tools {
            self.register(tool)?;
        }
        Ok(())
    }

    pub(crate) fn register_contextual_many(
        &mut self,
        tools: impl IntoIterator<Item = ContextualToolSpec>,
    ) -> Result<(), ProxyError> {
        for tool in tools {
            self.register_contextual(tool)?;
        }
        Ok(())
    }

    pub(crate) fn register_contextual(
        &mut self,
        tool: ContextualToolSpec,
    ) -> Result<(), ProxyError> {
        self.admit(&tool.name, &tool.input_schema, &tool.hints)?;
        self.contextual.insert(tool.name.clone(), tool);
        Ok(())
    }

    pub(crate) fn validate(&self, name: &str, arguments: &Value) -> Result<(), ProxyError> {
        if let Some(validator) = self.validators.get(name) {
            validator.validate(arguments).map_err(|error| {
                ProxyError::Validation(format!("invalid arguments for {name}: {error}"))
            })?;
        }
        Ok(())
    }

    pub(crate) fn get(&self, name: &str) -> Option<&CustomToolSpec> {
        self.tools.get(name)
    }

    pub(crate) fn get_contextual(&self, name: &str) -> Option<&ContextualToolSpec> {
        self.contextual.get(name)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &CustomToolSpec> {
        self.tools.values()
    }

    pub(crate) fn iter_contextual(&self) -> impl Iterator<Item = &ContextualToolSpec> {
        self.contextual.values()
    }

    pub(crate) fn len(&self) -> usize {
        self.tools.len() + self.contextual.len()
    }

    pub(crate) fn contains(&self, name: &str) -> bool {
        self.tools.contains_key(name) || self.contextual.contains_key(name)
    }

    pub(crate) fn retain(&mut self, mut keep: impl FnMut(&str) -> bool) {
        self.tools.retain(|name, _| keep(name));
        self.contextual.retain(|name, _| keep(name));
        let tools = &self.tools;
        let contextual = &self.contextual;
        self.validators
            .retain(|name, _| tools.contains_key(name) || contextual.contains_key(name));
    }
}

/// Compatibility name for existing extension implementations.
pub use OperationInvoker as ReadOnlyToolInvoker;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct NoopHandler;

    #[async_trait]
    impl CustomToolHandler for NoopHandler {
        async fn call(
            &self,
            _invoker: &dyn OperationInvoker,
            _arguments: Value,
        ) -> Result<ToolResult, ProxyError> {
            Ok(ToolResult::text("ok"))
        }
    }

    fn spec(hints: ToolHints) -> CustomToolSpec {
        CustomToolSpec {
            name: "custom".to_string(),
            description: "c".to_string(),
            input_schema: json!({"type": "object"}),
            hints,
            handler: Arc::new(NoopHandler),
        }
    }

    #[test]
    fn non_object_output_schema_fails_registration() {
        let mut registry = CustomToolRegistry::default();
        let err = registry
            .register(spec(ToolHints {
                output_schema: Some(json!("not-an-object")),
                ..Default::default()
            }))
            .unwrap_err();
        assert!(matches!(err, ProxyError::Validation(_)));
        assert_eq!(registry.len(), 0);
    }

    #[test]
    fn valid_output_schema_registers() {
        let mut registry = CustomToolRegistry::default();
        registry
            .register(spec(ToolHints {
                output_schema: Some(json!({"type": "object"})),
                ..Default::default()
            }))
            .unwrap();
        assert_eq!(registry.len(), 1);
    }
}
