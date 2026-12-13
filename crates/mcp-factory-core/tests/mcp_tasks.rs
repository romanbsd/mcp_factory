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
