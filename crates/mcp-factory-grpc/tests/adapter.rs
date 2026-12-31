//! End-to-end tests: MCP core -> `GrpcAdapter` -> in-process HTTP/2 server.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use bytes::Bytes;
use mcp_factory_core::auth::AuthProvider;
use mcp_factory_core::{
    GrpcExecutor, GrpcOperation, McpProxyServer, ProxyConfig, ProxyError, ToolHints,
};
use mcp_factory_grpc::{GrpcAdapter, GrpcAdapterConfig};
use prost::Message;
use prost_reflect::DescriptorPool;
use prost_types::field_descriptor_proto::{Label, Type};
use prost_types::{
    DescriptorProto, FieldDescriptorProto, FileDescriptorProto, MethodDescriptorProto,
    ServiceDescriptorProto,
};
use serde_json::{json, Value};
use tonic::codegen::http::{HeaderMap, HeaderValue, Response};

const SERVICE: &str = "test.TestService";

struct TestAuth;

#[async_trait]
impl AuthProvider for TestAuth {
    async fn apply_request_auth(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::RequestBuilder, ProxyError> {
        Ok(request.bearer_auth("test-token"))
    }
}

struct NoAuth;

#[async_trait]
impl AuthProvider for NoAuth {
    async fn apply_request_auth(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::RequestBuilder, ProxyError> {
        Ok(request)
    }
}

fn field(name: &str, number: i32, message: Option<&str>) -> FieldDescriptorProto {
    FieldDescriptorProto {
        name: Some(name.into()),
        number: Some(number),
        label: Some(Label::Optional as i32),
        r#type: Some(message.map_or(Type::String, |_| Type::Message) as i32),
        type_name: message.map(|name| format!(".google.protobuf.{name}")),
        ..Default::default()
    }
}

fn message(name: &str, field: Vec<FieldDescriptorProto>) -> DescriptorProto {
    DescriptorProto {
        name: Some(name.into()),
        field,
        ..Default::default()
    }
}

fn method(name: &str, input: &str, output: &str, streaming: bool) -> MethodDescriptorProto {
    MethodDescriptorProto {
        name: Some(name.into()),
        input_type: Some(input.into()),
        output_type: Some(output.into()),
        server_streaming: Some(streaming),
        ..Default::default()
    }
}

fn descriptor_set() -> Vec<u8> {
    // The global pool already contains the well-known types.
    let mut pool = DescriptorPool::global();
    let imports = [
        "any",
        "duration",
        "field_mask",
        "struct",
        "timestamp",
        "wrappers",
    ];
    pool.add_file_descriptor_proto(FileDescriptorProto {
        name: Some("test.proto".into()),
        package: Some("test".into()),
        syntax: Some("proto3".into()),
        dependency: imports
            .map(|name| format!("google/protobuf/{name}.proto"))
            .to_vec(),
        message_type: vec![
            message(
                "Event",
                vec![
                    field("start_time", 1, Some("Timestamp")),
                    field("length", 2, Some("Duration")),
                    field("mask", 3, Some("FieldMask")),
                    field("attributes", 4, Some("Struct")),
                    field("label", 5, Some("StringValue")),
                    field("extra", 6, Some("Value")),
                    field("items", 7, Some("ListValue")),
                    field("total", 8, Some("Int64Value")),
                    FieldDescriptorProto {
                        r#type: Some(Type::Int32 as i32),
                        ..field("count", 9, None)
                    },
                ],
            ),
            message(
                "Operation",
                vec![field("name", 1, None), field("metadata", 2, Some("Any"))],
            ),
        ],
        service: vec![ServiceDescriptorProto {
            name: Some("TestService".into()),
            method: vec![
                method("Echo", ".test.Event", ".test.Event", false),
                method("Mutate", ".test.Event", ".test.Operation", false),
                method("Stall", ".test.Event", ".test.Event", false),
                method("Stream", ".test.Event", ".test.Event", true),
                method(
                    "BareString",
                    ".google.protobuf.StringValue",
                    ".test.Event",
                    false,
                ),
            ],
            ..Default::default()
        }],
        ..Default::default()
    })
    .unwrap();
    pool.encode_to_vec()
}

/// `Operation { name: "operations/1", metadata: Any { unknown type } }`.
fn operation_bytes() -> Vec<u8> {
    let any = prost_types::Any {
        type_url: "type.googleapis.com/test.Missing".into(),
        value: vec![],
    }
    .encode_to_vec();
    let mut bytes = vec![0x0a, 12];
    bytes.extend(b"operations/1");
    bytes.extend([0x12, any.len() as u8]);
    bytes.extend(any);
    bytes
}

fn frame(message: &[u8]) -> Bytes {
    let mut frame = vec![0];
    frame.extend((message.len() as u32).to_be_bytes());
    frame.extend(message);
    frame.into()
}

type SeenHeaders = Arc<Mutex<Vec<HeaderMap>>>;

/// Serve one connection, choosing the reply by RPC method name.
async fn serve() -> (String, SeenHeaders) {
    serve_on("127.0.0.1:0").await
}

async fn serve_on(address: &str) -> (String, SeenHeaders) {
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = SeenHeaders::default();
    let recorded = seen.clone();
    tokio::spawn(async move {
        let (socket, _) = listener.accept().await.unwrap();
        let mut connection = h2::server::handshake(socket).await.unwrap();
        while let Some(Ok((request, mut respond))) = connection.accept().await {
            let mut headers = request.headers().clone();
            headers.insert("test-path", request.uri().path().parse().unwrap());
            recorded.lock().unwrap().push(headers);
            tokio::spawn(async move {
                let method = request.uri().path().rsplit('/').next().unwrap().to_owned();
                let mut body = request.into_body();
                let mut received = Vec::new();
                while let Some(chunk) = body.data().await {
                    received.extend(chunk.unwrap());
                }
                let response = Response::builder()
                    .header("content-type", "application/grpc")
                    .body(())
                    .unwrap();
                let mut send = respond.send_response(response, false).unwrap();
                let frames = match method.as_str() {
                    "Echo" => vec![received.into()],
                    "Mutate" => vec![frame(&operation_bytes())],
                    // Above tonic's default 4 MiB limit.
                    "Large" => vec![frame(&vec![0; 5 << 20])],
                    "Stream" => vec![frame(b""), frame(b"")],
                    // Headers were sent; now never finish the body.
                    "Stall" => return std::future::pending().await,
                    other => panic!("unexpected method {other}"),
                };
                for data in frames {
                    send.send_data(data, false).unwrap();
                }
                let mut trailers = HeaderMap::new();
                trailers.insert("grpc-status", HeaderValue::from_static("0"));
                send.send_trailers(trailers).unwrap();
            });
        }
    });
    (url, seen)
}

/// An MCP server exposing every `method_tools` entry plus raw `raw_*` tools.
fn server(url: String, descriptors: bool) -> McpProxyServer {
    let mut config = GrpcAdapterConfig::new(url).with_timeout(Some(Duration::from_millis(500)));
    let mut tools = Vec::new();
    if descriptors {
        config = config.with_descriptor_set(descriptor_set());
    }
    let adapter = GrpcAdapter::connect(config).unwrap();
    if descriptors {
        tools = adapter.method_tools(SERVICE, true).unwrap();
    }
    for method in ["Echo", "Stream", "Stall"] {
        tools.push(GrpcAdapter::raw_tool_spec(
            format!("raw_{method}"),
            "raw",
            GrpcOperation::raw(SERVICE, method),
            ToolHints::default(),
        ));
    }
    McpProxyServer::builder(ProxyConfig::default())
        .auth_provider(Some(Arc::new(TestAuth)))
        .grpc_executor(Arc::new(adapter))
        .tools_owned(tools)
        .unwrap()
        .build()
        .unwrap()
}

async fn call(server: &McpProxyServer, tool: &str, arguments: Value) -> Result<Value, String> {
    // Guards the suite itself: no call may outlive the adapter's own deadline.
    tokio::time::timeout(Duration::from_secs(10), server.invoke_tool(tool, arguments))
        .await
        .expect("tool call hung")
        .map(|text| serde_json::from_str(&text).unwrap())
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn method_tools_lists_only_callable_methods() {
    let (url, _) = serve().await;
    let config = GrpcAdapterConfig::new(url).with_descriptor_set(descriptor_set());
    let adapter = GrpcAdapter::connect(config).unwrap();
    let names: Vec<_> = adapter
        .method_tools(SERVICE, true)
        .unwrap()
        .into_iter()
        .map(|tool| tool.name)
        .collect();
    assert_eq!(names, ["Echo", "Mutate", "Stall"]);
}

#[tokio::test]
async fn well_known_types_round_trip_through_the_advertised_schema() {
    let (url, seen) = serve().await;
    let server = server(url, true);
    let event = json!({
        "startTime": "2026-01-01T00:00:00Z",
        "length": "3.500s",
        "mask": "displayName,owner.email",
        "attributes": { "nested": { "ok": true } },
        "label": "hello",
        "extra": ["any", null],
        "items": ["a", false],
        "total": "9007199254740993",
        "count": 2,
    });
    assert_eq!(call(&server, "Echo", event.clone()).await.unwrap(), event);
    assert_eq!(
        seen.lock().unwrap()[0]["authorization"],
        "Bearer test-token"
    );
    let error = call(&server, "Echo", json!({ "count": "two" }))
        .await
        .unwrap_err();
    assert!(error.contains("is not of type"), "{error}");
}

#[tokio::test]
async fn upstream_may_start_after_the_adapter() {
    // Reserve a free port, then leave it closed for the first call.
    let address = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let server = server(format!("http://{address}"), true);
    let error = call(&server, "Echo", json!({})).await.unwrap_err();
    assert!(error.contains("transport error"), "{error}");

    let _upstream = serve_on(&address).await;
    let event = json!({ "count": 1 });
    assert_eq!(call(&server, "Echo", event.clone()).await.unwrap(), event);
}

#[tokio::test]
async fn unencodable_response_is_still_a_success() {
    let (url, _) = serve().await;
    let result = call(&server(url, true), "Mutate", json!({})).await.unwrap();
    assert_eq!(result["payload_base64"], STANDARD.encode(operation_bytes()));
    assert!(result["note"].as_str().unwrap().contains("test.Missing"));
}

#[tokio::test]
async fn raw_calls_return_one_message_and_reject_streams() {
    let (url, seen) = serve().await;
    let raw = server(url, false);
    let payload = json!({ "payload_base64": STANDARD.encode(b"abc") });
    let echoed = call(&raw, "raw_Echo", payload).await.unwrap();
    assert_eq!(echoed["payload_base64"], STANDARD.encode(b"abc"));

    let error = call(&raw, "raw_Stream", json!({})).await.unwrap_err();
    assert!(error.contains("more than one message"), "{error}");
    assert_eq!(seen.lock().unwrap().len(), 2);

    // With descriptors the stream is refused before anything is sent.
    let (url, seen) = serve().await;
    let described = server(url, true);
    let error = call(&described, "raw_Stream", json!({})).await.unwrap_err();
    assert!(error.contains("not supported yet"), "{error}");
    assert!(seen.lock().unwrap().is_empty());
}

#[tokio::test]
async fn stalled_response_body_hits_the_deadline() {
    let (url, _) = serve().await;
    let server = server(url, true);
    for tool in ["Stall", "raw_Stall"] {
        let error = call(&server, tool, json!({})).await.unwrap_err();
        assert!(error.contains("deadline"), "{tool}: {error}");
    }
}

#[tokio::test]
async fn credentials_are_not_sent_in_plaintext_to_remote_hosts() {
    let operation = GrpcOperation::raw(SERVICE, "Echo");
    let no_auth = NoAuth;
    // TEST-NET-1 is never routable, so calls that get past the check time out.
    let connect = |allow| {
        let config = GrpcAdapterConfig::new("http://192.0.2.1:50051")
            .with_timeout(Some(Duration::from_millis(100)))
            .with_allow_plaintext_credentials(allow);
        GrpcAdapter::connect(config).unwrap()
    };
    let cases: [(bool, &dyn AuthProvider, bool); 3] = [
        (false, &TestAuth, true),
        (false, &no_auth, false),
        (true, &TestAuth, false),
    ];
    for (allow, auth, refused) in cases {
        let error = connect(allow)
            .execute_grpc(&operation, &json!({}), auth)
            .await
            .unwrap_err()
            .to_string();
        assert_eq!(error.contains("refusing to send"), refused, "{error}");
    }
}

async fn call_raw(config: GrpcAdapterConfig, method: &str) -> Result<Value, String> {
    let config = config.with_timeout(Some(Duration::from_secs(10)));
    GrpcAdapter::connect(config)
        .unwrap()
        .execute_grpc(&GrpcOperation::raw(SERVICE, method), &json!({}), &TestAuth)
        .await
        .map(|result| result.structured.unwrap())
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn response_limit_is_configurable_and_above_tonic_default() {
    let (url, _) = serve().await;
    let result = call_raw(GrpcAdapterConfig::new(url), "Large")
        .await
        .unwrap();
    assert_eq!(result["payload_size"], 5 << 20);

    let (url, _) = serve().await;
    let config = GrpcAdapterConfig::new(url).with_max_response_bytes(1024);
    let error = call_raw(config, "Large").await.unwrap_err();
    assert!(error.contains("too large"), "{error}");
}

#[tokio::test]
async fn endpoint_path_prefixes_every_method() {
    for (suffix, expected) in [
        ("", "/test.TestService/Echo"),
        ("/", "/test.TestService/Echo"),
        ("/api/grpc/", "/api/grpc/test.TestService/Echo"),
    ] {
        let (url, seen) = serve().await;
        let config = GrpcAdapterConfig::new(format!("{url}{suffix}"));
        call_raw(config, "Echo").await.unwrap();
        assert_eq!(seen.lock().unwrap()[0]["test-path"], expected);
    }
    assert!(GrpcAdapter::connect(GrpcAdapterConfig::new("http://localhost?a=b")).is_err());
}
