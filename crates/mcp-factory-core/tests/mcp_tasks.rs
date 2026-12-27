//! SEP-2663 task lifecycle over a real client/server pair.

use std::sync::Arc;
use std::time::Duration;

use mcp_factory_core::custom::{
    ContextualToolHandler, ContextualToolSpec, CustomToolHandler, CustomToolSpec, OperationInvoker,
};
use mcp_factory_core::tasks::{TaskMode, TaskOptions, TaskSpec};
use mcp_factory_core::tools::{ToolHints, ToolResult};
use mcp_factory_core::{McpProxyServer, ProxyError};
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CancelTaskParams, ClientCapabilities, ClientConfig,
    ErrorCode, GetTaskParams, Implementation, TaskStatus,
};
use rmcp::service::RunningService;
use rmcp::ServiceExt;
use serde_json::json;

mod common;

struct Echo;

#[async_trait::async_trait]
impl CustomToolHandler for Echo {
    async fn call(
        &self,
        _invoker: &dyn OperationInvoker,
        _arguments: serde_json::Value,
    ) -> Result<ToolResult, ProxyError> {
        Ok(ToolResult::text("echo"))
    }
}

struct Sleeper;

#[async_trait::async_trait]
impl ContextualToolHandler for Sleeper {
    async fn call(
        &self,
        context: &mcp_factory_core::custom::ToolContext,
        _invoker: &dyn OperationInvoker,
        _arguments: serde_json::Value,
    ) -> Result<ToolResult, ProxyError> {
        let cancellation = context.cancellation();
        tokio::select! {
            _ = cancellation.cancelled() => {
                Err(ProxyError::Other("cancelled".into()))
            }
            _ = tokio::time::sleep(Duration::from_secs(30)) => Ok(ToolResult::text("done")),
        }
    }
}

fn echo_spec() -> CustomToolSpec {
    CustomToolSpec {
        name: "echo".to_string(),
        description: "Echo".to_string(),
        input_schema: json!({"type": "object", "additionalProperties": false}),
        hints: ToolHints::default(),
        handler: Arc::new(Echo),
    }
}

fn sleeper_spec() -> ContextualToolSpec {
    ContextualToolSpec {
        name: "sleeper".to_string(),
        description: "Sleeps until cancelled".to_string(),
        input_schema: json!({"type": "object", "additionalProperties": false}),
        hints: ToolHints::default(),
        handler: Arc::new(Sleeper),
    }
}

fn server(spec: TaskSpec) -> McpProxyServer {
    McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .custom_tools(&[echo_spec()])
        .unwrap()
        .contextual_tools(&[sleeper_spec()])
        .unwrap()
        .task_tool("echo", spec.clone())
        .task_tool("sleeper", spec.with_poll_interval_ms(10))
        .build()
        .unwrap()
}

async fn serve(
    server: McpProxyServer,
) -> (
    RunningService<rmcp::service::RoleClient, ClientConfig>,
    tokio::task::JoinHandle<()>,
) {
    let (server_transport, client_transport) = tokio::io::duplex(8192);
    let handle = tokio::spawn(async move {
        let service = server.serve(server_transport).await.unwrap();
        let _ = service.waiting().await;
    });
    (
        client(
            ClientCapabilities::builder().enable_tasks().build(),
            client_transport,
        )
        .await,
        handle,
    )
}

async fn client(
    capabilities: ClientCapabilities,
    transport: tokio::io::DuplexStream,
) -> RunningService<rmcp::service::RoleClient, ClientConfig> {
    ClientConfig::new(capabilities, Implementation::from_build_env())
        .serve(transport)
        .await
        .unwrap()
}

async fn wait_terminal(
    client: &RunningService<rmcp::service::RoleClient, ClientConfig>,
    task_id: &str,
) -> TaskStatus {
    for _ in 0..200 {
        let info = client
            .peer()
            .get_task(GetTaskParams::new(task_id.to_string()))
            .await
            .unwrap();
        if info.task.status().is_terminal() {
            return info.task.status();
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("task {task_id} did not settle");
}

#[tokio::test]
async fn capability_is_advertised_only_when_a_tool_opts_in() {
    let plain = McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .custom_tools(&[echo_spec()])
        .unwrap()
        .build()
        .unwrap();
    assert!(!plain.capabilities().supports_tasks());

    assert!(server(TaskSpec::optional()).capabilities().supports_tasks());
}

#[tokio::test]
async fn an_unknown_task_tool_fails_the_build() {
    let Err(error) = McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .custom_tools(&[echo_spec()])
        .unwrap()
        .task_tool("missing", TaskSpec::optional())
        .build()
    else {
        panic!("an unknown task tool must fail the build");
    };
    assert!(error.to_string().contains("task_tool names unknown tool"));
}

#[tokio::test]
async fn optional_tool_runs_as_a_task_when_the_client_declares_it() {
    let (client, _server) = serve(server(TaskSpec::optional())).await;

    let response = client
        .call_tool_once(CallToolRequestParams::new("echo"))
        .await
        .unwrap();
    let create = match response {
        CallToolResponse::Task(create) => create,
        other => panic!("expected a task handle, got {other:?}"),
    };

    assert_eq!(
        wait_terminal(&client, &create.task.task_id).await,
        TaskStatus::Completed
    );
    // A retried poll after completion must still resolve, not look unknown.
    let again = client
        .peer()
        .get_task(GetTaskParams::new(create.task.task_id.clone()))
        .await
        .unwrap();
    assert_eq!(again.task.status(), TaskStatus::Completed);
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn optional_tool_runs_inline_without_the_extension() {
    let (server_transport, client_transport) = tokio::io::duplex(8192);
    let handle = tokio::spawn(async move {
        let service = server(TaskSpec::optional())
            .serve(server_transport)
            .await
            .unwrap();
        let _ = service.waiting().await;
    });
    let client = client(ClientCapabilities::default(), client_transport).await;

    let response = client
        .call_tool_once(CallToolRequestParams::new("echo"))
        .await
        .unwrap();
    assert!(matches!(response, CallToolResponse::Complete(_)));
    client.cancel().await.unwrap();
    let _ = handle.await;
}

#[tokio::test]
async fn required_tool_refuses_a_client_without_the_extension() {
    let (server_transport, client_transport) = tokio::io::duplex(8192);
    let handle = tokio::spawn(async move {
        let service = server(TaskSpec::required())
            .serve(server_transport)
            .await
            .unwrap();
        let _ = service.waiting().await;
    });
    let client = client(ClientCapabilities::default(), client_transport).await;

    let error = client
        .call_tool_once(CallToolRequestParams::new("echo"))
        .await
        .unwrap_err();
    let rmcp::service::ServiceError::McpError(error) = error else {
        panic!("expected an MCP error, got {error:?}");
    };
    assert_eq!(error.code, ErrorCode::MISSING_REQUIRED_CLIENT_CAPABILITY);
    client.cancel().await.unwrap();
    let _ = handle.await;
}

#[tokio::test]
async fn cancel_settles_the_task_as_cancelled() {
    let spec = TaskSpec {
        mode: TaskMode::Required,
        options: TaskOptions::new().with_poll_interval_ms(10),
    };
    let (client, _server) = serve(server(spec)).await;

    let response = client
        .call_tool_once(CallToolRequestParams::new("sleeper"))
        .await
        .unwrap();
    let create = match response {
        CallToolResponse::Task(create) => create,
        other => panic!("expected a task handle, got {other:?}"),
    };
    let task_id = create.task.task_id.clone();

    client
        .peer()
        .cancel_task(CancelTaskParams::new(task_id.clone()))
        .await
        .unwrap();
    assert_eq!(
        wait_terminal(&client, &task_id).await,
        TaskStatus::Cancelled
    );
    client.cancel().await.unwrap();
}

// ---- validation and ownership over real transports ----

#[tokio::test]
async fn generated_task_validates_aliases_before_admission_and_executes_once() {
    use mcp_factory_core::{ExecutionKind, OperationDescriptor, ParamLocation};
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn build() -> mcp_factory_core::ToolSpec {
        let mut tool = common::rest_get_pet_tool();
        let ExecutionKind::Rest(operation) = &mut tool.execution else {
            unreachable!()
        };
        operation.path_template = "/pets".into();
        operation.params[0].location = ParamLocation::QueryAlias("pet.id".into());
        tool
    }

    let upstream = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/pets"))
        .and(query_param("pet.id", "7"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 7})))
        .expect(1)
        .mount(&upstream)
        .await;
    let server = McpProxyServer::builder(common::proxy_config(&upstream.uri()))
        .operation_catalog(&[OperationDescriptor {
            name: "get_pet",
            build,
        }])
        .unwrap()
        .task_tool("get_pet", TaskSpec::optional())
        .build()
        .unwrap();
    let (client, _server) = serve(server).await;
    for (value, valid) in [(json!("bad"), false), (json!(7), true)] {
        let request = CallToolRequestParams::new("get_pet")
            .with_arguments(serde_json::from_value(json!({"pet.id": value})).unwrap());
        match client.call_tool_once(request).await.unwrap() {
            CallToolResponse::Complete(result) if !valid => assert_eq!(result.is_error, Some(true)),
            CallToolResponse::Task(created) if valid => {
                assert_eq!(
                    wait_terminal(&client, &created.task.task_id).await,
                    TaskStatus::Completed
                );
            }
            other => panic!("unexpected task admission result: {other:?}"),
        }
    }
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn invalid_arguments_fail_before_a_task_is_created() {
    let (client, _server) = serve(server(TaskSpec::optional())).await;

    let response = client
        .call_tool_once(
            CallToolRequestParams::new("echo")
                .with_arguments(serde_json::from_value(json!({"unexpected": true})).unwrap()),
        )
        .await
        .unwrap();
    match response {
        CallToolResponse::Complete(result) => assert_eq!(result.is_error, Some(true)),
        other => panic!("invalid arguments must not start a task: {other:?}"),
    }
    client.cancel().await.unwrap();
}

#[tokio::test]
async fn a_zero_ttl_is_rejected_at_build() {
    let Err(error) = McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .custom_tools(&[echo_spec()])
        .unwrap()
        .task_tool("echo", TaskSpec::optional().with_ttl_ms(0))
        .build()
    else {
        panic!("a zero TTL must fail the build");
    };
    assert!(error.to_string().contains("zero TTL"), "got {error}");
}

async fn http_server(
    legacy_sessions: bool,
) -> (std::net::SocketAddr, tokio_util::sync::CancellationToken) {
    http_server_with(legacy_sessions, false).await
}

async fn http_server_with(
    legacy_sessions: bool,
    stateless_config: bool,
) -> (std::net::SocketAddr, tokio_util::sync::CancellationToken) {
    use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
    use rmcp::transport::streamable_http_server::tower::{
        StreamableHttpServerConfig, StreamableHttpService,
    };

    let mut config = common::proxy_config("http://127.0.0.1:9");
    if stateless_config {
        config.transport = mcp_factory_core::TransportMode::Http;
        config.http_stateless = true;
    }
    let server = McpProxyServer::builder(config)
        .custom_tools(&[echo_spec()])
        .unwrap()
        .contextual_tools(&[sleeper_spec()])
        .unwrap()
        .task_tool("echo", TaskSpec::optional())
        .task_tool("sleeper", TaskSpec::optional().with_poll_interval_ms(10))
        .build()
        .unwrap();
    let cancellation = tokio_util::sync::CancellationToken::new();
    let http_config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(legacy_sessions)
        .with_cancellation_token(cancellation.clone());
    let service = StreamableHttpService::new(
        move || Ok(server.clone()),
        Arc::new(LocalSessionManager::default()),
        http_config,
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let ct = cancellation.clone();
    tokio::spawn(async move {
        let app = axum::Router::new().nest_service("/mcp", service);
        let _ = axum::serve(listener, app)
            .with_graceful_shutdown(async move { ct.cancelled_owned().await })
            .await;
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    (addr, cancellation)
}

fn rpc_body(id: u32, method: &str, params: serde_json::Value) -> String {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

async fn post(
    addr: std::net::SocketAddr,
    session: Option<&str>,
    body: String,
) -> (serde_json::Value, Option<String>) {
    let mut request = reqwest::Client::new()
        .post(format!("http://{addr}/mcp"))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream");
    if let Some(session) = session {
        request = request.header("mcp-session-id", session);
    }
    let response = request.body(body).send().await.unwrap();
    let session = response
        .headers()
        .get("mcp-session-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = response.text().await.unwrap();
    let json = body
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix("data: "))
        .unwrap_or(&body);
    (
        serde_json::from_str(json).unwrap_or(serde_json::Value::Null),
        session,
    )
}

async fn http_session(addr: std::net::SocketAddr) -> String {
    let (_, session) = post(
        addr,
        None,
        json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2026-07-28",
                "capabilities": {"extensions": {"io.modelcontextprotocol/tasks": {}}},
                "clientInfo": {"name": "task-test", "version": "1"}
            }
        })
        .to_string(),
    )
    .await;
    let session = session.expect("initialize must return an Mcp-Session-Id");
    post(
        addr,
        Some(&session),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
    )
    .await;
    session
}

#[tokio::test]
async fn another_session_cannot_read_or_cancel_a_task() {
    let (addr, cancellation) = http_server(true).await;
    let owner = http_session(addr).await;
    let other = http_session(addr).await;
    assert_ne!(owner, other);

    let (created, _) = post(
        addr,
        Some(&owner),
        rpc_body(2, "tools/call", json!({"name": "echo", "arguments": {}})),
    )
    .await;
    let task_id = created["result"]["taskId"]
        .as_str()
        .expect("task handle")
        .to_string();

    let (foreign_get, _) = post(
        addr,
        Some(&other),
        rpc_body(3, "tasks/get", json!({"taskId": task_id})),
    )
    .await;
    assert_eq!(
        foreign_get["error"]["code"].as_i64(),
        Some(-32602),
        "a foreign task get must look like an unknown task: {foreign_get}"
    );

    let (foreign_cancel, _) = post(
        addr,
        Some(&other),
        rpc_body(4, "tasks/cancel", json!({"taskId": task_id})),
    )
    .await;
    assert_eq!(
        foreign_cancel["error"]["code"].as_i64(),
        Some(-32602),
        "a foreign cancel must not reach the task: {foreign_cancel}"
    );

    let (foreign_update, _) = post(
        addr,
        Some(&other),
        rpc_body(
            5,
            "tasks/update",
            json!({"taskId": task_id, "inputResponses": {}}),
        ),
    )
    .await;
    assert_eq!(
        foreign_update["error"]["code"].as_i64(),
        Some(-32602),
        "a foreign update must not reach the task: {foreign_update}"
    );

    let (own_update, _) = post(
        addr,
        Some(&owner),
        rpc_body(
            6,
            "tasks/update",
            json!({"taskId": task_id, "inputResponses": {}}),
        ),
    )
    .await;
    assert!(
        own_update.get("error").is_none(),
        "the owner may update its task: {own_update}"
    );

    let (own_get, _) = post(
        addr,
        Some(&owner),
        rpc_body(7, "tasks/get", json!({"taskId": task_id})),
    )
    .await;
    assert!(
        own_get["result"]["status"].as_str().is_some(),
        "the owner still resolves its task: {own_get}"
    );

    cancellation.cancel();
}

#[tokio::test]
async fn stateless_http_keeps_optional_tools_inline() {
    let (addr, cancellation) = http_server(false).await;

    // Stateless HTTP has no session: the capability can only arrive in the
    // request metadata, which is exactly the case the scope check must refuse.
    let (response, _) = post(
        addr,
        None,
        rpc_body(
            2,
            "tools/call",
            json!({
                "name": "echo",
                "arguments": {},
                "_meta": {
                    "io.modelcontextprotocol/clientCapabilities": {
                        "extensions": {"io.modelcontextprotocol/tasks": {}}
                    }
                }
            }),
        ),
    )
    .await;
    assert!(
        response.get("error").is_none(),
        "Optional must fall back to inline without a session: {response}"
    );
    assert_eq!(
        response["result"]["isError"].as_bool(),
        Some(false),
        "the inline call still runs: {response}"
    );

    cancellation.cancel();
}

#[tokio::test]
async fn stateless_http_ignores_a_client_supplied_session() {
    let (addr, cancellation) = http_server_with(false, true).await;

    // A stateless server never issued this id; accepting it would let the
    // caller pick the stdio owner.
    let (response, _) = post(
        addr,
        Some("stdio"),
        rpc_body(
            2,
            "tools/call",
            json!({
                "name": "echo",
                "arguments": {},
                "_meta": {
                    "io.modelcontextprotocol/clientCapabilities": {
                        "extensions": {"io.modelcontextprotocol/tasks": {}}
                    }
                }
            }),
        ),
    )
    .await;
    assert!(
        response["result"]["resultType"].is_null(),
        "no task handle on stateless HTTP: {response}"
    );
    assert_eq!(response["result"]["isError"].as_bool(), Some(false));

    cancellation.cancel();
}

#[tokio::test]
async fn stateless_http_does_not_advertise_tasks() {
    let mut config = common::proxy_config("http://127.0.0.1:9");
    config.transport = mcp_factory_core::TransportMode::Http;
    config.http_stateless = true;
    let server = McpProxyServer::builder(config)
        .custom_tools(&[echo_spec()])
        .unwrap()
        .task_tool("echo", TaskSpec::optional())
        .build()
        .unwrap();
    assert!(!server.capabilities().supports_tasks());
}

#[tokio::test]
async fn a_forbidden_task_spec_is_rejected() {
    let Err(error) = McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .custom_tools(&[echo_spec()])
        .unwrap()
        .task_tool("echo", TaskSpec::default())
        .build()
    else {
        panic!("a Forbidden spec must not be accepted silently");
    };
    assert!(error.to_string().contains("Forbidden"), "got {error}");
}

#[tokio::test]
async fn in_flight_tasks_are_capped_per_session() {
    let server = McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .contextual_tools(&[sleeper_spec()])
        .unwrap()
        .task_tool("sleeper", TaskSpec::optional().with_poll_interval_ms(10))
        .task_concurrency_limit(1)
        .build()
        .unwrap();
    let (client, _server) = serve(server).await;

    let first = client
        .call_tool_once(CallToolRequestParams::new("sleeper"))
        .await
        .unwrap();
    let CallToolResponse::Task(create) = first else {
        panic!("expected a task handle");
    };

    let second = client
        .call_tool_once(CallToolRequestParams::new("sleeper"))
        .await;
    let rmcp::service::ServiceError::McpError(error) = second.unwrap_err() else {
        panic!("the cap must reject the second call");
    };
    assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
    assert!(
        error.message.contains("too many in-flight tasks"),
        "{error:?}"
    );

    client
        .peer()
        .cancel_task(CancelTaskParams::new(create.task.task_id.clone()))
        .await
        .unwrap();
    assert_eq!(
        wait_terminal(&client, &create.task.task_id).await,
        TaskStatus::Cancelled
    );
    client.cancel().await.unwrap();
}
