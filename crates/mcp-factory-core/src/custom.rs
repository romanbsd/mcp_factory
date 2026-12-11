use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use rmcp::model::{
    ElicitRequestParams, ElicitationAction, ElicitationSchema, ElicitationSchemaBuilder,
};
use rmcp::service::{RequestContext, RoleServer};
use serde_json::Value;

use crate::error::ProxyError;
use crate::tools::{ToolHints, ToolResult};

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
    Accepted(Value),
    /// The user declined; the operation should stop without treating it as an error.
    Declined,
    /// The user cancelled the whole operation.
    Cancelled,
}

/// Per-call context handed to [`ContextualToolHandler`].
///
/// Wraps the runtime request so a tool can check cancellation, report progress,
/// and (when the client declared the capability) ask the user for confirmation
/// without any server-specific types.
pub struct ToolContext {
    request: RequestContext<RoleServer>,
}

impl ToolContext {
    pub fn new(request: RequestContext<RoleServer>) -> Self {
        Self { request }
    }

    pub fn peer(&self) -> &rmcp::service::Peer<RoleServer> {
        &self.request.peer
    }

    pub fn request_id(&self) -> &rmcp::model::RequestId {
        &self.request.id
    }

    pub fn is_cancelled(&self) -> bool {
        self.request.ct.is_cancelled()
    }

    pub fn cancellation(&self) -> tokio_util::sync::CancellationToken {
        self.request.ct.clone()
    }

    pub fn supports_elicitation(&self) -> bool {
        !self.request.peer.supported_elicitation_modes().is_empty()
    }

    /// Ask the user to confirm or fill a form described by `schema`.
    ///
    /// Returns `Unsupported` when the client did not declare elicitation, so a
    /// caller can keep a documented explicit-parameter fallback instead of
    /// failing.
    pub async fn elicit(
        &self,
        message: impl Into<String>,
        schema: ElicitationSchema,
    ) -> Result<ElicitationOutcome, ProxyError> {
        if !self.supports_elicitation() {
            return Err(ProxyError::Validation(
                "this client does not support elicitation".into(),
            ));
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
                ElicitationOutcome::Accepted(result.content.unwrap_or(Value::Bool(true)))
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
pub fn confirmation_schema() -> ElicitationSchema {
    ElicitationSchemaBuilder::new()
        .required_bool("confirm")
        .title("Confirm")
        .build()
        .expect("confirmation schema is valid")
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

#[derive(Default)]
pub(crate) struct CustomToolRegistry {
    tools: HashMap<String, CustomToolSpec>,
    contextual: HashMap<String, ContextualToolSpec>,
    validators: HashMap<String, jsonschema::Validator>,
}

impl CustomToolRegistry {
    pub(crate) fn register(&mut self, tool: CustomToolSpec) -> Result<(), ProxyError> {
        if self.tools.contains_key(&tool.name) {
            return Err(ProxyError::DuplicateTool(tool.name.clone()));
        }
        let validator = jsonschema::validator_for(&tool.input_schema).map_err(|error| {
            ProxyError::Validation(format!("invalid schema for tool {}: {error}", tool.name))
        })?;
        // Validate a declared output schema the same way as the input schema so a
        // non-object or malformed output_schema fails registration, not later
        // during list_tools discovery.
        if let Some(output_schema) = &tool.hints.output_schema {
            if !output_schema.is_object() {
                return Err(ProxyError::Validation(format!(
                    "invalid output schema for tool {}: output_schema must be an object",
                    tool.name
                )));
            }
            jsonschema::validator_for(output_schema).map_err(|error| {
                ProxyError::Validation(format!(
                    "invalid output schema for tool {}: {error}",
                    tool.name
                ))
            })?;
        }
        self.validators.insert(tool.name.clone(), validator);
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

    pub(crate) fn register_contextual(&mut self, tool: ContextualToolSpec) -> Result<(), ProxyError> {
        if self.tools.contains_key(&tool.name) || self.contextual.contains_key(&tool.name) {
            return Err(ProxyError::DuplicateTool(tool.name.clone()));
        }
        let validator = jsonschema::validator_for(&tool.input_schema).map_err(|error| {
            ProxyError::Validation(format!("invalid schema for tool {}: {error}", tool.name))
        })?;
        if let Some(output_schema) = &tool.hints.output_schema {
            if !output_schema.is_object() {
                return Err(ProxyError::Validation(format!(
                    "invalid output schema for tool {}: output_schema must be an object",
                    tool.name
                )));
            }
            jsonschema::validator_for(output_schema).map_err(|error| {
                ProxyError::Validation(format!(
                    "invalid output schema for tool {}: {error}",
                    tool.name
                ))
            })?;
        }
        self.validators.insert(tool.name.clone(), validator);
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
