# gRPC example: Library API

Serves Google's [Library API example](https://github.com/googleapis/googleapis/blob/9415ba048aa587b1b2df2b96fc00aa009c831597/google/example/library/v1/library.proto)
(`google.example.library.v1.LibraryService`, Apache-2.0) as MCP tools: 11 unary
RPCs with nested messages, pagination, `FieldMask` and `Empty`.

There is no generated code. Tool names, input schemas and output schemas come
from `library.pb`, a compiled `FileDescriptorSet`.

## Run

The example connects on the first tool call, so it can start before the gRPC
server:

```bash
MCP_FACTORY_BASE_URL=http://127.0.0.1:50051 cargo run
```

`tests/e2e/grpc_library.py` contains an in-memory server and drives this example
over stdio.

## Regenerate `library.pb`

Run this here after changing the `.proto`:

```bash
pip install grpcio-tools googleapis-common-protos
python -m grpc_tools.protoc \
  -I proto -I "$(python -c 'import sysconfig; print(sysconfig.get_path("purelib"))')" \
  --include_imports --descriptor_set_out=library.pb \
  google/example/library/v1/library.proto
```
