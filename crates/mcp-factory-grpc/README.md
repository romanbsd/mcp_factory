# mcp-factory-grpc

Provider-agnostic gRPC execution adapter for MCP Factory.

`mcp-factory-core` defines the generic `GrpcOperation` data shape and a
`GrpcExecutor` extension point used by `ExecutionKind::Grpc` tools. This crate
implements that executor with `tonic` and `prost-reflect`; the core does not
depend on tonic or protobuf libraries.

## Modes

- **Typed** (`GrpcOperation.raw = false`): requires a protobuf
  `FileDescriptorSet`. Method input/output message descriptors drive JSON
  <-> protobuf conversion and JSON Schema generation (`method_tools`).
- **Raw** (`GrpcOperation.raw = true`): no descriptor needed. Tools accept
  `payload_base64` and return a base64 protobuf response; useful for services
  whose schemas have not been recovered yet.

## Auth

The executor asks the configured `AuthProvider` for transport-neutral outbound
metadata through `AuthProvider::apply_outbound_metadata`. The default
implementation reuses the headers set by `apply_request_auth`, so existing
header-based providers work unchanged. Query-parameter API keys are rejected.
Override the method to add other metadata (for example `x-auth-time`).

## Wiring

```rust
let adapter = GrpcAdapter::connect(
    GrpcAdapterConfig::new("https://example.googleapis.com:443")
        .with_descriptor_set_file("descriptors.pb")?,
)?;
let server = McpProxyServer::builder(config)
    .auth_provider(auth)
    .grpc_executor(Arc::new(adapter))
    .tools_owned(tools)?
    .build()?;
```

Only unary RPCs are supported. `method_tools` leaves streaming methods out, and
calling one is an error. In raw mode without a descriptor set, streaming is only
detected when a second response message arrives, after the RPC has started.

If a typed RPC succeeds but its response has no JSON form (for example an `Any`
whose type is missing from the descriptor set), the result contains
`payload_base64` and a `note` instead of the decoded fields.
