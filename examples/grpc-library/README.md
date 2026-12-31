# gRPC example: Library API

Serves Google's [Library API example](https://github.com/googleapis/googleapis/blob/9415ba048aa587b1b2df2b96fc00aa009c831597/google/example/library/v1/library.proto)
(`google.example.library.v1.LibraryService`, Apache-2.0) as MCP tools: 11 unary
RPCs with nested messages, pagination, `FieldMask` and `Empty`.

## Run

```bash
MCP_FACTORY_BASE_URL=http://127.0.0.1:50051 cargo run
```

The upstream connection opens on the first tool call. `tests/e2e/grpc_library.py`
contains an in-memory upstream server and drives a generated copy of this crate
over stdio.

## Regenerate

From `generator/`, with `pip install -e ".[grpc]"`:

```bash
mcp-gen generate \
  --input ../examples/grpc-library/proto/google/example/library/v1/library.proto \
  --proto-path ../examples/grpc-library/proto \
  --output ../examples/grpc-library \
  --base-url http://127.0.0.1:50051 \
  --name grpc-library-mcp
```
