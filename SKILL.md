---
name: mcp-factory
description: >-
  Generate a runnable or portable MCP proxy from an OpenAPI 3.x, GraphQL or gRPC
  schema (one tool per operation). Use when wrapping a REST, GraphQL or gRPC API as
  MCP tools for Claude, Cursor, or another MCP client.
---

# MCP Factory

Python `mcp-gen` emits a thin Rust crate; `mcp-factory-core` does the proxying.
One MCP tool per OpenAPI operation, GraphQL query/mutation or unary gRPC method.

## Setup

Needs Rust (`cargo`) and Python ≥ 3.11:

```bash
cd generator
python3 -m venv .venv && source .venv/bin/activate
pip install -e ".[dev]"   # editable → auto-detects mcp-factory-core
```

## Generate or package

`generate` writes a crate you `cargo run`. `package` also `cargo build --release`s
and assembles `binary` + `config.toml` + `README.txt` (add `--archive` for `.tar.gz`).

Kind auto-detects (`.yaml`/`.yml`/OpenAPI JSON → openapi; `.graphql`/`.gql`/
introspection JSON → graphql; `.proto`/`.pb`/`.binpb`/`.protoset` → grpc, included
in the `dev` extra or `pip install -e ".[grpc]"`). Override with `--kind`. `--base-url` defaults to
OpenAPI `servers[0].url` when present.

```bash
mcp-gen generate \
  --input path/to/schema.yaml \
  --output ./my-mcp \
  --base-url https://api.example.com \
  --name my-mcp
cd my-mcp && cargo run          # stdio MCP server
```

Same flags for `mcp-gen package --output ./dist/my-mcp`. Cross-compile with
`--target x86_64-unknown-linux-gnu`, or `scripts/package-linux-amd64.sh` (Docker).

| Flag | Effect |
|------|--------|
| `--transport stdio\|http\|both` | Transport (default `stdio`) |
| `--tags a,b` | OpenAPI: only these tags |
| `--include-deprecated` | Include deprecated ops |
| `--read-only` | GET/HEAD/OPTIONS + GraphQL queries only |
| `--proto-path <dir>` | gRPC: directory `.proto` imports are relative to (repeatable) |
| `--operations id1,ids_*` | OpenAPI operationIds or gRPC `pkg.Service.Method` names to keep (`*`/`?` globs; each must match) |
| `--tool-config tools.toml` | OpenAPI: runtime profiles, description overrides, cursor param, enum stripping (see `generator/mcp_gen/tool_config.py`) |
| `--no-output-schema` | Omit response schemas from `tools/list` (big specs) |
| `--compact-jsonapi` | Default `compact_jsonapi = true` (JSON:API APIs) |
| `--core-path <dir>` | Override core crate path |

## Client wiring

```json
{
  "mcpServers": {
    "my-mcp": {
      "command": "/abs/path/to/my-mcp/target/debug/my-mcp",
      "env": { "MCP_FACTORY_BASE_URL": "https://api.example.com" }
    }
  }
}
```

HTTP: `MCP_TRANSPORT=http MCP_FACTORY_BIND_ADDR=127.0.0.1:8080 cargo run`.

## Config

Env vars override `config.toml`.

| Variable | Description |
|----------|-------------|
| `MCP_FACTORY_BASE_URL` | Upstream API base URL |
| `MCP_FACTORY_BEARER_TOKEN` | Bearer auth |
| `MCP_FACTORY_API_KEY` | API key (header) |
| `MCP_FACTORY_OAUTH_CLIENT_SECRET` | OAuth2 confidential client |
| `MCP_TRANSPORT` | `stdio`, `http`, or `both` |
| `MCP_FACTORY_BIND_ADDR` | HTTP bind (default `127.0.0.1:8080`) |
| `MCP_FACTORY_COMPACT_JSONAPI` | `1` = strip JSON:API links, minify responses |
| `MCP_FACTORY_PROFILES` | Tool profiles to expose (`core,assets` or `all`) |
| `ASC_KEY_ID` / `ASC_ISSUER_ID` / `ASC_PRIVATE_KEY_PATH` | App Store Connect API key (ES256 JWT, auto-renewed) |

OAuth2 (Auth Code + PKCE): `<generated-server> --auth-login` (or
`mcp-factory-auth login --config config.toml`) → tokens in `.mcp-factory/tokens.json`.

## More

- Examples: `examples/petstore-openapi/`, `examples/graphql-example/`, `examples/grpc-library/`
- Fixtures: `generator/tests/fixtures/`
- Full reference: `README.md` · internals: `CLAUDE.md`
