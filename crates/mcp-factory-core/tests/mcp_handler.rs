mod common;

use std::sync::{Arc, Mutex};

use mcp_factory_core::{
    async_trait, user_message, ArgumentInfo, AuthConfig, CompleteRequestParams, CompletionContext,
    CompletionProvider, ContextualToolHandler, ContextualToolSpec, CustomToolHandler,
    CustomToolSpec, McpProxyServer, Prompt, PromptArgument, PromptHandler, PromptMessage,
    PromptReference, PromptSpec, ProxyConfig, ProxyError, ReadOnlyToolInvoker, Reference, Resource,
    ResourcePayload, ResourceProvider, ResourceTemplate, ToolContext, ToolHints, ToolResult,
};
use rmcp::handler::server::ServerHandler;
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn forwards_bearer_token() {
    temp_env::with_var("MCP_FACTORY_BEARER_TOKEN", Some("secret-token"), || async {
        let mock_server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/pets/1"))
            .and(header("authorization", "Bearer secret-token"))
            .respond_with(ResponseTemplate::new(200).set_body_string("{}"))
            .mount(&mock_server)
            .await;

        let mut config = common::proxy_config(&mock_server.uri());
        config.auth = AuthConfig::bearer();
        let server = McpProxyServer::builder(config)
            .tools(&[common::rest_get_pet_tool()])
            .unwrap()
            .build()
            .unwrap();

        server
            .invoke_tool("get_pet", json!({"petId": 1}))
            .await
            .unwrap();
    })
    .await;
}

#[tokio::test]
async fn lists_and_reads_resources() {
    let config = ProxyConfig::default();
    let resources = common::sample_resources();
    let server = McpProxyServer::builder(config)
        .resources(&resources)
        .unwrap()
        .build()
        .unwrap();

    assert_eq!(server.tool_count(), 0);
    let content = server.read_resource_content("schema://openapi").unwrap();
    assert!(content.contains("openapi"));
    let resource = server
        .read_resource_content_any("schema://openapi")
        .await
        .unwrap();
    let mcp_factory_core::ResourceContents::TextResourceContents {
        text, mime_type, ..
    } = resource
    else {
        panic!("expected a text resource");
    };
    assert_eq!(text, content);
    assert_eq!(mime_type.as_deref(), Some("application/yaml"));
}

#[tokio::test]
async fn rejects_invalid_tool_args() {
    let mock_server = MockServer::start().await;
    let config = common::proxy_config(&mock_server.uri());
    let server = McpProxyServer::builder(config)
        .tools(&[common::rest_get_pet_tool()])
        .unwrap()
        .build()
        .unwrap();

    assert!(server.invoke_tool("get_pet", json!({})).await.is_err());
}

#[tokio::test]
async fn registers_multiple_tools() {
    let config = ProxyConfig::default();
    let server = McpProxyServer::builder(config)
        .tools(&[common::rest_get_pet_tool(), common::rest_create_pet_tool()])
        .unwrap()
        .build()
        .unwrap();

    let mut names = server.tool_names();
    assert_eq!(server.tool_count(), names.len());
    names.sort();
    assert_eq!(names, vec!["create_pet", "get_pet"]);
}

struct PetSummaryHandler {
    source_tool: &'static str,
}

#[async_trait]
impl CustomToolHandler for PetSummaryHandler {
    async fn call(
        &self,
        invoker: &dyn ReadOnlyToolInvoker,
        arguments: serde_json::Value,
    ) -> Result<ToolResult, ProxyError> {
        let source = invoker
            .invoke_read_only(self.source_tool, arguments)
            .await?;
        let pet = source
            .structured
            .ok_or_else(|| ProxyError::Other("source returned no JSON".to_string()))?;
        let name = pet["name"]
            .as_str()
            .ok_or_else(|| ProxyError::Other("source returned no pet name".to_string()))?;
        let structured = json!({"summary": format!("pet: {name}")});
        Ok(ToolResult::text(structured.to_string()).with_structured(Some(structured)))
    }
}

fn custom_pet_summary(source_tool: &'static str) -> CustomToolSpec {
    CustomToolSpec {
        name: "report_pet".to_string(),
        description: "Summarize a pet".to_string(),
        input_schema: json!({
            "type": "object",
            "properties": {"petId": {"type": "integer"}},
            "required": ["petId"]
        }),
        hints: ToolHints {
            read_only: Some(true),
            destructive: Some(false),
            idempotent: Some(true),
            ..Default::default()
        },
        handler: Arc::new(PetSummaryHandler { source_tool }),
    }
}

#[tokio::test]
async fn custom_tool_invokes_and_transforms_read_only_generated_tool() {
    let mock_server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/pets/7"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"name": "Mochi"})))
        .mount(&mock_server)
        .await;

    let mut source = common::rest_get_pet_tool();
    source.hints.read_only = Some(true);
    let server = McpProxyServer::builder(common::proxy_config(&mock_server.uri()))
        .tools(&[source])
        .unwrap()
        .custom_tools(&[custom_pet_summary("get_pet")])
        .unwrap()
        .build()
        .unwrap();

    let mut names = server.tool_names();
    names.sort();
    assert_eq!(names, ["get_pet", "report_pet"]);
    assert_eq!(server.tool_count(), 2);
    assert_eq!(
        server
            .invoke_tool("report_pet", json!({"petId": 7}))
            .await
            .unwrap(),
        r#"{"summary":"pet: Mochi"}"#
    );
    assert!(server
        .invoke_tool("report_pet", json!({"petId": "wrong"}))
        .await
        .unwrap_err()
        .to_string()
        .contains("invalid arguments for report_pet"));
}

#[tokio::test]
async fn custom_tool_cannot_invoke_generated_mutation() {
    let server = McpProxyServer::builder(ProxyConfig::default())
        .tools(&[common::rest_create_pet_tool()])
        .unwrap()
        .custom_tools(&[custom_pet_summary("create_pet")])
        .unwrap()
        .build()
        .unwrap();

    let error = server
        .invoke_tool("report_pet", json!({"petId": 7}))
        .await
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "validation error: custom tools may invoke only generated read-only tools: create_pet"
    );
}

#[test]
fn rejects_duplicate_names_across_generated_and_custom_tools() {
    let mut generated = common::rest_get_pet_tool();
    generated.name = "report_pet".to_string();
    let custom = custom_pet_summary("get_pet");

    let generated_first = McpProxyServer::builder(ProxyConfig::default())
        .tools(std::slice::from_ref(&generated))
        .unwrap()
        .custom_tools(std::slice::from_ref(&custom));
    let generated_first = match generated_first {
        Ok(_) => panic!("duplicate generated/custom name was accepted"),
        Err(error) => error,
    };
    assert_eq!(
        generated_first.to_string(),
        "duplicate tool name: report_pet"
    );

    let custom_first = McpProxyServer::builder(ProxyConfig::default())
        .custom_tools(&[custom])
        .unwrap()
        .tools(&[generated]);
    let custom_first = match custom_first {
        Ok(_) => panic!("duplicate custom/generated name was accepted"),
        Err(error) => error,
    };
    assert_eq!(custom_first.to_string(), "duplicate tool name: report_pet");
}

mod temp_env {
    use std::env;

    pub async fn with_var<F, Fut>(key: &str, value: Option<&str>, f: F) -> Fut::Output
    where
        F: FnOnce() -> Fut,
        Fut: std::future::Future,
    {
        let previous = env::var(key).ok();
        match value {
            Some(v) => env::set_var(key, v),
            None => env::remove_var(key),
        }
        let out = f().await;
        match previous {
            Some(v) => env::set_var(key, v),
            None => env::remove_var(key),
        }
        out
    }
}

const PET_PROFILES: &[(&str, &[&str])] = &[
    ("get_pet", &["read"]),
    ("create_pet", &["write"]),
    ("report_pet", &["read", "reports"]),
];

fn profiled_server(
    profiles: Option<&[&str]>,
    profiles_first: bool,
) -> Result<Vec<String>, ProxyError> {
    let config = ProxyConfig {
        profiles: profiles.map(|names| names.iter().map(|name| name.to_string()).collect()),
        ..ProxyConfig::default()
    };
    let tools = [
        common::rest_get_pet_tool(),
        common::rest_create_pet_tool(),
        common::graphql_user_tool(),
    ];
    let custom = [custom_pet_summary("get_pet")];
    let builder = McpProxyServer::builder(config);
    let builder = if profiles_first {
        builder
            .tool_profiles(PET_PROFILES)?
            .tools(&tools)?
            .custom_tools(&custom)?
    } else {
        builder
            .tools(&tools)?
            .custom_tools(&custom)?
            .tool_profiles(PET_PROFILES)?
    };
    let server = builder.build()?;
    for tool in server.tool_metadata() {
        assert_eq!(server.get_tool(&tool.name).as_ref(), Some(tool));
    }
    assert!(server.get_tool("unknown").is_none());
    let mut names = server.tool_names();
    assert_eq!(
        server.get_tool("create_pet").is_some(),
        names.iter().any(|name| name == "create_pet")
    );
    names.sort();
    Ok(names)
}

#[test]
fn tool_profiles_filter_generated_and_custom_tools_in_either_order() {
    for profiles_first in [true, false] {
        // Unassigned tools (get_user) are always exposed.
        assert_eq!(
            profiled_server(None, profiles_first).unwrap(),
            vec!["create_pet", "get_pet", "get_user", "report_pet"]
        );
        assert_eq!(
            profiled_server(Some(&["read"]), profiles_first).unwrap(),
            vec!["get_pet", "get_user", "report_pet"]
        );
        assert_eq!(
            profiled_server(Some(&["write"]), profiles_first).unwrap(),
            vec!["create_pet", "get_user"]
        );
        assert_eq!(
            profiled_server(Some(&["all"]), profiles_first).unwrap(),
            vec!["create_pet", "get_pet", "get_user", "report_pet"]
        );
        assert_eq!(
            profiled_server(Some(&[]), profiles_first).unwrap(),
            vec!["get_user"]
        );
    }
}

#[test]
fn unknown_tool_profile_is_a_config_error() {
    let error = profiled_server(Some(&["read", "raed"]), true).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("\"raed\""), "{message}");
    assert!(message.contains("all, read, reports, write"), "{message}");
}

struct CreateViaInvoker;

#[async_trait]
impl CustomToolHandler for CreateViaInvoker {
    async fn call(
        &self,
        invoker: &dyn ReadOnlyToolInvoker,
        arguments: serde_json::Value,
    ) -> Result<ToolResult, ProxyError> {
        invoker.invoke_mutating("create_pet", arguments).await
    }
}

fn create_via_invoker(read_only: bool) -> CustomToolSpec {
    CustomToolSpec {
        name: "create_via_invoker".to_string(),
        description: "Create a pet through the invoker".to_string(),
        input_schema: json!({"type": "object"}),
        hints: ToolHints {
            read_only: Some(read_only),
            ..Default::default()
        },
        handler: Arc::new(CreateViaInvoker),
    }
}

#[tokio::test]
async fn only_non_read_only_custom_tools_may_invoke_mutating_tools() {
    let mock_server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/pets"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 1, "name": "Mochi"})))
        .expect(1)
        .mount(&mock_server)
        .await;

    for read_only in [false, true] {
        let server = McpProxyServer::builder(common::proxy_config(&mock_server.uri()))
            .tools(&[common::rest_create_pet_tool()])
            .unwrap()
            .custom_tools(&[create_via_invoker(read_only)])
            .unwrap()
            .build()
            .unwrap();
        let result = server
            .invoke_tool("create_via_invoker", json!({"name": "Mochi"}))
            .await;
        if read_only {
            let message = result.unwrap_err().to_string();
            assert!(
                message.contains("may not invoke mutating tools"),
                "{message}"
            );
        } else {
            assert!(result.unwrap().contains("Mochi"));
        }
    }
}

#[test]
fn misspelled_tool_in_profile_assignment_is_a_config_error() {
    let assignments: &[(&str, &[&str])] = &[("get_pet", &["read"]), ("creat_pet", &["write"])];
    let error = McpProxyServer::builder(ProxyConfig::default())
        .tool_profiles(assignments)
        .unwrap()
        .tools(&[common::rest_get_pet_tool(), common::rest_create_pet_tool()])
        .unwrap()
        .build()
        .err()
        .unwrap()
        .to_string();
    assert!(error.contains("unknown tool(s): creat_pet"), "{error}");

    // A disabled-but-offered tool is known, not unknown.
    let config = ProxyConfig {
        profiles: Some(vec!["read".to_string()]),
        ..ProxyConfig::default()
    };
    let assignments: &[(&str, &[&str])] = &[("get_pet", &["read"]), ("create_pet", &["write"])];
    let server = McpProxyServer::builder(config)
        .tool_profiles(assignments)
        .unwrap()
        .tools(&[common::rest_get_pet_tool(), common::rest_create_pet_tool()])
        .unwrap()
        .build()
        .unwrap();
    assert_eq!(server.tool_names(), vec!["get_pet"]);
}

#[tokio::test]
async fn mutation_redirect_is_not_followed_or_replayed() {
    let remote = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/pets"))
        .respond_with(
            ResponseTemplate::new(307).insert_header("Location", format!("{}/other", remote.uri())),
        )
        .expect(1)
        .mount(&remote)
        .await;
    Mock::given(method("POST"))
        .and(path("/other"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": "unapproved"})))
        .expect(0)
        .mount(&remote)
        .await;
    let server = McpProxyServer::builder(common::proxy_config(&remote.uri()))
        .tools(&[common::rest_create_pet_tool()])
        .unwrap()
        .build()
        .unwrap();
    assert!(server
        .invoke_tool("create_pet", json!({"name": "approved"}))
        .await
        .is_err());
    let requests = remote.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].url.path(), "/pets");
}

#[tokio::test]
async fn mutation_failure_remains_one_attempt() {
    let remote = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/pets"))
        .respond_with(ResponseTemplate::new(503).set_body_string("uncertain provider outcome"))
        .expect(1)
        .mount(&remote)
        .await;
    let server = McpProxyServer::builder(common::proxy_config(&remote.uri()))
        .tools(&[common::rest_create_pet_tool()])
        .unwrap()
        .build()
        .unwrap();
    assert!(server
        .invoke_tool("create_pet", json!({"name": "approved"}))
        .await
        .is_err());
    assert_eq!(remote.received_requests().await.unwrap().len(), 1);
}

struct TestProvider;

#[async_trait]
impl ResourceProvider for TestProvider {
    fn resources(&self) -> Vec<Resource> {
        vec![Resource::new("test://text", "Text")
            .with_description("text")
            .with_mime_type("text/plain")
            .with_size(5)]
    }

    fn templates(&self) -> Vec<ResourceTemplate> {
        vec![ResourceTemplate::new("test://item/{id}", "Item")
            .with_title("Item details")
            .with_description("one item")
            .with_mime_type("application/json")]
    }

    async fn read(&self, uri: &str) -> Result<Option<ResourcePayload>, ProxyError> {
        Ok(match uri {
            "test://text" => Some(ResourcePayload::text("hello", "text/plain")),
            "test://blob" => Some(ResourcePayload {
                body: mcp_factory_core::resources::ResourceBody::Blob(vec![0, 1, 2, 255]),
                mime_type: "application/octet-stream".into(),
            }),
            _ => None,
        })
    }
}

#[tokio::test]
async fn provider_resources_are_read_and_templated() {
    let server = McpProxyServer::builder(ProxyConfig::default())
        .resource_provider(Arc::new(TestProvider))
        .build()
        .unwrap();

    assert_eq!(server.resource_entries()[0].size, Some(5));
    let text = server
        .read_resource_content_any("test://text")
        .await
        .unwrap();
    match text {
        mcp_factory_core::ResourceContents::TextResourceContents { text, .. } => {
            assert_eq!(text, "hello")
        }
        other => panic!("expected text resource, got {other:?}"),
    }

    let blob = server
        .read_resource_content_any("test://blob")
        .await
        .unwrap();
    use base64::Engine;
    match blob {
        mcp_factory_core::ResourceContents::BlobResourceContents { blob, .. } => {
            let decoded = base64::engine::general_purpose::STANDARD
                .decode(blob)
                .unwrap();
            assert_eq!(decoded, vec![0, 1, 2, 255]);
        }
        other => panic!("expected blob resource, got {other:?}"),
    }

    let templates = server.resource_templates();
    assert_eq!(templates.len(), 1);
    assert_eq!(templates[0].title.as_deref(), Some("Item details"));
    assert_eq!(templates[0].uri_template, "test://item/{id}");

    assert!(matches!(
        server.read_resource_content_any("test://missing").await,
        Err(ProxyError::ResourceNotFound(_))
    ));
}

struct EchoPrompt;

#[async_trait]
impl PromptHandler for EchoPrompt {
    async fn render(&self, arguments: serde_json::Value) -> Result<Vec<PromptMessage>, ProxyError> {
        Ok(vec![user_message(
            arguments["text"].as_str().unwrap_or("").to_string(),
        )])
    }
}

#[tokio::test]
async fn prompts_require_declared_arguments() {
    let metadata = Prompt::new(
        "echo",
        Some("echo"),
        Some(vec![
            PromptArgument::new("text")
                .with_required(true)
                .with_title("Message"),
            PromptArgument::new("suffix"),
        ]),
    )
    .with_title("Echo text");
    let prompt = PromptSpec::new(metadata.clone(), Arc::new(EchoPrompt));
    let server = McpProxyServer::builder(ProxyConfig::default())
        .prompts(&[prompt])
        .unwrap()
        .build()
        .unwrap();

    assert_eq!(server.prompt_metadata(), vec![metadata]);
    assert!(server
        .render_prompt("echo", json!({"text": "  "}))
        .await
        .is_err());
    let rendered = server
        .render_prompt("echo", json!({"text": "hi", "suffix": "!"}))
        .await
        .unwrap();
    assert_eq!(rendered.messages.len(), 1);
    assert!(server.render_prompt("echo", json!({})).await.is_err());
    assert!(server
        .render_prompt("missing", json!({"text": "hi"}))
        .await
        .is_err());
}

struct NoopContextual;

#[async_trait]
impl ContextualToolHandler for NoopContextual {
    async fn call(
        &self,
        _context: &ToolContext,
        _invoker: &dyn ReadOnlyToolInvoker,
        _arguments: serde_json::Value,
    ) -> Result<ToolResult, ProxyError> {
        Ok(ToolResult::text("ok"))
    }
}

struct NoopPlain;

#[async_trait]
impl CustomToolHandler for NoopPlain {
    async fn call(
        &self,
        _invoker: &dyn ReadOnlyToolInvoker,
        _arguments: serde_json::Value,
    ) -> Result<ToolResult, ProxyError> {
        Ok(ToolResult::text("ok"))
    }
}

fn contextual_spec() -> ContextualToolSpec {
    ContextualToolSpec {
        name: "shared".into(),
        description: "c".into(),
        input_schema: json!({"type": "object"}),
        hints: ToolHints::default(),
        handler: Arc::new(NoopContextual),
    }
}

fn plain_spec() -> CustomToolSpec {
    CustomToolSpec {
        name: "shared".into(),
        description: "c".into(),
        input_schema: json!({"type": "object"}),
        hints: ToolHints::default(),
        handler: Arc::new(NoopPlain),
    }
}

#[test]
fn duplicate_names_across_tool_kinds_are_rejected_in_both_orders() {
    let contextual_first =
        McpProxyServer::builder(ProxyConfig::default()).contextual_tools(&[contextual_spec()]);
    assert!(contextual_first
        .unwrap()
        .custom_tools(&[plain_spec()])
        .is_err());

    let plain_first = McpProxyServer::builder(ProxyConfig::default()).custom_tools(&[plain_spec()]);
    assert!(plain_first
        .unwrap()
        .contextual_tools(&[contextual_spec()])
        .is_err());
}

struct ToggleProvider {
    subscriptions: bool,
}

#[async_trait]
impl ResourceProvider for ToggleProvider {
    fn resources(&self) -> Vec<Resource> {
        vec![Resource::new("shared://resource", "provider copy")
            .with_description("collides with the static spec")
            .with_mime_type("text/plain")]
    }

    async fn read(&self, _uri: &str) -> Result<Option<ResourcePayload>, ProxyError> {
        Ok(None)
    }

    fn supports_subscriptions(&self) -> bool {
        self.subscriptions
    }
}

#[test]
fn subscription_capability_follows_the_provider() {
    let provider_with = McpProxyServer::builder(ProxyConfig::default())
        .resource_provider(Arc::new(ToggleProvider {
            subscriptions: true,
        }))
        .build()
        .unwrap();
    let resources = provider_with
        .capabilities()
        .resources
        .expect("resources capability");
    assert_eq!(resources.subscribe, Some(true));
    assert_eq!(resources.list_changed, Some(true));

    let provider_without = McpProxyServer::builder(ProxyConfig::default())
        .resource_provider(Arc::new(ToggleProvider {
            subscriptions: false,
        }))
        .build()
        .unwrap();
    let resources = provider_without
        .capabilities()
        .resources
        .expect("resources capability");
    assert_eq!(resources.subscribe, None);
    assert_eq!(resources.list_changed, Some(true));
}

#[tokio::test]
async fn provider_resources_do_not_duplicate_static_uris() {
    let static_spec = mcp_factory_core::ResourceSpec {
        uri: "shared://resource".into(),
        name: "static".into(),
        description: "static".into(),
        mime_type: "text/plain".into(),
        content: "static",
    };
    let server = McpProxyServer::builder(ProxyConfig::default())
        .resources(&[static_spec])
        .unwrap()
        .resource_provider(Arc::new(ToggleProvider {
            subscriptions: false,
        }))
        .build()
        .unwrap();

    let entries = server.resource_entries();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "static");
    let content = server
        .read_resource_content_any("shared://resource")
        .await
        .unwrap();
    let mcp_factory_core::ResourceContents::TextResourceContents {
        text, mime_type, ..
    } = content
    else {
        panic!("expected static text");
    };
    assert_eq!(text, "static");
    assert_eq!(mime_type.as_deref(), Some("text/plain"));
}

struct FixedCompletions;

#[async_trait]
impl CompletionProvider for FixedCompletions {
    async fn complete(&self, request: &CompleteRequestParams) -> Result<Vec<String>, ProxyError> {
        assert_eq!(request.argument.name, "note_id");
        let mut values = vec!["a".to_string(), "a".to_string(), String::new()];
        values.extend((0..150).map(|index| format!("value-{index}")));
        Ok(values)
    }
}

#[tokio::test]
async fn completion_results_are_deduped_and_capped() {
    let server = McpProxyServer::builder(ProxyConfig::default())
        .completion_provider(Arc::new(FixedCompletions))
        .build()
        .unwrap();
    assert!(server.capabilities().completions.is_some());

    let values = server
        .complete_result(CompleteRequestParams::new(
            Reference::for_prompt("p"),
            ArgumentInfo::new("note_id", ""),
        ))
        .await
        .unwrap();
    assert_eq!(values.completion.total, Some(151));
    assert_eq!(values.completion.has_more, Some(true));
    let values = values.completion.values;
    assert_eq!(values.len(), 100);
    assert_eq!(values[0], "a");
    assert!(!values.iter().any(|value| value.is_empty()));
    assert_eq!(values.iter().filter(|value| *value == "a").count(), 1);
}

#[tokio::test]
async fn completion_capability_is_absent_without_a_provider() {
    let server = McpProxyServer::builder(ProxyConfig::default())
        .build()
        .unwrap();
    assert!(server.capabilities().completions.is_none());
    assert!(server
        .complete_result(CompleteRequestParams::new(
            Reference::for_prompt("p"),
            ArgumentInfo::new("note_id", ""),
        ))
        .await
        .unwrap()
        .completion
        .values
        .is_empty());
}

struct RecordingCompletions {
    seen: Mutex<Option<CompleteRequestParams>>,
}

#[async_trait]
impl CompletionProvider for RecordingCompletions {
    async fn complete(&self, request: &CompleteRequestParams) -> Result<Vec<String>, ProxyError> {
        *self.seen.lock().unwrap() = Some(request.clone());
        Ok((0..152).map(|index| format!("value-{index}")).collect())
    }
}

#[tokio::test]
async fn complete_result_preserves_references_and_reports_truncation() {
    let provider = Arc::new(RecordingCompletions {
        seen: Mutex::new(None),
    });
    let server = McpProxyServer::builder(ProxyConfig::default())
        .completion_provider(provider.clone())
        .build()
        .unwrap();

    let mut context = std::collections::HashMap::new();
    context.insert("notebook_id".to_string(), "nb".to_string());
    let request = CompleteRequestParams::new(
        Reference::Prompt(PromptReference::new("summarize_note").with_title("Summarize note")),
        ArgumentInfo::new("note_id", "alp"),
    )
    .with_context(CompletionContext::with_arguments(context));

    let result = server.complete_result(request.clone()).await.unwrap();
    assert_eq!(result.completion.values.len(), 100);
    assert_eq!(result.completion.total, Some(152));
    assert_eq!(result.completion.has_more, Some(true));
    assert_eq!(provider.seen.lock().unwrap().as_ref(), Some(&request));

    let request = CompleteRequestParams::new(
        Reference::for_resource("upnote://tag/{tag}"),
        ArgumentInfo::new("tag", "work"),
    );
    server.complete_result(request.clone()).await.unwrap();
    assert_eq!(provider.seen.lock().unwrap().as_ref(), Some(&request));
}
