use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, CancelTaskParams, ClientCapabilities,
    CompleteRequestParams, CompleteResult, CompletionInfo, ContentBlock, GetPromptRequestParams,
    GetPromptResponse, GetPromptResult, GetTaskParams, GetTaskResult, JsonObject,
    ListPromptsResult, ListResourceTemplatesResult, ListResourcesResult, ListToolsResult,
    MetaObject, PaginatedRequestParams, PromptsCapability, ReadResourceRequestParams,
    ReadResourceResponse, ReadResourceResult, Resource, ResourceContents, ResourceTemplate,
    ServerCapabilities, ServerConfig, SubscribeRequestParams, Task, Tool, UnsubscribeRequestParams,
    UpdateTaskParams,
};
use rmcp::service::{NotificationContext, RequestContext, RoleServer};
use rmcp::ErrorData as McpError;
use serde_json::Value;

use crate::completions::CompletionProvider;
use crate::config::ProxyConfig;
use crate::custom::{
    ContextualToolSpec, CustomHandler, CustomToolRegistry, CustomToolSpec, OperationInvoker,
    ToolContext,
};
use crate::error::ProxyError;
use crate::graphql::GraphQLProxyExecutor;
use crate::grpc::GrpcExecutor;
use crate::operations::{OperationDescriptor, OperationRegistry};
use crate::prompts::{PromptRegistry, PromptSpec};
use crate::resources::{
    ResourceNotifier, ResourcePayload, ResourceProvider, ResourceRegistry, ResourceSpec, SessionId,
};
use crate::rest::RestProxyExecutor;
use crate::tasks::{TaskExit, TaskManager, TaskMode, TaskSessions, TaskSpec};
use crate::tools::{
    ExecutableTool, ExecutionKind, RegisteredTool, ToolBody, ToolRegistry, ToolResult, ToolSpec,
};

#[derive(Clone)]
pub struct McpProxyServer {
    inner: Arc<McpProxyServerInner>,
    request_auth: Option<Arc<dyn crate::auth::AuthProvider>>,
}

/// Own the normalized arguments and a cheap handle to the validated target.
/// A background task can outlive the request without cloning its schema.
struct PreparedCall {
    target: CallTarget,
    args: Value,
}

enum CallTarget {
    Generated(Arc<ExecutableTool>),
    Custom {
        handler: CustomHandler,
        allow_mutation: bool,
    },
}

struct McpProxyServerInner {
    auth: Arc<dyn crate::auth::AuthProvider>,
    config: ProxyConfig,
    tools: HashMap<String, RegisteredTool>,
    operations: OperationRegistry,
    custom_tools: CustomToolRegistry,
    prompts: PromptRegistry,
    resources: ResourceRegistry,
    resource_provider: Option<Arc<dyn ResourceProvider>>,
    completion_provider: Option<Arc<dyn CompletionProvider>>,
    rest: RestProxyExecutor,
    graphql: GraphQLProxyExecutor,
    grpc: Option<Arc<dyn GrpcExecutor>>,
    exposed_operations: HashSet<String>,
    tool_metadata: Vec<Tool>,
    /// Task-eligible tools, keyed by name; empty when nothing opted in.
    task_tools: HashMap<String, TaskSpec>,
    tasks: TaskSessions,
    /// Maximum non-terminal tasks per owner.
    task_limit: usize,
}

pub struct McpProxyServerBuilder {
    auth: Option<Arc<dyn crate::auth::AuthProvider>>,
    grpc: Option<Arc<dyn GrpcExecutor>>,
    config: ProxyConfig,
    tools: ToolRegistry,
    operations: OperationRegistry,
    custom_tools: CustomToolRegistry,
    prompts: PromptRegistry,
    resources: ResourceRegistry,
    resource_provider: Option<Arc<dyn ResourceProvider>>,
    completion_provider: Option<Arc<dyn CompletionProvider>>,
    /// Tools excluded by `tool_profiles`; never registered.
    disabled_tools: HashSet<String>,
    /// Tool names named by `tool_profiles`, and every tool name offered to
    /// `tools`/`custom_tools` (registered or not); `build` checks the former
    /// against the latter so a misspelled assignment cannot fail open.
    assigned_tools: HashSet<String>,
    offered_tools: HashSet<String>,
    task_tools: HashMap<String, TaskSpec>,
    task_limit: usize,
}

impl McpProxyServer {
    pub fn builder(config: ProxyConfig) -> McpProxyServerBuilder {
        McpProxyServerBuilder::new(config)
    }

    pub(crate) fn http_identity_required(&self) -> bool {
        self.inner.auth.requires_http_identity()
    }
    pub(crate) async fn authenticate_http(
        &self,
        token: &str,
    ) -> Result<crate::auth::HttpIdentity, ProxyError> {
        self.inner.auth.authenticate_http(token).await
    }
    fn with_request_auth(&self, auth: Arc<dyn crate::auth::AuthProvider>) -> Self {
        Self {
            inner: self.inner.clone(),
            request_auth: Some(auth),
        }
    }
    fn check_identity(&self) -> Result<(), ProxyError> {
        if self.http_identity_required() && self.request_auth.is_none() {
            return Err(ProxyError::Validation(
                "authenticated HTTP identity required".into(),
            ));
        }
        Ok(())
    }
    fn effective_auth(&self) -> &dyn crate::auth::AuthProvider {
        self.request_auth
            .as_deref()
            .unwrap_or(self.inner.auth.as_ref())
    }

    pub fn config(&self) -> &ProxyConfig {
        &self.inner.config
    }

    pub async fn run(self) -> Result<(), ProxyError> {
        crate::transport::run(self).await
    }

    pub fn tool_count(&self) -> usize {
        self.tool_metadata().len()
    }

    pub fn tool_names(&self) -> Vec<String> {
        self.inner
            .tool_metadata
            .iter()
            .map(|tool| tool.name.to_string())
            .collect()
    }

    /// Immutable sorted public metadata, also used by the protocol handler.
    pub fn tool_metadata(&self) -> &[Tool] {
        &self.inner.tool_metadata
    }

    pub async fn invoke_tool(&self, name: &str, args: Value) -> Result<String, ProxyError> {
        let call = self.prepare_call(name, args)?;
        let result = self.execute_call(name, call, None).await?;
        if result.is_error {
            return Err(ProxyError::Other(result.into_text()));
        }
        Ok(result.into_text())
    }

    async fn open_rest(
        &self,
        tool: &ExecutableTool,
        operation: &crate::rest::RestOperation,
        args: &Value,
    ) -> Result<reqwest::Response, ProxyError> {
        self.inner
            .rest
            .open_with_auth(
                operation,
                tool.metadata.input_schema.get("properties"),
                args,
                self.effective_auth(),
            )
            .await
    }

    async fn execute_generated(
        &self,
        tool: &ExecutableTool,
        args: Value,
    ) -> Result<ToolResult, ProxyError> {
        match &tool.execution {
            ExecutionKind::Rest(op) => {
                let response = self.open_rest(tool, op, &args).await?;
                self.inner.rest.decode_response(response).await
            }
            ExecutionKind::GraphQL(op) => {
                self.inner
                    .graphql
                    .execute_with_auth(op, &args, self.effective_auth())
                    .await
            }
            ExecutionKind::Grpc(op) => {
                let executor = self.inner.grpc.as_ref().ok_or_else(|| {
                    ProxyError::Config("gRPC operation requires a registered GrpcExecutor".into())
                })?;
                executor
                    .execute_grpc(op, &args, self.effective_auth())
                    .await
            }
        }
    }

    /// Internal invocations may use hidden operations subject to their caller's
    /// permissions. Public calls must check exposure before building a lazy spec.
    fn resolve_and_validate(
        &self,
        name: &str,
        args: &mut Value,
        access: OperationAccess,
    ) -> Result<&Arc<ExecutableTool>, ProxyError> {
        let entry = if let Some(entry) = self.inner.tools.get(name) {
            entry
        } else {
            if matches!(access, OperationAccess::Public)
                && !self.inner.exposed_operations.contains(name)
            {
                return Err(ProxyError::ToolNotFound(name.into()));
            }
            self.inner.operations.resolve(name)?
        };
        let spec = &entry.spec;
        access.check(spec)?;
        if let ExecutionKind::Rest(operation) = &spec.execution {
            operation
                .normalize_query_aliases(args, spec.metadata.input_schema.get("properties"))?;
        }
        entry
            .validator
            .validate(args)
            .map_err(|error| ProxyError::Validation(error.to_string()))?;
        Ok(spec)
    }

    /// Validate once for both inline calls and tasks, before a task ID can be issued.
    fn prepare_call(&self, name: &str, mut args: Value) -> Result<PreparedCall, ProxyError> {
        self.check_identity()?;
        let target = if let Some(tool) = self.inner.custom_tools.get(name) {
            tool.validate(name, &args)?;
            CallTarget::Custom {
                handler: tool.handler.clone(),
                allow_mutation: tool.read_only != Some(true),
            }
        } else {
            let spec = self.resolve_and_validate(name, &mut args, OperationAccess::Public)?;
            CallTarget::Generated(Arc::clone(spec))
        };
        Ok(PreparedCall { target, args })
    }

    async fn execute_call(
        &self,
        name: &str,
        call: PreparedCall,
        context: Option<&ToolContext>,
    ) -> Result<ToolResult, ProxyError> {
        let PreparedCall { target, args } = call;
        let (handler, allow_mutation) = match target {
            CallTarget::Generated(tool) => return self.execute_generated(&tool, args).await,
            CallTarget::Custom {
                handler,
                allow_mutation,
            } => (handler, allow_mutation),
        };
        let invoker = ScopedInvoker {
            server: self,
            allow_mutation,
        };
        match handler {
            CustomHandler::Plain(handler) => handler.call(&invoker, args).await,
            CustomHandler::Contextual(handler) => {
                let context = context.ok_or_else(|| {
                    ProxyError::Validation(format!(
                        "{name} requires an MCP request context and cannot be invoked internally"
                    ))
                })?;
                handler.call(context, &invoker, args).await
            }
        }
    }

    /// Decide task placement before validation, preserving protocol capability
    /// errors and the optional inline fallback for sessionless clients.
    fn task_placement(
        &self,
        name: &str,
        context: &RequestContext<RoleServer>,
    ) -> Result<Option<(&TaskSpec, SessionId)>, McpError> {
        let Some(spec) = self.inner.task_tools.get(name) else {
            return Ok(None);
        };
        let declared = context
            .client_capabilities()
            .is_some_and(|capabilities| capabilities.supports_tasks());
        if spec.mode == TaskMode::Required && !declared {
            return Err(McpError::missing_required_client_capability(
                ClientCapabilities::builder().enable_tasks().build(),
            ));
        }
        if !declared {
            return Ok(None);
        }
        let scope = SessionId::for_task_scope(
            context.extensions.get::<axum::http::request::Parts>(),
            self.inner.config.http_stateless,
        );
        match scope {
            Ok(owner) => Ok(Some((spec, owner))),
            Err(_) if spec.mode == TaskMode::Optional => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    /// Materialize a task and run the call in it.
    ///
    /// The task is durably observable before this returns, so the client can
    /// poll as soon as it sees the handle.
    fn spawn_task(
        &self,
        name: Cow<'static, str>,
        call: PreparedCall,
        context: RequestContext<RoleServer>,
        spec: TaskSpec,
        owner: SessionId,
    ) -> Result<Task, ProxyError> {
        let server = self.clone();
        self.inner.tasks.spawn(
            &owner,
            self.inner.task_limit,
            spec.options,
            move |task_context| {
                Box::pin(async move {
                    // Dropping the guard aborts the watcher even if this future is
                    // dropped mid-call, which a plain `abort()` after the await
                    // would miss.
                    let cancellation = crate::custom::task_cancellation(&task_context);
                    let tool_context =
                        ToolContext::for_task(context, cancellation.token(), task_context.clone());
                    let outcome = server.execute_call(&name, call, Some(&tool_context)).await;
                    match outcome {
                        Ok(result) => Ok(result_to_call(result, &name)),
                        Err(ProxyError::Cancelled(_)) => Err(TaskExit::Cancelled),
                        Err(error) if task_context.is_cancel_requested() => {
                            tracing::debug!(
                                tool = %name,
                                %error,
                                "task cancelled; the handler error is not the outcome"
                            );
                            Err(TaskExit::Cancelled)
                        }
                        Err(error) => Err(TaskExit::Error(error.into())),
                    }
                })
            },
        )
    }

    /// A foreign id and an absent id are indistinguishable to the caller.
    fn task_manager(
        &self,
        task_id: &str,
        context: &RequestContext<RoleServer>,
    ) -> Result<TaskManager, McpError> {
        SessionId::for_task_scope(
            context.extensions.get::<axum::http::request::Parts>(),
            self.inner.config.http_stateless,
        )
        .ok()
        .and_then(|scope| self.inner.tasks.manager(&scope))
        .ok_or_else(|| McpError::invalid_params(format!("unknown task: {task_id}"), None))
    }

    /// Capabilities for this registration set. Only providers that declare
    /// support get the matching flags.
    pub fn capabilities(&self) -> ServerCapabilities {
        let mut builder = ServerCapabilities::builder()
            .enable_tools()
            .enable_resources();
        // Stateless HTTP cannot scope a task to a session, so advertising the
        // extension there would promise something the deployment cannot honour.
        let tasks_available = !self.inner.task_tools.is_empty()
            && !(self.inner.config.transport == crate::config::TransportMode::Http
                && self.inner.config.http_stateless);
        if tasks_available {
            builder = builder.enable_tasks();
        }
        let mut capabilities = builder.build();
        if !self.inner.prompts.is_empty() {
            capabilities.prompts = Some(PromptsCapability::default());
        }
        if self.inner.completion_provider.is_some() {
            capabilities.completions = Some(JsonObject::new());
        }
        if let Some(provider) = &self.inner.resource_provider {
            if let Some(resources) = capabilities.resources.as_mut() {
                if provider.supports_subscriptions() {
                    resources.subscribe = Some(true);
                }
                // The provider list is computed per request, so it can change.
                resources.list_changed = Some(true);
            }
        }
        capabilities
    }

    /// Preserve the full protocol request and paginate unique values in provider order.
    pub async fn complete_result(
        &self,
        request: CompleteRequestParams,
    ) -> Result<CompleteResult, ProxyError> {
        let values = match &self.inner.completion_provider {
            Some(provider) => provider.complete(&request).await?,
            None => Vec::new(),
        };
        let mut seen = HashSet::new();
        let mut page = Vec::new();
        for value in &values {
            if value.is_empty() || !seen.insert(value.as_str()) {
                continue;
            }
            if page.len() < CompletionInfo::MAX_VALUES {
                page.push(value.clone());
            }
        }
        let total = seen.len();
        let truncated = total > page.len();
        let completion = CompletionInfo::with_pagination(page, Some(total as u32), truncated)
            .map_err(ProxyError::Other)?;
        Ok(CompleteResult::new(completion))
    }

    /// Static specs plus provider entries, with static URIs winning a collision.
    pub fn resource_entries(&self) -> Vec<Resource> {
        let mut resources: Vec<Resource> = self
            .inner
            .resources
            .iter()
            .map(|resource| {
                Resource::new(&resource.uri, &resource.name)
                    .with_description(&resource.description)
                    .with_mime_type(&resource.mime_type)
            })
            .collect();
        if let Some(provider) = &self.inner.resource_provider {
            resources.extend(
                provider
                    .resources()
                    .into_iter()
                    .filter(|entry| self.inner.resources.get(&entry.uri).is_none()),
            );
        }
        resources
    }

    /// Declared resource templates, if a provider is registered.
    pub fn resource_templates(&self) -> Vec<ResourceTemplate> {
        self.inner
            .resource_provider
            .as_ref()
            .map(|provider| provider.templates())
            .unwrap_or_default()
    }

    /// Read a resource: a static spec first, then the registered provider.
    pub async fn read_resource_content_any(
        &self,
        uri: &str,
    ) -> Result<ResourceContents, ProxyError> {
        if let Some((content, mime_type)) = self.static_resource(uri) {
            return Ok(ResourceContents::text(content, uri).with_mime_type(mime_type));
        }
        let Some(provider) = &self.inner.resource_provider else {
            return Err(ProxyError::ResourceNotFound(uri.to_string()));
        };
        let Some(content) = provider.read(uri).await? else {
            return Err(ProxyError::ResourceNotFound(uri.to_string()));
        };
        let ResourcePayload { body, mime_type } = content;
        Ok(match body {
            crate::resources::ResourceBody::Text(text) => {
                ResourceContents::text(text, uri).with_mime_type(mime_type)
            }
            crate::resources::ResourceBody::Blob(bytes) => {
                use base64::Engine;
                let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
                ResourceContents::blob(encoded, uri).with_mime_type(mime_type)
            }
        })
    }

    /// Prompt descriptors for `prompts/list`.
    pub fn prompt_metadata(&self) -> Vec<rmcp::model::Prompt> {
        self.inner.prompts.metadata()
    }

    /// Render one prompt, validating its arguments first.
    pub async fn render_prompt(
        &self,
        name: &str,
        arguments: Value,
    ) -> Result<GetPromptResult, ProxyError> {
        let prompt = self.inner.prompts.resolve(name, &arguments)?;
        let messages = prompt.handler.render(arguments).await?;
        Ok(GetPromptResult::new(messages))
    }

    pub fn read_resource_content(&self, uri: &str) -> Result<String, ProxyError> {
        self.static_resource(uri)
            .map(|(content, _)| content.into_owned())
            .ok_or_else(|| ProxyError::ResourceNotFound(uri.into()))
    }

    /// Resolve content and MIME together. A miss can fall through to a provider.
    fn static_resource(&self, uri: &str) -> Option<(Cow<'_, str>, &str)> {
        if let Some(name) = uri.strip_prefix("schema://operation/") {
            let operation = match self.inner.operations.resolve(name) {
                Ok(tool) => &tool.spec,
                Err(ProxyError::ToolNotFound(_)) => &self.inner.tools.get(name)?.spec,
                Err(_) => return None,
            };
            #[derive(serde::Serialize)]
            #[serde(rename_all = "camelCase")]
            struct OperationSchema<'a> {
                name: &'a str,
                description: Option<&'a str>,
                input_schema: &'a JsonObject,
                execution: &'a ExecutionKind,
            }
            let content = serde_json::to_string(&OperationSchema {
                name: &operation.metadata.name,
                description: operation.metadata.description.as_deref(),
                input_schema: &operation.metadata.input_schema,
                execution: &operation.execution,
            })
            .ok()?;
            return Some((Cow::Owned(content), "application/json"));
        }
        let resource = self.inner.resources.get(uri)?;
        Some((Cow::Borrowed(resource.content), &resource.mime_type))
    }
}

enum OperationAccess {
    Public,
    ReadOnly,
    ReadOnlyStream,
    Mutating,
}

impl OperationAccess {
    fn check(&self, tool: &ExecutableTool) -> Result<(), ProxyError> {
        let name = &tool.metadata.name;
        match self {
            Self::ReadOnly if tool.read_only != Some(true) => Err(ProxyError::Validation(format!(
                "custom tools may invoke only generated read-only tools: {name}"
            ))),
            Self::ReadOnlyStream
                if tool.read_only != Some(true)
                    || !matches!(tool.execution, ExecutionKind::Rest(_)) =>
            {
                Err(ProxyError::Validation(format!(
                    "only generated read-only REST operations may stream: {name}"
                )))
            }
            _ => Ok(()),
        }
    }
}

#[async_trait::async_trait]
impl OperationInvoker for McpProxyServer {
    async fn invoke_read_only(
        &self,
        name: &str,
        mut arguments: Value,
    ) -> Result<ToolResult, ProxyError> {
        self.check_identity()?;
        let tool = self.resolve_and_validate(name, &mut arguments, OperationAccess::ReadOnly)?;
        self.execute_generated(tool, arguments).await
    }
    async fn stream_read_only(
        &self,
        name: &str,
        mut arguments: Value,
    ) -> Result<reqwest::Response, ProxyError> {
        self.check_identity()?;
        let tool =
            self.resolve_and_validate(name, &mut arguments, OperationAccess::ReadOnlyStream)?;
        let ExecutionKind::Rest(op) = &tool.execution else {
            unreachable!("stream permission requires REST");
        };
        self.open_rest(tool, op, &arguments).await
    }
}

/// Invoker handed to one custom-tool call: mutation is allowed only when that
/// custom tool is not declared read-only.
struct ScopedInvoker<'a> {
    server: &'a McpProxyServer,
    allow_mutation: bool,
}

#[async_trait::async_trait]
impl OperationInvoker for ScopedInvoker<'_> {
    async fn invoke_read_only(
        &self,
        name: &str,
        arguments: Value,
    ) -> Result<ToolResult, ProxyError> {
        self.server.invoke_read_only(name, arguments).await
    }

    async fn stream_read_only(
        &self,
        name: &str,
        arguments: Value,
    ) -> Result<reqwest::Response, ProxyError> {
        self.server.stream_read_only(name, arguments).await
    }

    async fn invoke_mutating(
        &self,
        name: &str,
        mut arguments: Value,
    ) -> Result<ToolResult, ProxyError> {
        if !self.allow_mutation {
            return Err(ProxyError::Validation(format!(
                "read-only custom tools may not invoke mutating tools: {name}"
            )));
        }
        self.server.check_identity()?;
        let tool =
            self.server
                .resolve_and_validate(name, &mut arguments, OperationAccess::Mutating)?;
        self.server.execute_generated(tool, arguments).await
    }
}

impl McpProxyServerBuilder {
    pub fn new(config: ProxyConfig) -> Self {
        Self {
            config,
            auth: None,
            grpc: None,
            tools: ToolRegistry::new(),
            operations: OperationRegistry::default(),
            custom_tools: CustomToolRegistry::default(),
            prompts: PromptRegistry::default(),
            resources: ResourceRegistry::new(),
            resource_provider: None,
            completion_provider: None,
            disabled_tools: HashSet::new(),
            assigned_tools: HashSet::new(),
            offered_tools: HashSet::new(),
            task_tools: HashMap::new(),
            task_limit: 16,
        }
    }

    /// Supply server-owned authentication without coupling the runtime to a vendor SDK.
    /// `None` retains the configured built-in authentication fallback; it does not disable auth.
    pub fn auth_provider(mut self, auth: Option<Arc<dyn crate::auth::AuthProvider>>) -> Self {
        self.auth = auth;
        self
    }

    /// Supply the generic gRPC executor used by `ExecutionKind::Grpc` tools.
    /// Servers without gRPC operations may omit it; calling a gRPC tool without
    /// one fails closed with a configuration error.
    pub fn grpc_executor(mut self, executor: Arc<dyn GrpcExecutor>) -> Self {
        self.grpc = Some(executor);
        self
    }

    /// Assign tools (generated or custom) to named profiles and drop those
    /// whose profiles are not enabled by `ProxyConfig::profiles`. Tools absent
    /// from `assignments` are always exposed. Enabling a profile that no tool
    /// declares is a configuration error, so typos cannot silently hide tools.
    pub fn tool_profiles(mut self, assignments: &[(&str, &[&str])]) -> Result<Self, ProxyError> {
        if let Some(enabled) = &self.config.profiles {
            let known: HashSet<&str> = assignments
                .iter()
                .flat_map(|(_, profiles)| profiles.iter().copied())
                .collect();
            if let Some(unknown) = enabled
                .iter()
                .find(|name| *name != "all" && !known.contains(name.as_str()))
            {
                let mut known: Vec<_> = known.into_iter().collect();
                known.sort_unstable();
                return Err(ProxyError::Config(format!(
                    "unknown tool profile {unknown:?}; known profiles: all, {}",
                    known.join(", ")
                )));
            }
        }
        for (tool, profiles) in assignments {
            self.assigned_tools.insert((*tool).to_string());
            if !profiles
                .iter()
                .any(|profile| self.config.profile_enabled(profile))
            {
                self.disabled_tools.insert((*tool).to_string());
            }
        }
        let disabled = &self.disabled_tools;
        self.tools.retain(|name| !disabled.contains(name));
        self.custom_tools.retain(|name| !disabled.contains(name));
        Ok(self)
    }

    /// Register the complete generated capability catalog without exposing it.
    /// Public profile selection is evaluated during build; internal calls bypass
    /// exposure filtering but retain schema validation and mutation capability checks.
    pub fn operation_catalog(
        mut self,
        descriptors: &[OperationDescriptor],
    ) -> Result<Self, ProxyError> {
        self.offered_tools
            .extend(descriptors.iter().map(|d| d.name.to_string()));
        self.operations.register(descriptors)?;
        Ok(self)
    }

    pub fn tools_owned(
        self,
        tools: impl IntoIterator<Item = ToolSpec>,
    ) -> Result<Self, ProxyError> {
        self.register_tools(tools.into_iter().map(Cow::Owned))
    }

    pub fn tools(self, tools: &[ToolSpec]) -> Result<Self, ProxyError> {
        self.register_tools(tools.iter().map(Cow::Borrowed))
    }

    /// Filter before taking ownership so disabled borrowed schemas are never cloned.
    fn register_tools<'a>(
        mut self,
        tools: impl IntoIterator<Item = Cow<'a, ToolSpec>>,
    ) -> Result<Self, ProxyError> {
        for tool in tools {
            self.offered_tools.insert(tool.name.clone());
            if self.disabled_tools.contains(&tool.name) {
                continue;
            }
            if self.custom_tools.contains(&tool.name) {
                return Err(ProxyError::DuplicateTool(tool.name.clone()));
            }
            self.tools.register(tool.into_owned())?;
        }
        Ok(self)
    }

    fn register_custom(
        &mut self,
        name: &str,
        description: &str,
        input_schema: &Value,
        hints: &crate::tools::ToolHints,
        handler: CustomHandler,
    ) -> Result<(), ProxyError> {
        self.offered_tools.insert(name.into());
        if self.disabled_tools.contains(name) {
            return Ok(());
        }
        if self.tools.get(name).is_some() {
            return Err(ProxyError::DuplicateTool(name.into()));
        }
        self.custom_tools
            .register(name, description, input_schema, hints, handler)
    }

    pub fn contextual_tools(mut self, tools: &[ContextualToolSpec]) -> Result<Self, ProxyError> {
        for tool in tools {
            self.register_custom(
                &tool.name,
                &tool.description,
                &tool.input_schema,
                &tool.hints,
                CustomHandler::Contextual(tool.handler.clone()),
            )?;
        }
        Ok(self)
    }

    pub fn custom_tools(mut self, tools: &[CustomToolSpec]) -> Result<Self, ProxyError> {
        for tool in tools {
            self.register_custom(
                &tool.name,
                &tool.description,
                &tool.input_schema,
                &tool.hints,
                CustomHandler::Plain(tool.handler.clone()),
            )?;
        }
        Ok(self)
    }

    pub fn prompts(mut self, prompts: &[PromptSpec]) -> Result<Self, ProxyError> {
        self.prompts.register_many(prompts.iter().cloned())?;
        Ok(self)
    }

    pub fn resources(mut self, resources: &[ResourceSpec]) -> Result<Self, ProxyError> {
        self.resources.register_many(resources.iter().cloned())?;
        Ok(self)
    }

    /// Serve resources that are computed at read time (templates included).
    pub fn resource_provider(mut self, provider: Arc<dyn ResourceProvider>) -> Self {
        self.resource_provider = Some(provider);
        self
    }

    /// Answer `completion/complete` for prompt and resource-template arguments.
    pub fn completion_provider(mut self, provider: Arc<dyn CompletionProvider>) -> Self {
        self.completion_provider = Some(provider);
        self
    }

    /// Make a registered tool eligible for SEP-2663 task-augmented calls.
    ///
    /// The capability is advertised only when at least one tool opts in, and
    /// `build` rejects a name that is not registered, so a typo cannot silently
    /// disable the feature.
    pub fn task_tool(mut self, name: impl Into<String>, spec: TaskSpec) -> Self {
        self.task_tools.insert(name.into(), spec);
        self
    }

    /// Register several task-eligible tools at once.
    pub fn task_tools(mut self, tools: impl IntoIterator<Item = (String, TaskSpec)>) -> Self {
        self.task_tools.extend(tools);
        self
    }

    /// Cap how many non-terminal tasks one session may hold (default 16).
    ///
    /// A task keeps running after its originating request ends, so without a
    /// cap a client could leave unbounded work behind by calling a task tool
    /// repeatedly.
    pub fn task_concurrency_limit(mut self, limit: usize) -> Self {
        self.task_limit = limit.max(1);
        self
    }

    pub fn build(self) -> Result<McpProxyServer, ProxyError> {
        let mut unknown: Vec<_> = self
            .assigned_tools
            .difference(&self.offered_tools)
            .map(String::as_str)
            .collect();
        if !unknown.is_empty() {
            unknown.sort_unstable();
            return Err(ProxyError::Config(format!(
                "tool profiles name unknown tool(s): {}",
                unknown.join(", ")
            )));
        }
        let exposed_operations: HashSet<String> = self
            .operations
            .names()
            .filter(|name| !self.disabled_tools.contains(**name))
            .map(|name| name.to_string())
            .collect();
        let tools = self.tools.into_registered()?;
        let mut tool_metadata = Vec::with_capacity(tools.len() + exposed_operations.len());
        tool_metadata.extend(tools.values().map(|entry| entry.spec.metadata.clone()));
        for name in &exposed_operations {
            if tools.contains_key(name) || self.custom_tools.contains(name) {
                return Err(ProxyError::DuplicateTool(name.clone()));
            }
            // Compile only the public catalog. Hidden operations stay lazy.
            tool_metadata.push(self.operations.resolve(name)?.spec.metadata.clone());
        }
        tool_metadata.extend(self.custom_tools.iter().map(|entry| entry.metadata.clone()));
        tool_metadata.sort_by(|a, b| a.name.cmp(&b.name));
        // `tool_metadata` is already profile-filtered, so validate against every
        // name that was offered: a tool hidden by configuration is still known,
        // it just must not get a task entry.
        for (name, spec) in &self.task_tools {
            if !spec.is_enabled() {
                return Err(ProxyError::Config(format!(
                    "task_tool {name:?} is Forbidden; omit the call to opt out"
                )));
            }
            if !self.offered_tools.contains(name) {
                return Err(ProxyError::Config(format!(
                    "task_tool names unknown tool {name:?}"
                )));
            }
            if spec.options.ttl_ms == Some(0) {
                return Err(ProxyError::Config(format!(
                    "task tool {name:?} has a zero TTL; it would expire immediately"
                )));
            }
        }
        let mut task_tools: HashMap<String, TaskSpec> = HashMap::new();
        for (name, spec) in self.task_tools {
            if !spec.is_enabled() || self.disabled_tools.contains(&name) {
                continue;
            }
            task_tools.insert(name, spec);
        }
        // One shared client so the connection pool / TLS setup is reused across
        // auth, REST, and GraphQL calls (reqwest::Client is Arc-backed).
        // A tool call is one attempt. Redirects can change the destination or
        // method, and implicit retries can duplicate consequential mutations.
        let http = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
            .timeout(self.config.timeout())
            .build()?;
        // Only launch the browser login flow on stdio (local) servers; an HTTP
        // server may be remote/headless, where popping a browser is wrong.
        let interactive = !matches!(self.config.transport, crate::config::TransportMode::Http);
        let auth = match self.auth {
            Some(auth) => auth,
            None => crate::auth::auth_provider_from_config(
                &self.config.auth,
                http.clone(),
                interactive,
            )?,
        };
        let rest = RestProxyExecutor::new(
            http.clone(),
            self.config.base_url.clone(),
            Arc::clone(&auth),
            self.config.media_root.clone(),
        )
        .with_compact_jsonapi(self.config.compact_jsonapi.unwrap_or(false));
        let graphql =
            GraphQLProxyExecutor::new(http, self.config.base_url.clone(), Arc::clone(&auth));
        Ok(McpProxyServer {
            request_auth: None,
            inner: Arc::new(McpProxyServerInner {
                auth,
                config: self.config,
                tools,
                operations: self.operations,
                exposed_operations,
                tool_metadata,
                custom_tools: self.custom_tools,
                task_tools,
                tasks: TaskSessions::default(),
                task_limit: self.task_limit,
                prompts: self.prompts,
                resources: self.resources,
                resource_provider: self.resource_provider,
                completion_provider: self.completion_provider,
                rest,
                graphql,
                grpc: self.grpc,
            }),
        })
    }
}

impl ServerHandler for McpProxyServer {
    fn get_info(&self) -> ServerConfig {
        let capabilities = self.capabilities();
        let mut info = ServerConfig::new(capabilities);
        if !self.inner.config.server_name.is_empty() {
            info.server_info.name = self.inner.config.server_name.clone();
        }
        if !self.inner.config.server_version.is_empty() {
            info.server_info.version = self.inner.config.server_version.clone();
        }
        info
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, McpError> {
        let tools = self.inner.tool_metadata.clone();
        Ok(ListToolsResult {
            tools,
            ..Default::default()
        })
    }

    // rmcp consults this schema for Mcp-Param-* header validation. Search
    // the same sorted public catalog as tools/list, never the lazy operations.
    fn get_tool(&self, name: &str) -> Option<Tool> {
        let tools = self.tool_metadata();
        let index = tools
            .binary_search_by(|tool| tool.name.as_ref().cmp(name))
            .ok()?;
        Some(tools[index].clone())
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let args = Value::Object(request.arguments.unwrap_or_default());

        let scoped = context
            .extensions
            .get::<axum::http::request::Parts>()
            .and_then(|parts| parts.extensions.get::<crate::auth::HttpIdentity>())
            .map(|identity| self.with_request_auth(identity.auth.clone()));
        let server = scoped.as_ref().unwrap_or(self);
        let placement = server.task_placement(&request.name, &context)?;
        // Invalid calls return a tool error before any task is created.
        let call = match server.prepare_call(&request.name, args) {
            Ok(call) => call,
            Err(error) => {
                return Ok(
                    CallToolResult::error(vec![ContentBlock::text(error.to_string())]).into(),
                )
            }
        };
        if let Some((spec, owner)) = placement {
            let task = server.spawn_task(request.name, call, context, spec.clone(), owner)?;
            return Ok(CallToolResponse::Task(rmcp::model::CreateTaskResult::new(
                task,
            )));
        }
        let context = ToolContext::new(context);
        let result = match server
            .execute_call(&request.name, call, Some(&context))
            .await
        {
            Ok(result) => result_to_call(result, &request.name),
            Err(error) => CallToolResult::error(vec![ContentBlock::text(error.to_string())]),
        };
        Ok(result.into())
    }

    async fn get_task(
        &self,
        request: GetTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, McpError> {
        self.task_manager(&request.task_id, &context)?
            .get_task(&request.task_id)
            .map(GetTaskResult::new)
    }

    async fn update_task(
        &self,
        request: UpdateTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        self.task_manager(&request.task_id, &context)?
            .update_task(&request.task_id, request.input_responses)
    }

    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        self.task_manager(&request.task_id, &context)?
            .cancel_task(&request.task_id)
    }

    async fn complete(
        &self,
        request: CompleteRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CompleteResult, McpError> {
        if self.inner.completion_provider.is_none() {
            return Err(McpError::method_not_found::<
                rmcp::model::CompleteRequestMethod,
            >());
        }
        self.complete_result(request).await.map_err(McpError::from)
    }

    async fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListPromptsResult, McpError> {
        Ok(ListPromptsResult {
            prompts: self.prompt_metadata(),
            ..Default::default()
        })
    }

    async fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<GetPromptResponse, McpError> {
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let prompt = self
            .render_prompt(&request.name, arguments)
            .await
            .map_err(McpError::from)?;
        Ok(prompt.into())
    }

    async fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, McpError> {
        Ok(ListResourcesResult {
            resources: self.resource_entries(),
            ..Default::default()
        })
    }

    async fn list_resource_templates(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListResourceTemplatesResult, McpError> {
        Ok(ListResourceTemplatesResult {
            resource_templates: self.resource_templates(),
            ..Default::default()
        })
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, McpError> {
        let contents = self
            .read_resource_content_any(&request.uri)
            .await
            .map_err(McpError::from)?;
        Ok(ReadResourceResult::new(vec![contents]).into())
    }

    async fn subscribe(
        &self,
        request: SubscribeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        let Some(provider) = &self.inner.resource_provider else {
            return Err(ProxyError::Validation(format!(
                "resource subscriptions are not supported: {}",
                request.uri
            ))
            .into());
        };
        let session =
            SessionId::for_subscription(context.extensions.get::<axum::http::request::Parts>())?;
        provider
            .subscribe(
                &session,
                &request.uri,
                ResourceNotifier::new(context.peer.clone(), session.clone()),
            )
            .await?;
        Ok(())
    }

    async fn unsubscribe(
        &self,
        request: UnsubscribeRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        let Some(provider) = &self.inner.resource_provider else {
            return Ok(());
        };
        let session =
            SessionId::for_subscription(context.extensions.get::<axum::http::request::Parts>())?;
        provider.unsubscribe(&session, &request.uri).await?;
        Ok(())
    }

    async fn on_initialized(&self, context: NotificationContext<RoleServer>) {
        if let Some(provider) = &self.inner.resource_provider {
            if let Ok(session) =
                SessionId::for_subscription(context.extensions.get::<axum::http::request::Parts>())
            {
                provider
                    .initialized(ResourceNotifier::new(context.peer.clone(), session))
                    .await;
            }
        }
        tracing::info!(
            server = %self.inner.config.server_name,
            tools = self.tool_count(),
            resources = self.inner.resources.iter().count(),
            prompts = self.inner.prompts.len(),
            "MCP proxy server initialized"
        );
    }
}

/// Text bodies larger than this are handed back as an inline embedded resource
/// rather than a bare text block, so clients can treat the payload as a document
/// instead of chat text. The `embedded://` URI is intentionally not readable via
/// `read_resource`; the bytes are already carried in this content block.
const LARGE_TEXT_BYTES: usize = 256 * 1024;

/// Assemble the full MCP `CallToolResult` from an executor's `ToolResult`:
/// the right content block, `structuredContent`, `isError`, and header `_meta`.
fn result_to_call(result: ToolResult, tool_name: &str) -> CallToolResult {
    let block = body_to_content(result.body, tool_name);
    let mut call = if result.is_error {
        CallToolResult::error(vec![block])
    } else {
        CallToolResult::success(vec![block])
    };
    call.structured_content = result.structured;
    if !result.meta.is_empty() {
        call.meta = Some(MetaObject(result.meta));
    }
    call
}

/// Wrap a tool body in the most appropriate MCP content block: small text as
/// text, large text as an embedded text resource, binary as image/audio or an
/// embedded blob resource (base64) with its MIME type.
fn body_to_content(body: ToolBody, tool_name: &str) -> ContentBlock {
    match body {
        ToolBody::Text(text) if text.len() > LARGE_TEXT_BYTES => ContentBlock::resource(
            ResourceContents::text(text, format!("embedded://tool/{tool_name}/response")),
        ),
        ToolBody::Text(text) => ContentBlock::text(text),
        ToolBody::Binary { data, mime } => {
            use base64::Engine;
            let encoded = base64::engine::general_purpose::STANDARD.encode(&data);
            if mime.starts_with("image/") {
                ContentBlock::image(encoded, mime)
            } else if mime.starts_with("audio/") {
                ContentBlock::audio(encoded, mime)
            } else {
                ContentBlock::resource(
                    ResourceContents::blob(
                        encoded,
                        format!("embedded://tool/{tool_name}/response"),
                    )
                    .with_mime_type(mime),
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rest::RestOperation;
    use crate::tools::ToolHints;
    use serde_json::json;

    fn rest_spec(hints: ToolHints) -> ToolSpec {
        ToolSpec {
            name: "get_pet".to_string(),
            description: "Get a pet".to_string(),
            input_schema: json!({"type": "object", "properties": {}}),
            execution: ExecutionKind::Rest(RestOperation {
                method: "GET".to_string(),
                path_template: "/pets".to_string(),
                params: vec![],
                body_fields: vec![],
                content_type: None,
                raw_body: false,
                media: None,
            }),
            hints,
        }
    }

    // Measure the process peak in a fresh release test binary to include
    // registration, validators and the public catalog, without timing network I/O.
    #[test]
    #[ignore = "manual schema registration benchmark"]
    fn bench_tool_catalog() {
        let tools = (0..512).map(|index| {
            let mut spec = rest_spec(ToolHints {
                output_schema: Some(json!({"type":"object", "description": "y".repeat(16384)})),
                ..Default::default()
            });
            spec.name = format!("get_{index}");
            spec.input_schema["description"] = json!("x".repeat(16384));
            spec
        });
        let start = std::time::Instant::now();
        let server = McpProxyServer::builder(ProxyConfig::default())
            .tools_owned(tools)
            .unwrap()
            .build()
            .unwrap();
        assert_eq!(server.tool_count(), 512);
        println!("catalog=512 elapsed={:?}", start.elapsed());
        std::hint::black_box(server);
    }

    #[test]
    fn catalog_and_executor_share_schemas() {
        let spec = rest_spec(ToolHints {
            output_schema: Some(json!({"type":"object"})),
            ..Default::default()
        });
        let server = McpProxyServer::builder(ProxyConfig::default())
            .tools_owned([spec])
            .unwrap()
            .build()
            .unwrap();
        let catalog = &server.tool_metadata()[0];
        let registered = &server.inner.tools["get_pet"].spec.metadata;
        assert!(Arc::ptr_eq(&registered.input_schema, &catalog.input_schema));
        assert!(Arc::ptr_eq(
            registered.output_schema.as_ref().unwrap(),
            catalog.output_schema.as_ref().unwrap()
        ));
    }

    #[test]
    fn maps_hints_to_tool_metadata() {
        let spec = rest_spec(ToolHints {
            title: Some("Get pet".to_string()),
            output_schema: Some(json!({"type": "object"})),
            read_only: Some(true),
            idempotent: Some(true),
            open_world: Some(true),
            ..Default::default()
        });
        let tool = RegisteredTool::new(spec).unwrap().spec.metadata.clone();
        assert_eq!(tool.title.as_deref(), Some("Get pet"));
        assert!(tool.output_schema.is_some());
        let ann = tool.annotations.unwrap();
        assert_eq!(ann.read_only_hint, Some(true));
        assert_eq!(ann.idempotent_hint, Some(true));
        assert_eq!(ann.open_world_hint, Some(true));
    }

    #[test]
    fn no_annotations_when_no_hints() {
        let tool = RegisteredTool::new(rest_spec(ToolHints::default()))
            .unwrap()
            .spec
            .metadata
            .clone();
        assert!(tool.annotations.is_none());
        assert!(tool.output_schema.is_none());
    }

    #[test]
    fn result_to_call_carries_structured_error_and_meta() {
        let mut meta = serde_json::Map::new();
        meta.insert("http.location".to_string(), json!("/pets/1"));
        let result = ToolResult {
            body: ToolBody::Text("boom".to_string()),
            structured: Some(json!({"status": 500})),
            meta,
            is_error: true,
        };
        let call = result_to_call(result, "get_pet");
        assert_eq!(call.is_error, Some(true));
        assert_eq!(call.structured_content.unwrap()["status"], 500);
        assert!(call.meta.is_some());
    }

    #[test]
    fn large_text_becomes_resource_block() {
        let big = "x".repeat(LARGE_TEXT_BYTES + 1);
        let block = body_to_content(ToolBody::Text(big), "get_pet");
        let ContentBlock::Resource(resource) = block else {
            panic!("expected resource block");
        };
        let ResourceContents::TextResourceContents { uri, .. } = resource.resource else {
            panic!("expected text resource");
        };
        assert_eq!(uri, "embedded://tool/get_pet/response");
    }

    #[test]
    fn generic_binary_uses_embedded_resource_uri() {
        let block = body_to_content(
            ToolBody::Binary {
                data: vec![1, 2, 3],
                mime: "application/octet-stream".to_string(),
            },
            "download",
        );
        let ContentBlock::Resource(resource) = block else {
            panic!("expected resource block");
        };
        let ResourceContents::BlobResourceContents { uri, mime_type, .. } = resource.resource
        else {
            panic!("expected blob resource");
        };
        assert_eq!(mime_type.as_deref(), Some("application/octet-stream"));
        assert_eq!(uri, "embedded://tool/download/response");
    }
}
