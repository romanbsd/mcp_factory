//! Provider-agnostic gRPC execution adapter for MCP Factory.
//!
//! `mcp-factory-core` stores generic [`GrpcOperation`] descriptors and
//! dispatches them to a [`GrpcExecutor`]. This crate implements that executor
//! with tonic and supports:
//!
//! - descriptor-backed (typed) calls: JSON arguments are encoded with
//!   protobuf JSON mapping and responses are decoded back to JSON;
//! - raw calls (`GrpcOperation::raw`): opaque base64 protobuf payloads for
//!   endpoints whose descriptors are not available yet.
//!
//! Authentication is transport-neutral: the executor asks the configured
//! `AuthProvider` for outbound metadata via `apply_outbound_metadata`.
//! Vendor-specific token acquisition stays in the server's auth adapter.

use std::collections::{BTreeMap, HashSet};
use std::future::Future;
use std::path::Path;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use bytes::{Buf, BufMut};
use mcp_factory_core::auth::AuthProvider;
use mcp_factory_core::{
    ExecutionKind, GrpcExecutor, GrpcOperation, ProxyError, ToolHints, ToolResult, ToolSpec,
};
use prost::Message;
pub use prost_reflect::DescriptorPool;
use prost_reflect::ReflectMessage as _;
use prost_reflect::{
    DynamicMessage, EnumDescriptor, FieldDescriptor, Kind, MessageDescriptor, MethodDescriptor,
    ServiceDescriptor,
};
use serde_json::{json, Map, Value};
use tonic::client::Grpc;
use tonic::codec::{Codec, DecodeBuf, Decoder, EncodeBuf, Encoder};
use tonic::metadata::{MetadataKey, MetadataValue};
use tonic::transport::{Channel, ClientTlsConfig, Endpoint};
use tonic::Request;

/// Bounds dialing even when the per-call deadline is disabled.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Connection settings for [`GrpcAdapter`].
#[derive(Debug, Clone)]
pub struct GrpcAdapterConfig {
    /// gRPC endpoint URI, e.g. `https://kidsmanagement-pa.googleapis.com:443`
    /// or `http://127.0.0.1:50051` for a local plaintext test server.
    pub endpoint: String,
    /// Optional encoded `google.protobuf.FileDescriptorSet` for typed calls.
    pub descriptor_set: Option<Vec<u8>>,
    /// Per-call deadline.
    pub timeout: Option<Duration>,
    /// Override the TLS server name when it differs from the URI host.
    pub tls_domain: Option<String>,
}

impl GrpcAdapterConfig {
    pub fn new(endpoint: impl Into<String>) -> Self {
        Self {
            endpoint: endpoint.into(),
            descriptor_set: None,
            timeout: Some(Duration::from_secs(30)),
            tls_domain: None,
        }
    }

    pub fn with_descriptor_set(mut self, descriptor_set: impl Into<Vec<u8>>) -> Self {
        self.descriptor_set = Some(descriptor_set.into());
        self
    }

    pub fn with_descriptor_set_file(mut self, path: impl AsRef<Path>) -> Result<Self, ProxyError> {
        let bytes = std::fs::read(path.as_ref()).map_err(|error| {
            ProxyError::Config(format!(
                "failed to read gRPC descriptor set {}: {error}",
                path.as_ref().display()
            ))
        })?;
        self.descriptor_set = Some(bytes);
        Ok(self)
    }

    pub fn with_timeout(mut self, timeout: Option<Duration>) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn with_tls_domain(mut self, domain: impl Into<String>) -> Self {
        self.tls_domain = Some(domain.into());
        self
    }
}

/// Generic tonic-backed gRPC executor.
#[derive(Clone)]
pub struct GrpcAdapter {
    channel: Channel,
    pool: Option<DescriptorPool>,
    timeout: Option<Duration>,
}

impl GrpcAdapter {
    /// Set up a channel to the configured endpoint. The connection is opened by
    /// the first call and reopened as needed, so a server can start while its
    /// upstream is down. Must be called from within a Tokio runtime.
    ///
    /// `https://` endpoints use rustls with webpki roots; `http://` is intended
    /// for local/plaintext tests only.
    pub fn connect(config: GrpcAdapterConfig) -> Result<Self, ProxyError> {
        let pool = decode_pool(config.descriptor_set.as_deref())?;
        let mut endpoint = Endpoint::from_shared(config.endpoint.clone())
            .map_err(|error| ProxyError::Config(format!("invalid gRPC endpoint: {error}")))?
            .connect_timeout(CONNECT_TIMEOUT);
        if config.endpoint.starts_with("https://") {
            let mut tls = ClientTlsConfig::new().with_webpki_roots();
            if let Some(domain) = config.tls_domain {
                tls = tls.domain_name(domain);
            }
            endpoint = endpoint
                .tls_config(tls)
                .map_err(|error| ProxyError::Config(format!("invalid gRPC TLS config: {error}")))?;
        }
        Ok(Self {
            channel: endpoint.connect_lazy(),
            pool,
            timeout: config.timeout,
        })
    }

    /// Build one tool per callable method of a service, named after the RPC.
    /// Callers may adjust the returned names, descriptions and hints.
    ///
    /// Methods that could never be called are left out: streaming RPCs, and
    /// RPCs whose request is a bare well-known type with a non-object JSON form
    /// (such as `StringValue`), because MCP arguments are always an object.
    pub fn method_tools(
        &self,
        service_name: &str,
        include_output_schema: bool,
    ) -> Result<Vec<ToolSpec>, ProxyError> {
        let mut tools = Vec::new();
        for method in find_service(self.pool()?, service_name)?.methods() {
            if is_streaming(&method) {
                continue;
            }
            let tool = build_tool(&method, include_output_schema);
            if tool.input_schema["type"] == "object" {
                tools.push(tool);
            }
        }
        Ok(tools)
    }

    fn pool(&self) -> Result<&DescriptorPool, ProxyError> {
        self.pool
            .as_ref()
            .ok_or_else(|| ProxyError::Config("typed gRPC calls require a descriptor set".into()))
    }

    fn find_method(&self, operation: &GrpcOperation) -> Result<MethodDescriptor, ProxyError> {
        find_method(self.pool()?, &operation.service, &operation.method)
    }

    /// Build a raw (descriptor-free) `ToolSpec` for one RPC. Arguments accept
    /// `payload_base64`; an omitted/empty payload sends an empty message.
    pub fn raw_tool_spec(
        exposed_name: impl Into<String>,
        description: impl Into<String>,
        operation: GrpcOperation,
        hints: ToolHints,
    ) -> ToolSpec {
        ToolSpec {
            name: exposed_name.into(),
            description: description.into(),
            input_schema: raw_input_schema(),
            execution: ExecutionKind::Grpc(operation),
            hints,
        }
    }

    async fn execute_typed(
        &self,
        operation: &GrpcOperation,
        arguments: &Value,
        auth: &dyn AuthProvider,
    ) -> Result<ToolResult, ProxyError> {
        let method = self.find_method(operation)?;
        if is_streaming(&method) {
            return Err(streaming_unsupported(operation));
        }
        let request_message = json_to_message(method.input(), arguments)?;
        let path = parse_path(&operation.path())?;
        let request = self.build_request(request_message, auth).await?;
        let codec = DynamicCodec {
            response: method.output(),
        };
        let message = self
            .with_deadline(async {
                let mut grpc = self.ready_client().await?;
                Ok(grpc.unary(request, path, codec).await?.into_inner())
            })
            .await?;
        // The RPC already succeeded, so a response that has no JSON form (for
        // example an `Any` whose type is not in the descriptor set) must not
        // look like a failure: a client could retry and repeat a mutation.
        let value = serde_json::to_value(&message).unwrap_or_else(|error| {
            let mut value = raw_payload(&message.encode_to_vec());
            value["note"] = json!(format!(
                "The RPC succeeded, but its response could not be converted to JSON ({error}); payload_base64 holds the encoded {} message.",
                message.descriptor().full_name()
            ));
            value
        });
        let text = value.to_string();
        Ok(ToolResult::text(text).with_structured(value.is_object().then_some(value)))
    }

    async fn execute_raw(
        &self,
        operation: &GrpcOperation,
        arguments: &Value,
        auth: &dyn AuthProvider,
    ) -> Result<ToolResult, ProxyError> {
        if self
            .find_method(operation)
            .is_ok_and(|method| is_streaming(&method))
        {
            return Err(streaming_unsupported(operation));
        }
        let payload = arguments
            .get("payload_base64")
            .and_then(Value::as_str)
            .map(|value| {
                base64::engine::general_purpose::STANDARD
                    .decode(value.trim())
                    .map_err(|error| {
                        ProxyError::Validation(format!(
                            "payload_base64 is not valid base64: {error}"
                        ))
                    })
            })
            .transpose()?
            .unwrap_or_default();
        let path = parse_path(&operation.path())?;
        let request = self.build_request(payload, auth).await?;
        // Without a descriptor the RPC may turn out to be server-streaming, and
        // tonic's `unary` would silently drop everything after one message.
        let payload = self
            .with_deadline(async {
                let mut grpc = self.ready_client().await?;
                let mut stream = grpc
                    .server_streaming(request, path, RawCodec)
                    .await?
                    .into_inner();
                let first = stream
                    .message()
                    .await?
                    .ok_or_else(|| tonic::Status::internal("missing response message"))?;
                if stream.message().await?.is_some() {
                    return Err(tonic::Status::unimplemented(format!(
                        "{} returned more than one message; streaming gRPC methods are not supported yet",
                        operation.path()
                    )));
                }
                Ok(first)
            })
            .await?;
        let value = raw_payload(&payload);
        Ok(ToolResult::text(value.to_string()).with_structured(Some(value)))
    }

    async fn ready_client(&self) -> Result<Grpc<Channel>, tonic::Status> {
        let mut grpc = Grpc::new(self.channel.clone());
        grpc.ready().await.map_err(|error| {
            tonic::Status::unavailable(format!("gRPC channel not ready: {error}"))
        })?;
        Ok(grpc)
    }

    /// Bound a whole exchange. tonic's own timeout stops at the response
    /// headers, so a stalled body would otherwise hang the tool call. Auth runs
    /// outside this, since an interactive login may take longer.
    async fn with_deadline<T>(
        &self,
        call: impl Future<Output = Result<T, tonic::Status>>,
    ) -> Result<T, ProxyError> {
        let Some(limit) = self.timeout else {
            return call.await.map_err(map_status);
        };
        match tokio::time::timeout(limit, call).await {
            Ok(result) => result.map_err(map_status),
            Err(_) => Err(ProxyError::Transport(format!(
                "gRPC call exceeded its {limit:?} deadline; the upstream may still have processed it"
            ))),
        }
    }

    async fn build_request<T>(
        &self,
        message: T,
        auth: &dyn AuthProvider,
    ) -> Result<Request<T>, ProxyError> {
        let mut request = Request::new(message);
        if let Some(timeout) = self.timeout {
            request.set_timeout(timeout);
        }
        let mut metadata = BTreeMap::new();
        auth.apply_outbound_metadata(&mut metadata).await?;
        for (key, value) in metadata {
            let metadata_key = MetadataKey::from_bytes(key.as_bytes()).map_err(|error| {
                ProxyError::Config(format!("invalid gRPC metadata key {key:?}: {error}"))
            })?;
            let metadata_value = MetadataValue::try_from(value.as_str()).map_err(|error| {
                ProxyError::Config(format!("invalid gRPC metadata value for {key:?}: {error}"))
            })?;
            request.metadata_mut().insert(metadata_key, metadata_value);
        }
        Ok(request)
    }
}

#[async_trait]
impl GrpcExecutor for GrpcAdapter {
    async fn execute_grpc(
        &self,
        operation: &GrpcOperation,
        arguments: &Value,
        auth: &dyn AuthProvider,
    ) -> Result<ToolResult, ProxyError> {
        if operation.raw {
            self.execute_raw(operation, arguments, auth).await
        } else {
            self.execute_typed(operation, arguments, auth).await
        }
    }
}

/// Build the tool for one method, named after the RPC. Generated servers use
/// this to derive schemas from their embedded descriptors.
pub fn method_tool(
    pool: &DescriptorPool,
    service: &str,
    method: &str,
    include_output_schema: bool,
) -> Result<ToolSpec, ProxyError> {
    Ok(build_tool(
        &find_method(pool, service, method)?,
        include_output_schema,
    ))
}

fn build_tool(method: &MethodDescriptor, include_output_schema: bool) -> ToolSpec {
    let service = method.parent_service().full_name();
    // MCP output schemas must describe an object.
    let output_schema = include_output_schema
        .then(|| message_json_schema(&method.output()))
        .filter(|schema| schema["type"] == "object");
    ToolSpec {
        name: method.name().to_string(),
        description: format!(
            "gRPC {} ({} -> {})",
            method.full_name(),
            method.input().full_name(),
            method.output().full_name()
        ),
        input_schema: message_json_schema(&method.input()),
        execution: ExecutionKind::Grpc(GrpcOperation::new(service, method.name())),
        hints: ToolHints {
            output_schema,
            ..Default::default()
        },
    }
}

fn find_service(pool: &DescriptorPool, name: &str) -> Result<ServiceDescriptor, ProxyError> {
    pool.get_service_by_name(name).ok_or_else(|| {
        ProxyError::Config(format!("gRPC service {name:?} not found in descriptor set"))
    })
}

fn find_method(
    pool: &DescriptorPool,
    service: &str,
    method: &str,
) -> Result<MethodDescriptor, ProxyError> {
    find_service(pool, service)?
        .methods()
        .find(|candidate| candidate.name() == method)
        .ok_or_else(|| {
            ProxyError::Config(format!(
                "gRPC method {method:?} not found on service {service:?}"
            ))
        })
}

fn decode_pool(descriptor_set: Option<&[u8]>) -> Result<Option<DescriptorPool>, ProxyError> {
    descriptor_set
        .map(DescriptorPool::decode)
        .transpose()
        .map_err(|error| ProxyError::Config(format!("invalid gRPC descriptor set: {error}")))
}

fn is_streaming(method: &MethodDescriptor) -> bool {
    method.is_client_streaming() || method.is_server_streaming()
}

fn streaming_unsupported(operation: &GrpcOperation) -> ProxyError {
    ProxyError::Config(format!(
        "streaming gRPC method {}/{} is not supported yet",
        operation.service, operation.method
    ))
}

fn raw_payload(payload: &[u8]) -> Value {
    json!({
        "payload_base64": base64::engine::general_purpose::STANDARD.encode(payload),
        "payload_size": payload.len(),
    })
}

fn parse_path(path: &str) -> Result<tonic::codegen::http::uri::PathAndQuery, ProxyError> {
    let uri: tonic::codegen::http::Uri = path
        .parse()
        .map_err(|error| ProxyError::Config(format!("invalid gRPC path {path:?}: {error}")))?;
    uri.path_and_query()
        .cloned()
        .ok_or_else(|| ProxyError::Config(format!("invalid gRPC path {path:?}")))
}

fn map_status(status: tonic::Status) -> ProxyError {
    let message = format!("gRPC {:?}: {}", status.code(), status.message());
    match status.code() {
        tonic::Code::InvalidArgument
        | tonic::Code::NotFound
        | tonic::Code::AlreadyExists
        | tonic::Code::FailedPrecondition
        | tonic::Code::OutOfRange => ProxyError::Validation(message),
        tonic::Code::Unavailable => ProxyError::Transport(message),
        _ => ProxyError::Other(message),
    }
}

fn json_to_message(
    descriptor: MessageDescriptor,
    arguments: &Value,
) -> Result<DynamicMessage, ProxyError> {
    DynamicMessage::deserialize(descriptor, arguments)
        .map_err(|error| ProxyError::Validation(format!("invalid gRPC request: {error}")))
}

fn raw_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "payload_base64": {
                "type": "string",
                "description": "Base64-encoded protobuf request bytes; omit for an empty message."
            }
        },
        "additionalProperties": false
    })
}

/// Generate a JSON Schema for a protobuf message using canonical proto JSON
/// field names. A message is written inline where it first appears; `$defs`
/// holds only those that are referenced again (repeated or recursive).
pub fn message_json_schema(descriptor: &MessageDescriptor) -> Value {
    let mut defs = Map::new();
    let mut referenced = HashSet::new();
    let mut schema = schema_for_message(descriptor, &mut defs, &mut referenced);
    defs.retain(|name, _| referenced.contains(name));
    if !defs.is_empty() {
        schema["$defs"] = Value::Object(defs);
    }
    schema
}

fn schema_for_message(
    descriptor: &MessageDescriptor,
    defs: &mut Map<String, Value>,
    referenced: &mut HashSet<String>,
) -> Value {
    if let Some(schema) = well_known_schema(descriptor.full_name()) {
        return schema;
    }
    let key = descriptor.full_name().to_string();
    if defs.contains_key(&key) {
        let reference = json!({ "$ref": format!("#/$defs/{key}") });
        referenced.insert(key);
        return reference;
    }
    // Reserve the definition key first so recursive message references stop.
    defs.insert(key.clone(), Value::Null);
    let mut properties = Map::new();
    for field in descriptor.fields() {
        let field_schema = schema_for_field(&field, defs, referenced);
        properties.insert(field.json_name().to_string(), field_schema);
    }
    let schema = json!({
        "type": "object",
        "properties": properties,
    });
    defs.insert(key, schema.clone());
    schema
}

/// Well-known types whose proto JSON form differs from their raw fields.
/// `Empty` is absent because the generic path already yields an empty object.
fn well_known_schema(full_name: &str) -> Option<Value> {
    Some(match full_name.strip_prefix("google.protobuf.")? {
        "Timestamp" => json!({ "type": "string", "format": "date-time" }),
        "Duration" => json!({
            "type": "string",
            "description": "Duration in seconds with an `s` suffix, e.g. `3.5s`."
        }),
        "FieldMask" => json!({
            "type": "string",
            "description": "Comma-separated lowerCamelCase field paths, e.g. `displayName,owner.email`."
        }),
        "Struct" => json!({ "type": "object" }),
        "ListValue" => json!({ "type": "array" }),
        "Value" => json!({}),
        "Any" => json!({
            "type": "object",
            "properties": {
                "@type": { "type": "string", "description": "Type URL of the packed message." }
            }
        }),
        "DoubleValue" | "FloatValue" => json!({ "type": ["number", "null"] }),
        "Int32Value" | "UInt32Value" => json!({ "type": ["integer", "null"] }),
        "Int64Value" | "UInt64Value" => json!({ "type": ["integer", "string", "null"] }),
        "BoolValue" => json!({ "type": ["boolean", "null"] }),
        "StringValue" => json!({ "type": ["string", "null"] }),
        "BytesValue" => json!({ "type": ["string", "null"], "contentEncoding": "base64" }),
        _ => return None,
    })
}

fn schema_for_field(
    field: &FieldDescriptor,
    defs: &mut Map<String, Value>,
    referenced: &mut HashSet<String>,
) -> Value {
    if let (true, Kind::Message(entry)) = (field.is_map(), field.kind()) {
        let value = schema_for_kind(&entry.map_entry_value_field().kind(), defs, referenced);
        return json!({ "type": "object", "additionalProperties": value });
    }
    let base = schema_for_kind(&field.kind(), defs, referenced);
    if field.is_list() {
        json!({ "type": "array", "items": base })
    } else {
        base
    }
}

fn schema_for_kind(
    kind: &Kind,
    defs: &mut Map<String, Value>,
    referenced: &mut HashSet<String>,
) -> Value {
    match kind {
        Kind::Message(message) => schema_for_message(message, defs, referenced),
        Kind::Enum(enum_desc) => schema_for_enum(enum_desc),
        kind => schema_for_scalar(kind),
    }
}

fn schema_for_enum(descriptor: &EnumDescriptor) -> Value {
    let values: Vec<Value> = descriptor
        .values()
        .map(|value| Value::String(value.name().to_string()))
        .collect();
    json!({ "type": "string", "enum": values })
}

fn schema_for_scalar(kind: &Kind) -> Value {
    match kind {
        Kind::Double | Kind::Float => json!({ "type": "number" }),
        Kind::Int32 | Kind::Uint32 | Kind::Sint32 | Kind::Fixed32 | Kind::Sfixed32 => {
            json!({ "type": "integer" })
        }
        Kind::Int64 | Kind::Uint64 | Kind::Sint64 | Kind::Fixed64 | Kind::Sfixed64 => {
            json!({ "type": ["integer", "string"] })
        }
        Kind::Bool => json!({ "type": "boolean" }),
        Kind::String => json!({ "type": "string" }),
        Kind::Bytes => json!({ "type": "string", "contentEncoding": "base64" }),
        _ => json!({}),
    }
}

#[derive(Clone)]
struct DynamicCodec {
    response: MessageDescriptor,
}

#[derive(Clone, Copy, Default)]
struct DynamicEncoder;

struct DynamicDecoder {
    descriptor: MessageDescriptor,
}

impl Codec for DynamicCodec {
    type Encode = DynamicMessage;
    type Decode = DynamicMessage;
    type Encoder = DynamicEncoder;
    type Decoder = DynamicDecoder;

    fn encoder(&mut self) -> Self::Encoder {
        DynamicEncoder
    }

    fn decoder(&mut self) -> Self::Decoder {
        DynamicDecoder {
            descriptor: self.response.clone(),
        }
    }
}

impl Encoder for DynamicEncoder {
    type Item = DynamicMessage;
    type Error = tonic::Status;

    fn encode(&mut self, item: Self::Item, dst: &mut EncodeBuf<'_>) -> Result<(), Self::Error> {
        dst.reserve(item.encoded_len());
        item.encode_raw(dst);
        Ok(())
    }
}

impl Decoder for DynamicDecoder {
    type Item = DynamicMessage;
    type Error = tonic::Status;

    fn decode(&mut self, src: &mut DecodeBuf<'_>) -> Result<Option<Self::Item>, Self::Error> {
        DynamicMessage::decode(self.descriptor.clone(), src)
            .map(Some)
            .map_err(|error| tonic::Status::internal(error.to_string()))
    }
}

/// Passes protobuf bytes through untouched.
#[derive(Clone, Copy, Default)]
struct RawCodec;

impl Codec for RawCodec {
    type Encode = Vec<u8>;
    type Decode = Vec<u8>;
    type Encoder = Self;
    type Decoder = Self;

    fn encoder(&mut self) -> Self::Encoder {
        Self
    }

    fn decoder(&mut self) -> Self::Decoder {
        Self
    }
}

impl Encoder for RawCodec {
    type Item = Vec<u8>;
    type Error = tonic::Status;

    fn encode(&mut self, item: Self::Item, dst: &mut EncodeBuf<'_>) -> Result<(), Self::Error> {
        dst.put_slice(&item);
        Ok(())
    }
}

impl Decoder for RawCodec {
    type Item = Vec<u8>;
    type Error = tonic::Status;

    fn decode(&mut self, src: &mut DecodeBuf<'_>) -> Result<Option<Self::Item>, Self::Error> {
        Ok(Some(src.copy_to_bytes(src.remaining()).into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prost_types::field_descriptor_proto::{Label, Type};
    use prost_types::{DescriptorProto, FieldDescriptorProto, FileDescriptorProto};

    #[test]
    fn raw_tool_schema_exposes_payload() {
        let spec = GrpcAdapter::raw_tool_spec(
            "raw_echo",
            "raw",
            GrpcOperation::raw("test.EchoService", "Echo"),
            ToolHints::default(),
        );
        assert_eq!(
            spec.input_schema["properties"]["payload_base64"]["type"],
            "string"
        );
        let ExecutionKind::Grpc(op) = &spec.execution else {
            panic!("expected grpc execution");
        };
        assert!(op.raw);
        assert_eq!(op.path(), "/test.EchoService/Echo");
    }

    #[test]
    fn defs_hold_only_messages_that_are_referenced_again() {
        let field = |name: &str, number, target: &str| FieldDescriptorProto {
            name: Some(name.into()),
            number: Some(number),
            label: Some(Label::Optional as i32),
            r#type: Some(Type::Message as i32),
            type_name: Some(format!(".test.{target}")),
            ..Default::default()
        };
        let message = |name: &str, field| DescriptorProto {
            name: Some(name.into()),
            field,
            ..Default::default()
        };
        let mut pool = DescriptorPool::new();
        pool.add_file_descriptor_proto(FileDescriptorProto {
            name: Some("tree.proto".into()),
            package: Some("test".into()),
            syntax: Some("proto3".into()),
            message_type: vec![
                message("Leaf", vec![]),
                message("Node", vec![field("next", 1, "Node")]),
                message(
                    "Tree",
                    vec![field("leaf", 1, "Leaf"), field("node", 2, "Node")],
                ),
            ],
            ..Default::default()
        })
        .unwrap();
        let schema = message_json_schema(&pool.get_message_by_name("test.Tree").unwrap());
        let reference = json!({ "$ref": "#/$defs/test.Node" });
        let node = json!({ "type": "object", "properties": { "next": reference } });
        assert_eq!(
            schema,
            json!({
                "type": "object",
                "properties": {
                    "leaf": { "type": "object", "properties": {} },
                    "node": node,
                },
                "$defs": { "test.Node": node },
            })
        );
    }
}
