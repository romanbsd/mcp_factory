use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, CancelTaskParams, ClientCapabilities,
    CompleteRequestParams, CompleteResult, CompletionInfo, ContentBlock, GetPromptRequestParams,
    GetPromptResponse, GetPromptResult, GetTaskParams, GetTaskResult, JsonObject,
    ListPromptsResult, ListResourceTemplatesResult, ListResourcesResult, ListToolsResult,
    MetaObject, PaginatedRequestParams, PromptsCapability, ReadResourceRequestParams,
    ReadResourceResponse, ReadResourceResult, Reference as CompletionRef, Resource,
    ResourceContents, ResourceTemplate, ServerCapabilities, ServerConfig, SubscribeRequestParams,
    Task, Tool, ToolAnnotations, UnsubscribeRequestParams, UpdateTaskParams,
};
use rmcp::service::{NotificationContext, RequestContext, RoleServer};
use rmcp::ErrorData as McpError;
use serde_json::Value;

use crate::completions::{CompletionProvider, CompletionReference, CompletionRequest};
use crate::config::ProxyConfig;
use crate::custom::{
    ContextualToolSpec, CustomToolRegistry, CustomToolSpec, OperationInvoker, ToolContext,
};
use crate::error::ProxyError;
use crate::graphql::GraphQLProxyExecutor;
use crate::operations::{OperationDescriptor, OperationRegistry};
use crate::prompts::{PromptRegistry, PromptSpec};
use crate::resources::{
    ResourceNotifier, ResourcePayload, ResourceProvider, ResourceRegistry, ResourceSpec, SessionId,
};
use crate::rest::RestProxyExecutor;
use crate::tasks::{TaskExit, TaskManager, TaskMode, TaskSpec};
use crate::tools::{ExecutionKind, ToolBody, ToolRegistry, ToolResult, ToolSpec};

#[derive(Clone)]
pub struct McpProxyServer {
    inner: Arc<McpProxyServerInner>,
    request_auth: Option<Arc<dyn crate::auth::AuthProvider>>,
}

struct McpProxyServerInner {
    auth: Arc<dyn crate::auth::AuthProvider>,
    config: ProxyConfig,
    tools: ToolRegistry,
    operations: OperationRegistry,
    custom_tools: CustomToolRegistry,
    prompts: PromptRegistry,
    resources: ResourceRegistry,
    resource_provider: Option<Arc<dyn ResourceProvider>>,
    completion_provider: Option<Arc<dyn CompletionProvider>>,
    rest: RestProxyExecutor,
    graphql: GraphQLProxyExecutor,
    exposed_operations: HashSet<String>,
    tool_metadata: Vec<Tool>,
    /// Task-eligible tools, keyed by name; empty when nothing opted in.
    task_tools: HashMap<String, TaskSpec>,
    tasks: TaskManager,
    /// Session that created each task. `tasks/*` only answers its owner, so one
    /// HTTP client cannot read or cancel another's task by id.
    task_owners: std::sync::Mutex<HashMap<String, SessionId>>,
    /// Maximum non-terminal tasks per owner.
    task_limit: usize,
}

pub struct McpProxyServerBuilder {
    auth: Option<Arc<dyn crate::auth::AuthProvider>>,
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
    fn rest(&self) -> RestProxyExecutor {
        match &self.request_auth {
            Some(auth) => self.inner.rest.with_auth(auth.clone()),
            None => self.inner.rest.clone(),
        }
    }
    fn graphql(&self) -> GraphQLProxyExecutor {
        match &self.request_auth {
            Some(auth) => self.inner.graphql.with_auth(auth.clone()),
            None => self.inner.graphql.clone(),
        }
    }

    pub fn config(&self) -> &ProxyConfig {
        &self.inner.config
    }

    pub async fn run(self) -> Result<(), ProxyError> {
        crate::transport::run(self).await
    }

    pub fn tool_count(&self) -> usize {
        self.inner.tools.len() + self.inner.exposed_operations.len() + self.inner.custom_tools.len()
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
        let result = self.dispatch_by_name(name, args, None).await?;
        if result.is_error {
            return Err(ProxyError::Other(result.into_text()));
        }
        Ok(result.into_text())
    }

    /// Route a validated tool call to its executor. Single source of dispatch
    /// for both `invoke_tool` and the MCP `call_tool` handler.
    async fn dispatch(&self, tool: &ToolSpec, args: Value) -> Result<ToolResult, ProxyError> {
        self.check_identity()?;
        match &tool.execution {
            ExecutionKind::Rest(_) => self.rest().execute(tool, args).await,
            ExecutionKind::GraphQL(_) => self.graphql().execute(tool, args).await,
        }
    }

    /// Resolve an internal capability and validate through its owning registry.
    /// Public exposure and caller permissions are checked by the entry points.
    fn resolve_and_validate(
        &self,
        name: &str,
        args: &mut Value,
        check_permission: impl FnOnce(&ToolSpec) -> Result<(), ProxyError>,
    ) -> Result<&ToolSpec, ProxyError> {
        let tool = self
            .inner
            .tools
            .get(name)
            .or_else(|| self.inner.operations.get(name))
            .ok_or_else(|| ProxyError::ToolNotFound(name.into()))?;
        check_permission(tool)?;
        if let ExecutionKind::Rest(operation) = &tool.execution {
            operation.normalize_query_aliases(args, &tool.input_schema)?;
        }
        if self.inner.tools.get(name).is_some() {
            self.inner.tools.validate(name, args)?;
        } else {
            self.inner.operations.validate(name, args)?;
        }
        Ok(tool)
    }

    async fn dispatch_by_name(
        &self,
        name: &str,
        mut args: Value,
        context: Option<&ToolContext>,
    ) -> Result<ToolResult, ProxyError> {
        self.check_identity()?;
        if self.inner.tools.get(name).is_some() || self.inner.exposed_operations.contains(name) {
            let tool = self.resolve_and_validate(name, &mut args, |_| Ok(()))?;
            return self.dispatch(tool, args).await;
        }
        if let Some(tool) = self.inner.custom_tools.get(name) {
            self.inner.custom_tools.validate(name, &args)?;
            let invoker = ScopedInvoker {
                server: self,
                allow_mutation: tool.hints.read_only != Some(true),
            };
            return tool.handler.call(&invoker, args).await;
        }
        if let Some(tool) = self.inner.custom_tools.get_contextual(name) {
            let Some(context) = context else {
                return Err(ProxyError::Validation(format!(
                    "{name} requires an MCP request context and cannot be invoked internally"
                )));
            };
            self.inner.custom_tools.validate(name, &args)?;
            let invoker = ScopedInvoker {
                server: self,
                allow_mutation: tool.hints.read_only != Some(true),
            };
            return tool.handler.call(context, &invoker, args).await;
        }
        Err(ProxyError::ToolNotFound(name.to_string()))
    }

    /// Materialize a task and run the call in it.
    ///
    /// The task is durably observable before this returns, so the client can
    /// poll as soon as it sees the handle.
    fn spawn_task(
        &self,
        name: std::borrow::Cow<'static, str>,
        args: Value,
        context: RequestContext<RoleServer>,
        spec: TaskSpec,
        owner: SessionId,
    ) -> Result<Task, ProxyError> {
        // Count and insert under one guard: a check-then-act across two lock
        // acquisitions lets concurrent calls all observe room and all spawn.
        let mut owners = self.task_owners();
        let manager = self.inner.tasks.clone();
        // Prune every entry the manager no longer resolves: a session that
        // creates tasks and never calls again would otherwise keep its entries
        // for the process lifetime. Bounded by retained tasks, not by history.
        owners.retain(|id, _| manager.get_task(id).is_ok());
        let in_flight = owners
            .iter()
            .filter(|(_, scope)| **scope == owner)
            .filter(|(id, _)| {
                manager
                    .get_task(id)
                    .is_ok_and(|task| !task.status().is_terminal())
            })
            .count();
        if in_flight >= self.inner.task_limit {
            return Err(ProxyError::Validation(format!(
                "too many in-flight tasks for this session (limit {})",
                self.inner.task_limit
            )));
        }

        let server = self.clone();
        let task = manager.spawn(spec.options, move |task_context| {
            Box::pin(async move {
                // Dropping the guard aborts the watcher even if this future is
                // dropped mid-call, which a plain `abort()` after the await
                // would miss.
                let cancellation = crate::custom::task_cancellation(&task_context);
                let tool_context =
                    ToolContext::for_task(context, cancellation.token(), task_context.clone());
                let outcome = server
                    .dispatch_by_name(&name, args, Some(&tool_context))
                    .await;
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
        });
        owners.insert(task.task_id.clone(), owner);
        Ok(task)
    }

    fn task_owners(&self) -> std::sync::MutexGuard<'_, HashMap<String, SessionId>> {
        self.inner
            .task_owners
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Reject `tasks/*` for a task another session created. The id is opaque,
    /// so a foreign id looks exactly like an unknown one.
    fn check_task_owner(
        &self,
        task_id: &str,
        context: &RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        let scope = SessionId::for_task_scope(
            context.extensions.get::<axum::http::request::Parts>(),
            self.inner.config.http_stateless,
        );
        let owners = self.task_owners();
        match (owners.get(task_id), scope) {
            (Some(owner), Ok(scope)) if *owner == scope => Ok(()),
            _ => Err(McpError::invalid_params(
                format!("unknown task: {task_id}"),
                None,
            )),
        }
    }

    fn forget_task_owner(&self, task_id: &str) {
        self.task_owners().remove(task_id);
    }

    /// Same validation the inline dispatch performs, without running the call.
    fn validate_dispatch(&self, name: &str, args: &mut Value) -> Result<(), ProxyError> {
        self.check_identity()?;
        if self.inner.tools.get(name).is_some() || self.inner.exposed_operations.contains(name) {
            // Normalization is idempotent, so the dispatch below reuses the
            // caller's payload instead of a copy (arguments can carry media).
            self.resolve_and_validate(name, args, |_| Ok(()))?;
            return Ok(());
        }
        if self.inner.custom_tools.get(name).is_some()
            || self.inner.custom_tools.get_contextual(name).is_some()
        {
            self.inner.custom_tools.validate(name, args)?;
            return Ok(());
        }
        Err(ProxyError::ToolNotFound(name.to_string()))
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

    /// Answer one completion request, trimming duplicates and empty values and
    /// capping the result. Returns the page and the pre-cap count so callers can
    /// report truncation.
    pub async fn complete_arguments_page(
        &self,
        reference: CompletionReference,
        argument: &str,
        value: &str,
        context: std::collections::HashMap<String, String>,
    ) -> Result<(Vec<String>, usize), ProxyError> {
        let Some(provider) = &self.inner.completion_provider else {
            return Ok((Vec::new(), 0));
        };
        let request = CompletionRequest {
            reference,
            argument: argument.to_string(),
            value: value.to_string(),
            context,
        };
        let values = provider.complete(&request).await?;
        let mut seen = std::collections::HashSet::new();
        let mut unique: Vec<String> = values
            .into_iter()
            .filter(|value| !value.is_empty() && seen.insert(value.clone()))
            .collect();
        let total = unique.len();
        unique.truncate(CompletionInfo::MAX_VALUES);
        Ok((unique, total))
    }

    /// Capped completion values, as returned to simple callers.
    pub async fn complete_arguments(
        &self,
        reference: CompletionReference,
        argument: &str,
        value: &str,
        context: std::collections::HashMap<String, String>,
    ) -> Result<Vec<String>, ProxyError> {
        Ok(self
            .complete_arguments_page(reference, argument, value, context)
            .await?
            .0)
    }

    /// Map a protocol completion request and build the protocol result.
    pub async fn complete_result(
        &self,
        request: CompleteRequestParams,
    ) -> Result<CompleteResult, ProxyError> {
        let reference = match request.r#ref {
            CompletionRef::Prompt(prompt) => CompletionReference::Prompt { name: prompt.name },
            CompletionRef::Resource(resource) => {
                CompletionReference::ResourceTemplate { uri: resource.uri }
            }
            _ => {
                return Err(ProxyError::Validation(
                    "unsupported completion reference".into(),
                ))
            }
        };
        let context = request
            .context
            .and_then(|context| context.arguments)
            .unwrap_or_default();
        let (values, total) = self
            .complete_arguments_page(
                reference,
                &request.argument.name,
                &request.argument.value,
                context,
            )
            .await?;
        let truncated = total > values.len();
        let mut completion = CompletionInfo::new(values).map_err(ProxyError::Other)?;
        completion.total = Some(total as u32);
        completion.has_more = Some(truncated);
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
                    .filter(|entry| self.inner.resources.get(&entry.uri).is_none())
                    .map(|entry| {
                        Resource::new(entry.uri, entry.name)
                            .with_description(entry.description)
                            .with_mime_type(entry.mime_type)
                    }),
            );
        }
        resources
    }

    /// Declared resource templates, if a provider is registered.
    pub fn resource_templates(&self) -> Vec<ResourceTemplate> {
        self.inner
            .resource_provider
            .as_ref()
            .map(|provider| {
                provider
                    .templates()
                    .into_iter()
                    .map(|entry| {
                        let mut template = ResourceTemplate::new(entry.uri_template, entry.name)
                            .with_description(entry.description)
                            .with_mime_type(entry.mime_type);
                        if let Some(title) = entry.title {
                            template = template.with_title(title);
                        }
                        template
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Read a resource: a static spec first, then the registered provider.
    pub async fn read_resource_content_any(
        &self,
        uri: &str,
    ) -> Result<ResourceContents, ProxyError> {
        match self.read_resource_content(uri) {
            Ok(content) => {
                let mime = self
                    .inner
                    .resources
                    .get(uri)
                    .map(|resource| resource.mime_type.as_str())
                    .unwrap_or("application/json");
                return Ok(ResourceContents::text(content, uri).with_mime_type(mime));
            }
            Err(ProxyError::ResourceNotFound(_)) => {}
            Err(error) => return Err(error),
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
        if let Some(name) = uri.strip_prefix("schema://operation/") {
            let operation = self
                .inner
                .operations
                .get(name)
                .or_else(|| self.inner.tools.get(name))
                .ok_or_else(|| ProxyError::ResourceNotFound(uri.into()))?;
            return Ok(serde_json::json!({"name":operation.name,"description":operation.description,"inputSchema":operation.input_schema,"execution":operation.execution}).to_string());
        }
        let resource = self
            .inner
            .resources
            .get(uri)
            .ok_or_else(|| ProxyError::ResourceNotFound(uri.to_string()))?;
        Ok(resource.content.to_string())
    }
}

#[async_trait::async_trait]
impl OperationInvoker for McpProxyServer {
    async fn invoke_read_only(
        &self,
        name: &str,
        mut arguments: Value,
    ) -> Result<ToolResult, ProxyError> {
        let tool = self.resolve_and_validate(name, &mut arguments, |tool| {
            if tool.hints.read_only != Some(true) {
                return Err(ProxyError::Validation(format!(
                    "custom tools may invoke only generated read-only tools: {name}"
                )));
            }
            Ok(())
        })?;
        self.dispatch(tool, arguments).await
    }
    async fn stream_read_only(
        &self,
        name: &str,
        mut arguments: Value,
    ) -> Result<reqwest::Response, ProxyError> {
        let tool = self.resolve_and_validate(name, &mut arguments, |tool| {
            if tool.hints.read_only != Some(true)
                || !matches!(tool.execution, ExecutionKind::Rest(_))
            {
                return Err(ProxyError::Validation(format!(
                    "only generated read-only REST operations may stream: {name}"
                )));
            }
            Ok(())
        })?;
        self.check_identity()?;
        self.rest().open_response(tool, &arguments).await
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
        let tool = self
            .server
            .resolve_and_validate(name, &mut arguments, |_| Ok(()))?;
        self.server.dispatch(tool, arguments).await
    }
}

impl McpProxyServerBuilder {
    pub fn new(config: ProxyConfig) -> Self {
        Self {
            config,
            auth: None,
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
        mut self,
        tools: impl IntoIterator<Item = ToolSpec>,
    ) -> Result<Self, ProxyError> {
        for tool in tools {
            self.offered_tools.insert(tool.name.clone());
            if !self.disabled_tools.contains(&tool.name) {
                if self.custom_tools.contains(&tool.name) {
                    return Err(ProxyError::DuplicateTool(tool.name));
                }
                self.tools.register(tool)?;
            }
        }
        Ok(self)
    }

    pub fn tools(mut self, tools: &[ToolSpec]) -> Result<Self, ProxyError> {
        self.offered_tools
            .extend(tools.iter().map(|tool| tool.name.clone()));
        let tools: Vec<_> = tools
            .iter()
            .filter(|tool| !self.disabled_tools.contains(&tool.name))
            .collect();
        if let Some(duplicate) = tools
            .iter()
            .find(|tool| self.custom_tools.contains(&tool.name))
        {
            return Err(ProxyError::DuplicateTool(duplicate.name.clone()));
        }
        self.tools.register_many(tools.into_iter().cloned())?;
        Ok(self)
    }

    /// Record offered names, drop disabled tools, and reject names already
    /// taken by generated tools.
    fn admit_custom<'a, T>(
        &mut self,
        tools: &'a [T],
        name: impl Fn(&T) -> &str,
    ) -> Result<impl Iterator<Item = &'a T>, ProxyError> {
        self.offered_tools
            .extend(tools.iter().map(|tool| name(tool).to_string()));
        let tools: Vec<_> = tools
            .iter()
            .filter(|tool| !self.disabled_tools.contains(name(tool)))
            .collect();
        if let Some(duplicate) = tools
            .iter()
            .find(|tool| self.tools.get(name(tool)).is_some())
        {
            return Err(ProxyError::DuplicateTool(name(duplicate).to_string()));
        }
        Ok(tools.into_iter())
    }

    pub fn contextual_tools(mut self, tools: &[ContextualToolSpec]) -> Result<Self, ProxyError> {
        let tools = self.admit_custom(tools, |tool| &tool.name)?;
        self.custom_tools.register_contextual_many(tools.cloned())?;
        Ok(self)
    }

    pub fn custom_tools(mut self, tools: &[CustomToolSpec]) -> Result<Self, ProxyError> {
        let tools = self.admit_custom(tools, |tool| &tool.name)?;
        self.custom_tools.register_many(tools.cloned())?;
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
        let mut tool_metadata = self
            .tools
            .iter()
            .map(tool_spec_to_rmcp)
            .chain(exposed_operations.iter().map(|name| {
                if self.tools.get(name).is_some() || self.custom_tools.contains(name) {
                    return Err(ProxyError::DuplicateTool(name.clone()));
                }
                let spec = self.operations.get(name).expect("registered descriptor");
                // Validate schemas at startup for public tools. Internal schemas
                // are compiled lazily on first invocation.
                self.operations.ensure_schema(name)?;
                tool_spec_to_rmcp(spec)
            }))
            .chain(self.custom_tools.iter().map(|spec| {
                metadata_to_rmcp(
                    &spec.name,
                    &spec.description,
                    &spec.input_schema,
                    &spec.hints,
                )
            }))
            .chain(self.custom_tools.iter_contextual().map(|spec| {
                metadata_to_rmcp(
                    &spec.name,
                    &spec.description,
                    &spec.input_schema,
                    &spec.hints,
                )
            }))
            .collect::<Result<Vec<_>, _>>()?;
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
                tools: self.tools,
                operations: self.operations,
                exposed_operations,
                tool_metadata,
                custom_tools: self.custom_tools,
                task_tools,
                tasks: TaskManager::new(),
                task_owners: std::sync::Mutex::new(HashMap::new()),
                task_limit: self.task_limit,
                prompts: self.prompts,
                resources: self.resources,
                resource_provider: self.resource_provider,
                completion_provider: self.completion_provider,
                rest,
                graphql,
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

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, McpError> {
        let mut args = request
            .arguments
            .map(Value::Object)
            .unwrap_or_else(|| Value::Object(Default::default()));

        let scoped = context
            .extensions
            .get::<axum::http::request::Parts>()
            .and_then(|parts| parts.extensions.get::<crate::auth::HttpIdentity>())
            .map(|identity| self.with_request_auth(identity.auth.clone()));
        let server = scoped.as_ref().unwrap_or(self);
        if let Some(spec) = server.inner.task_tools.get(request.name.as_ref()) {
            let declared = context
                .client_capabilities()
                .is_some_and(|capabilities| capabilities.supports_tasks());
            if spec.mode == TaskMode::Required && !declared {
                return Err(McpError::missing_required_client_capability(
                    ClientCapabilities::builder().enable_tasks().build(),
                ));
            }
            let scope = SessionId::for_task_scope(
                context.extensions.get::<axum::http::request::Parts>(),
                server.inner.config.http_stateless,
            );
            if declared {
                match scope {
                    Ok(owner) => {
                        // A call the server already knows is invalid should fail
                        // now, not as a task the client has to poll about.
                        if let Err(error) = server.validate_dispatch(&request.name, &mut args) {
                            return Ok(CallToolResult::error(vec![ContentBlock::text(
                                error.to_string(),
                            )])
                            .into());
                        }
                        let task = server.spawn_task(
                            request.name.clone(),
                            args,
                            context,
                            spec.clone(),
                            owner,
                        )?;
                        return Ok(CallToolResponse::Task(rmcp::model::CreateTaskResult::new(
                            task,
                        )));
                    }
                    // No session to own a task: `Optional` keeps its inline
                    // half rather than refusing the call outright.
                    Err(_) if spec.mode == TaskMode::Optional => {}
                    Err(error) => return Err(error.into()),
                }
            }
        }
        let tool_context = ToolContext::new(context.clone());
        match server
            .dispatch_by_name(&request.name, args, Some(&tool_context))
            .await
        {
            Ok(result) => Ok(result_to_call(result, &request.name).into()),
            Err(err) => Ok(CallToolResult::error(vec![ContentBlock::text(err.to_string())]).into()),
        }
    }

    async fn get_task(
        &self,
        request: GetTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<GetTaskResult, McpError> {
        self.check_task_owner(&request.task_id, &context)?;
        match self.inner.tasks.get_task(&request.task_id) {
            Ok(task) => Ok(GetTaskResult::new(task)),
            Err(error) => {
                // Expired or evicted: the id is gone for everyone.
                self.forget_task_owner(&request.task_id);
                Err(error)
            }
        }
    }

    async fn update_task(
        &self,
        request: UpdateTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        self.check_task_owner(&request.task_id, &context)?;
        match self
            .inner
            .tasks
            .update_task(&request.task_id, request.input_responses)
        {
            Ok(()) => Ok(()),
            Err(error) => {
                self.forget_task_owner(&request.task_id);
                Err(error)
            }
        }
    }

    async fn cancel_task(
        &self,
        request: CancelTaskParams,
        context: RequestContext<RoleServer>,
    ) -> Result<(), McpError> {
        self.check_task_owner(&request.task_id, &context)?;
        match self.inner.tasks.cancel_task(&request.task_id) {
            Ok(()) => Ok(()),
            Err(error) => {
                self.forget_task_owner(&request.task_id);
                Err(error)
            }
        }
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
        let arguments = request
            .arguments
            .map(Value::Object)
            .unwrap_or_else(|| Value::Object(Default::default()));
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

fn tool_spec_to_rmcp(spec: &ToolSpec) -> Result<Tool, ProxyError> {
    metadata_to_rmcp(
        &spec.name,
        &spec.description,
        &spec.input_schema,
        &spec.hints,
    )
}

fn metadata_to_rmcp(
    name: &str,
    description: &str,
    input_schema: &Value,
    hints: &crate::tools::ToolHints,
) -> Result<Tool, ProxyError> {
    let schema_obj = input_schema
        .as_object()
        .cloned()
        .ok_or_else(|| ProxyError::Validation("tool input_schema must be an object".to_string()))?;
    let mut tool = Tool::new(
        name.to_string(),
        description.to_string(),
        Arc::new(schema_obj),
    );

    tool.title = hints.title.clone();
    if let Some(schema) = &hints.output_schema {
        let obj = schema.as_object().cloned().ok_or_else(|| {
            ProxyError::Validation("tool output_schema must be an object".to_string())
        })?;
        tool.output_schema = Some(Arc::new(obj));
    }
    // Emit annotations only when at least one hint is set, so we don't override
    // client defaults with a wall of `null`s.
    if hints.title.is_some()
        || hints.read_only.is_some()
        || hints.destructive.is_some()
        || hints.idempotent.is_some()
        || hints.open_world.is_some()
    {
        tool.annotations = Some(ToolAnnotations::from_raw(
            hints.title.clone(),
            hints.read_only,
            hints.destructive,
            hints.idempotent,
            hints.open_world,
        ));
    }
    Ok(tool)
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
        let tool = tool_spec_to_rmcp(&spec).unwrap();
        assert_eq!(tool.title.as_deref(), Some("Get pet"));
        assert!(tool.output_schema.is_some());
        let ann = tool.annotations.unwrap();
        assert_eq!(ann.read_only_hint, Some(true));
        assert_eq!(ann.idempotent_hint, Some(true));
        assert_eq!(ann.open_world_hint, Some(true));
    }

    #[test]
    fn no_annotations_when_no_hints() {
        let tool = tool_spec_to_rmcp(&rest_spec(ToolHints::default())).unwrap();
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
