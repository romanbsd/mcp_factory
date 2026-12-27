use std::sync::Arc;
use std::time::Duration;

use mcp_factory_core::McpProxyServer;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::tower::{
    StreamableHttpServerConfig, StreamableHttpService,
};
use tokio_util::sync::CancellationToken;

mod common;

#[tokio::test]
async fn streamable_http_endpoint_accepts_initialize() {
    let config = common::proxy_config("http://127.0.0.1:9");
    let server = McpProxyServer::builder(config)
        .tools(&[common::rest_get_pet_tool()])
        .unwrap()
        .build()
        .unwrap();

    let cancellation = CancellationToken::new();
    let http_config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(true)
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

    let client = reqwest::Client::new();
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}"#;
    let response = client
        .post(format!("http://{addr}/mcp"))
        .header("Content-Type", "application/json")
        .header("Accept", "application/json, text/event-stream")
        .body(body)
        .send()
        .await
        .unwrap();

    assert!(response.status().is_success());
    cancellation.cancel();
}

#[derive(Default)]
struct RecordingProvider {
    subscribed: std::sync::Mutex<Vec<(String, String)>>,
    unsubscribed: std::sync::Mutex<Vec<(String, String)>>,
    initialized: std::sync::Mutex<Vec<String>>,
}

#[async_trait::async_trait]
impl mcp_factory_core::resources::ResourceProvider for RecordingProvider {
    async fn read(
        &self,
        _uri: &str,
    ) -> Result<Option<mcp_factory_core::resources::ResourcePayload>, mcp_factory_core::ProxyError>
    {
        Ok(None)
    }

    fn supports_subscriptions(&self) -> bool {
        true
    }

    async fn initialized(&self, notifier: mcp_factory_core::resources::ResourceNotifier) {
        self.initialized
            .lock()
            .unwrap()
            .push(notifier.session().as_str().to_owned());
    }

    async fn subscribe(
        &self,
        session: &mcp_factory_core::resources::SessionId,
        uri: &str,
        _notifier: mcp_factory_core::resources::ResourceNotifier,
    ) -> Result<(), mcp_factory_core::ProxyError> {
        self.subscribed
            .lock()
            .unwrap()
            .push((session.as_str().to_owned(), uri.to_owned()));
        Ok(())
    }

    async fn unsubscribe(
        &self,
        session: &mcp_factory_core::resources::SessionId,
        uri: &str,
    ) -> Result<(), mcp_factory_core::ProxyError> {
        self.unsubscribed
            .lock()
            .unwrap()
            .push((session.as_str().to_owned(), uri.to_owned()));
        Ok(())
    }
}

async fn start_http(
    legacy_sessions: bool,
    provider: Arc<RecordingProvider>,
) -> (std::net::SocketAddr, CancellationToken) {
    let server = McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .resource_provider(provider)
        .build()
        .unwrap();
    serve_http(server, legacy_sessions).await
}

async fn serve_http(
    server: McpProxyServer,
    legacy_sessions: bool,
) -> (std::net::SocketAddr, CancellationToken) {
    let cancellation = CancellationToken::new();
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

#[tokio::test]
async fn rmcp_checks_annotated_tool_headers_before_dispatch() {
    let mut tool = common::rest_get_pet_tool();
    tool.input_schema["properties"]["petId"]["x-mcp-header"] = serde_json::json!("Pet");
    let server = McpProxyServer::builder(common::proxy_config("http://127.0.0.1:9"))
        .tools(&[tool])
        .unwrap()
        .build()
        .unwrap();
    let (addr, cancellation) = serve_http(server, false).await;
    let response = reqwest::Client::new()
        .post(format!("http://{addr}/mcp"))
        .header("Accept", "application/json, text/event-stream")
        .header(
            "MCP-Protocol-Version",
            rmcp::model::ProtocolVersion::STANDARD_HEADERS.as_str(),
        )
        .header("Mcp-Method", "tools/call")
        .header("Mcp-Name", "get_pet")
        .header("Mcp-Param-Pet", "42")
        .json(&serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": {"name": "get_pet", "arguments": {"petId": 7}}
        }))
        .send()
        .await
        .unwrap();
    cancellation.cancel();
    assert_eq!(response.status(), reqwest::StatusCode::BAD_REQUEST);
    let error = response.text().await.unwrap();
    assert!(error.to_lowercase().contains("mcp-param-pet"), "{error}");
}

/// JSON-RPC over the streamable HTTP endpoint; returns (body, session id).
async fn rpc(
    addr: std::net::SocketAddr,
    session: Option<&str>,
    body: String,
) -> (String, Option<String>) {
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
    (response.text().await.unwrap(), session)
}

fn initialize() -> String {
    r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"test","version":"1.0"}}}"#.to_owned()
}

fn initialized_notification() -> String {
    r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_owned()
}

fn subscribe(id: u32, uri: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"resources/subscribe","params":{{"uri":"{uri}"}}}}"#
    )
}

fn unsubscribe(id: u32, uri: &str) -> String {
    format!(
        r#"{{"jsonrpc":"2.0","id":{id},"method":"resources/unsubscribe","params":{{"uri":"{uri}"}}}}"#
    )
}

#[tokio::test]
async fn stateless_http_rejects_subscriptions_without_a_session() {
    let provider = Arc::new(RecordingProvider::default());
    let (addr, cancellation) = start_http(false, provider.clone()).await;

    let (body, _) = rpc(addr, None, subscribe(2, "upnote://status")).await;
    assert!(
        body.contains("Mcp-Session-Id"),
        "expected a session error, got {body}"
    );
    assert!(
        provider.subscribed.lock().unwrap().is_empty(),
        "a sessionless subscription must not reach the provider"
    );

    cancellation.cancel();
}

#[tokio::test]
async fn sessions_are_scoped_for_subscribe_and_unsubscribe() {
    let provider = Arc::new(RecordingProvider::default());
    let (addr, cancellation) = start_http(true, provider.clone()).await;

    let (_, first) = rpc(addr, None, initialize()).await;
    let first = first.expect("initialize must return an Mcp-Session-Id");
    let (_, second) = rpc(addr, None, initialize()).await;
    let second = second.expect("second initialize must return an Mcp-Session-Id");
    assert_ne!(first, second, "each initialize opens a new session");

    rpc(addr, Some(&first), initialized_notification()).await;
    rpc(addr, Some(&second), initialized_notification()).await;

    let (body, _) = rpc(addr, Some(&first), subscribe(2, "upnote://status")).await;
    assert!(
        !body.contains("\"error\""),
        "first subscription failed: {body}"
    );
    let (body, _) = rpc(addr, Some(&second), subscribe(3, "upnote://status")).await;
    assert!(
        !body.contains("\"error\""),
        "second subscription failed: {body}"
    );

    assert_eq!(
        provider.initialized.lock().unwrap().clone(),
        vec![first.clone(), second.clone()],
        "initialized notifications carry the same session id"
    );
    assert_eq!(
        provider.subscribed.lock().unwrap().clone(),
        vec![
            (first.clone(), "upnote://status".to_owned()),
            (second.clone(), "upnote://status".to_owned()),
        ]
    );

    let (body, _) = rpc(addr, Some(&first), unsubscribe(4, "upnote://status")).await;
    assert!(!body.contains("\"error\""), "unsubscribe failed: {body}");
    assert_eq!(
        provider.unsubscribed.lock().unwrap().clone(),
        vec![(first.clone(), "upnote://status".to_owned())],
        "only the unsubscribing session is passed to the provider"
    );

    cancellation.cancel();
}
