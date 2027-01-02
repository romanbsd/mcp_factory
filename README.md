# MCP Factory

Generate and run MCP proxy servers from OpenAPI 3.x, GraphQL, or gRPC schemas.

## Architecture

- **`mcp-factory-core`** (Rust): rmcp-based runtime that proxies tool calls to REST, GraphQL and gRPC backends over stdio or Streamable HTTP.
- **`mcp-factory-grpc`** (Rust, optional): tonic-based adapter that adds unary gRPC backends. See [gRPC backends](#grpc-backends).
- **`mcp-gen`** (Python): parses schemas and emits thin generated Rust crates.

```text
OpenAPI / GraphQL / gRPC schema
        │
        ▼
     mcp-gen (Python)
        │
        ▼
 generated Rust crate ──► mcp-factory-core ──► upstream API
```

## Use as an Agent Skill

This repo ships a root `SKILL.md`, so it works as an [Agent Skill](https://www.skills.sh/).
Install it into any skills-aware agent (Claude, Cursor, etc.):

```bash
npx skills add romanbsd/mcp_factory
```

## Quickstart

### Generate a server

```bash
cd generator
python3 -m venv .venv
source .venv/bin/activate
pip install -e ".[dev]"
```

`mcp-gen` auto-detects `crates/mcp-factory-core` from its install location (the repo checkout when using `pip install -e`). Pass `--core-path` only if the runtime crate lives elsewhere.

```bash
mcp-gen generate \
  --input tests/fixtures/minimal-openapi.yaml \
  --output ../examples/petstore-openapi \
  --base-url http://127.0.0.1:8080 \
  --name petstore-mcp
```

### Compose multiple schemas

Generate one MCP server from several OpenAPI, GraphQL, or Google Discovery
documents by repeating `--input`:

```bash
mcp-gen compose \
  --input schemas/publisher.json \
  --input schemas/reporting.json \
  --output ../google-play-mcp \
  --name google-play-mcp \
  --config ../google-play-mcp/config.toml
```

Composition rejects duplicate tool names and resource URIs. Schemas with
relative operations must share one base URL; independently hosted APIs can be
combined when their generated operations use absolute URLs.

### Add handwritten high-level tools

Generated crates include a regeneration-safe extension seam for tools that
orchestrate several generated operations. On the first generation, `mcp-gen`
creates `src/extensions.rs` with a `build_custom_tools` stub. That
file is handwritten ownership: subsequent `generate` or `compose` runs preserve
it byte-for-byte while continuing to regenerate `src/main.rs`, `src/tools.rs`,
and `src/resources.rs`.

Implement a handler with `CustomToolHandler`, describe it with
`CustomToolSpec`, and return it from `build_custom_tools()`:

```rust
use std::sync::Arc;

use mcp_factory_core::{
    async_trait, CustomToolHandler, CustomToolSpec, OperationInvoker, ProxyConfig,
    ProxyError, ToolHints, ToolResult,
};
use serde_json::{json, Value};

struct SummaryHandler;

#[async_trait]
impl CustomToolHandler for SummaryHandler {
    async fn call(
        &self,
        invoker: &dyn OperationInvoker,
        arguments: Value,
    ) -> Result<ToolResult, ProxyError> {
        let source = invoker.invoke_read_only("getPet", arguments).await?;
        if source.is_error {
            return Ok(source);
        }
        let report = json!({"summary": source.json()});
        Ok(ToolResult::text(report.to_string()).with_structured(Some(report)))
    }
}

pub fn build_custom_tools(_config: &ProxyConfig) -> Vec<CustomToolSpec> {
    vec![CustomToolSpec {
        name: "report_pet".into(),
        description: "Build a read-only pet summary.".into(),
        input_schema: json!({
            "type": "object",
            "properties": {"petId": {"type": "integer"}},
            "required": ["petId"],
            "additionalProperties": false
        }),
        hints: ToolHints {
            title: Some("Report pet".into()),
            output_schema: Some(json!({"type": "object"})),
            read_only: Some(true),
            destructive: Some(false),
            idempotent: Some(true),
            open_world: Some(true),
        },
        handler: Arc::new(SummaryHandler),
    }]
}
```

The runtime validates custom-tool input schemas, rejects duplicate generated or
custom names at startup, and limits `invoke_read_only` to operations marked
`readOnly`. Tools marked read-only are blocked from calling `invoke_mutating`.
For tools that intentionally write, enforce any required user confirmation in
the handler.
Generated mains register `tools::operation_catalog()`, so handwritten tools
can call available generated operations through `OperationInvoker` even when
tool profiles hide those operations from the client.

For handwritten tools that are ordinary `ToolSpec`s rather than custom handlers,
declare `pub fn build_extra_tools(config: &ProxyConfig) -> Vec<ToolSpec>`.
Generated mains pass those specs to `tools_owned`, so they share the normal
executor, auth, validation, profile filtering, and `tools/list` metadata with
generated tools. Each hook is wired only when `extensions.rs` declares it, so
either one can be omitted. Rerun `mcp-gen` after adding or removing a hook.

Keep larger extensions in their own module tree and make `extensions.rs` a
small stable entry point. The Google Play server demonstrates this layout:

```text
google-play-mcp/src/
  extensions.rs          # preserved entry point
  high_level/             # handwritten implementation and tests
  main.rs                 # regenerated; calls build_custom_tools()
  tools.rs                # regenerated low-level API tools
```

After changing a schema, regenerate normally and verify both layers:

```bash
mcp-gen compose ...
cargo test
```

The [generator tests](generator/tests/unit/test_render.py) cover file
preservation and hook wiring. The [Google Play MCP](google-play-mcp/README.md)
is a working example of handwritten reporting tools.

### Add prompts, completions, and dynamic resources

Declare optional hooks as `pub fn` in `src/extensions.rs`, then rerun your
`mcp-gen generate` or `mcp-gen compose` command so the generated `main.rs`
registers them. Each hook below can take zero arguments or one `&ProxyConfig`
argument. If you write your own entry point, call the corresponding method on
`McpProxyServer::builder(config)`.

| Hook | Returns | Builder method | Use it to |
|------|---------|----------------|-----------|
| `build_contextual_tools` | `Vec<ContextualToolSpec>` | `.contextual_tools(&tools)?` | Access per-call cancellation, the client peer, and form elicitation through `ToolContext`. |
| `build_prompts` | `Vec<PromptSpec>` | `.prompts(&prompts)?` | Offer reusable messages through `prompts/list` and `prompts/get`. Pair an rmcp `Prompt` and its `PromptArgument` declarations with a `PromptHandler` using `PromptSpec::new(prompt, handler)`. |
| `build_resource_provider` | `Arc<dyn ResourceProvider>` | `.resource_provider(provider)` | List dynamic resources and URI templates and read text or binary `ResourcePayload`s. |
| `build_completion_provider` | `Arc<dyn CompletionProvider>` | `.completion_provider(provider)` | Suggest values as clients fill in prompt arguments or resource template variables. |

`ToolContext::elicit` returns `Unsupported` when the client lacks form
elicitation. Handle that outcome along with `Declined`, `Cancelled`, and
`Accepted(value)`. For a confirmation form, check the returned `confirm`
field before proceeding. The runtime advertises prompts when at least one is
registered and completions when a provider is registered. Prompt handlers
receive arguments after the runtime checks for missing or blank required
values and unexpected argument names.

#### Complete argument values

`completion/complete` passes your provider the original rmcp `CompleteRequestParams`.
Use `request.r#ref` for the prompt or resource template, `request.argument` for the
name and partial value, and `request.context` for previously resolved arguments.
Return candidates in display order. The runtime removes empty strings and
duplicates, keeps at most 100 values, and reports the full count in `total`
and truncation in `hasMore`.

For a prompt registered as `summarize` with a `period` argument, add this hook
alongside `build_prompts` in `src/extensions.rs`:

```rust
use std::sync::Arc;

use mcp_factory_core::{
    async_trait, CompletionProvider, CompleteRequestParams, ProxyError,
};

struct PeriodCompletions;

#[async_trait]
impl CompletionProvider for PeriodCompletions {
    async fn complete(&self, request: &CompleteRequestParams) -> Result<Vec<String>, ProxyError> {
        if request.r#ref.as_prompt_name() != Some("summarize") || request.argument.name != "period" {
            return Ok(Vec::new());
        }

        Ok(["daily", "weekly", "monthly"]
            .into_iter()
            .filter(|period| period.starts_with(request.argument.value.as_str()))
            .map(str::to_owned)
            .collect())
    }
}

pub fn build_completion_provider() -> Arc<dyn CompletionProvider> {
    Arc::new(PeriodCompletions)
}
```

Use `request.r#ref.as_resource_uri()` for a template such as
`reports://summary/{period}`. The [handler tests](crates/mcp-factory-core/tests/mcp_handler.rs)
show how to exercise both reference kinds with `McpProxyServer::complete_result`.

#### Serve resources and notify subscribers

Return rmcp `Resource` values from `ResourceProvider::resources()` and
`ResourceTemplate` values from `templates()`. Both are re-exported by `mcp_factory_core`.
Implement `read(uri)` for concrete URIs, including those expanded from templates.
Return `Ok(None)` for an unknown URI. Static resources take precedence over
provider entries at the same URI.

To advertise subscriptions, return `true` from `supports_subscriptions` and
implement both `subscribe` and `unsubscribe`. Both methods receive a
`&SessionId` from `mcp_factory_core::resources`. Store the `ResourceNotifier`
from `subscribe` by `(URI, SessionId)` and remove only that entry on
`unsubscribe`. Call `notifier.updated(uri)` to alert a subscriber to a changed
resource. For list changes, keep the notifier from `initialized` by session
and call `notifier.list_changed()`. Remove stored notifiers when a send fails.

Stdio has one session. Streamable HTTP subscriptions and initialization
notifiers require a stateful session and its `Mcp-Session-Id` header.
Stateless HTTP rejects subscribe and unsubscribe requests to a registered
provider. See the [HTTP tests](crates/mcp-factory-core/tests/transport_http.rs)
for a two-session example that unsubscribes one client independently.

### gRPC backends

`mcp-gen` also reads `.proto` files and compiled descriptor sets (`.pb`,
`.binpb`, `.protoset`), and creates one tool per unary RPC:

```bash
pip install -e ".[grpc]"   # bundles protoc
mcp-gen generate \
  --input proto/google/example/library/v1/library.proto \
  --proto-path proto \
  --output ./library-mcp \
  --base-url https://library.example.com
```

`--proto-path` is the directory that imports are relative to. Descriptor sets
must be built with `protoc --include_imports`; add `--include_source_info` to
keep comments as tool descriptions. `--base-url` defaults to the service's
`google.api.default_host`. Select methods with
`--operations "package.Service.*"`, or use `--tool-config` for profiles and
descriptions.

- **Schemas:** input and output schemas follow the protobuf JSON mapping,
  including well-known types such as `Timestamp` and `FieldMask`. The server
  derives them at startup from the embedded descriptors, so they do not appear
  in `tools.rs`.
- **Hints:** read-only and destructive hints come from `google.api.http` or
  `idempotency_level`, and stay unset when the schema has neither. `--read-only`
  keeps only methods the schema marks as read-only.
- **Auth:** bearer, API-key header, OAuth2 and provider adapters send their
  headers as gRPC metadata. Query-parameter API keys are rejected.
- **Connection:** opened on the first call, so the server starts even if the
  upstream is down. `timeout_secs` limits each call.
- **No descriptors:** `GrpcAdapter::raw_tool_spec` exposes one method with
  base64-encoded protobuf payloads.

A path in the endpoint URL, such as `https://gateway.example.com/grpc`, prefixes
every method path. Responses are limited to 64 MiB, as for REST and GraphQL.

Current limits: streaming methods are left out, and gRPC schemas cannot be
combined with others in `compose`.

Over `http://`, credentials are only sent to loopback hosts. If the network
encrypts traffic itself, such as a service mesh, set
`MCP_FACTORY_ALLOW_PLAINTEXT_AUTH=1` to allow other hosts.

To configure the adapter yourself (TLS domain, response limit, a connection
shared with handwritten tools), declare this hook in `src/extensions.rs`:

```rust
pub fn build_grpc_adapter(config: &ProxyConfig) -> Result<Arc<GrpcAdapter>, ProxyError>
```

It replaces the generated `GrpcAdapter::connect` call, so pass
`crate::tools::DESCRIPTOR_SET` and `config.timeout()` yourself.
`MCP_FACTORY_ALLOW_PLAINTEXT_AUTH` has no effect unless the hook reads it.
The hook also works with OpenAPI and GraphQL schemas, for gRPC `ToolSpec`s
returned by `build_extra_tools`.

See [`examples/grpc-library`](examples/grpc-library) for a generated server. To
use the adapter from handwritten code, see its
[README](crates/mcp-factory-grpc/README.md).

### Build the Google Play MCP release binary

From the repository root, build the Google Play MCP workspace member in release
mode:

```bash
cargo build --release -p google-play-mcp
```

The binary is written to
`target/release/google-play-mcp`.

### Run generated server (stdio)

```bash
cd examples/petstore-openapi
cargo run
```

Configure Cursor MCP with:

```json
{
  "mcpServers": {
    "petstore": {
      "command": "/path/to/examples/petstore-openapi/target/debug/petstore-mcp"
    }
  }
}
```

### Package a portable binary

Build a release binary and assemble a directory you can copy to another machine
(same OS/CPU as the build host, unless you pass `--target` for cross-compilation):

```bash
mcp-gen package \
  --input tests/fixtures/minimal-openapi.yaml \
  --output ../dist/petstore-mcp \
  --base-url http://127.0.0.1:8080 \
  --name petstore-mcp
```

This produces:

```text
dist/petstore-mcp/
  petstore-mcp    # release binary
  config.toml     # default upstream URL and transport
  README.txt      # Cursor config and env var reference
```

Copy the whole directory to the target machine, then point Cursor at the binary:

```json
{
  "mcpServers": {
    "petstore": {
      "command": "/path/on/target/petstore-mcp/petstore-mcp",
      "env": {
        "MCP_FACTORY_BASE_URL": "https://api.example.com"
      }
    }
  }
}
```

Optional flags:

| Flag | Description |
|------|-------------|
| `--archive` | Also write `dist/petstore-mcp.tar.gz` for `scp`/upload |
| `--target <triple>` | Cross-compile (e.g. `x86_64-unknown-linux-gnu`) |
| `--keep-source` | Keep generated Rust source as `dist/petstore-mcp-source/` |

#### Linux amd64 on Apple Silicon (Docker)

The easiest way to build a Linux x86_64 binary on an arm64 Mac is to run the
package step inside a `linux/amd64` container. No cross-linker or `--target`
setup required — only [Docker](https://docs.docker.com/get-docker/).

```bash
scripts/package-linux-amd64.sh \
  --input generator/tests/fixtures/minimal-openapi.yaml \
  --output dist/petstore-mcp-linux-amd64 \
  --base-url https://api.example.com \
  --name petstore-mcp \
  --archive
```

The script mounts the repo, installs `mcp-gen` in a `rust:bookworm` container,
and runs `mcp-gen package`. Output lands in `dist/` on your host.

Copy to the Linux host and extract:

```bash
scp dist/petstore-mcp-linux-amd64.tar.gz user@server:
ssh user@server 'tar xzf petstore-mcp-linux-amd64.tar.gz'
```

The first run downloads Rust crates and may take a few minutes.

<details>
<summary>Alternative: native cross-compile with <code>--target</code></summary>

If you prefer not to use Docker, install a Linux cross-linker and pass
`--target x86_64-unknown-linux-gnu` to `mcp-gen package` directly:

```bash
brew tap messense/macos-cross-toolchains
brew install x86_64-unknown-linux-gnu
rustup target add x86_64-unknown-linux-gnu
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc

mcp-gen package \
  --input tests/fixtures/minimal-openapi.yaml \
  --output ../dist/petstore-mcp-linux-amd64 \
  --base-url https://api.example.com \
  --name petstore-mcp \
  --target x86_64-unknown-linux-gnu \
  --archive
```

</details>

GraphQL SDL (`.graphql`/`.gql`) and GraphQL introspection JSON work the same way —
swap `--input` for your schema file. Swagger/OpenAPI 3.x YAML or JSON is auto-detected.

```bash
mcp-gen package \
  --input tests/fixtures/minimal.graphql \
  --output ../dist/graphql-mcp \
  --base-url http://127.0.0.1:8080/graphql \
  --name graphql-mcp \
  --archive
```

### HTTP transport

```bash
MCP_TRANSPORT=http MCP_FACTORY_BIND_ADDR=127.0.0.1:8080 cargo run
```

Set `MCP_FACTORY_HTTP_STATELESS=true` (or top-level `http_stateless = true`
in config) to disable MCP sessions. Stateful HTTP remains the default.
Stateless clients send independent POSTs with `MCP-Protocol-Version`; session
GET and DELETE are unavailable. Authentication still applies on every request.
Upstream credential caches remain process-local. Use stateful HTTP for
[resource subscriptions](#serve-resources-and-notify-subscribers).

## Testing

```bash
# Rust
cargo test
cargo clippy -- -D warnings

# Python
cd generator
source .venv/bin/activate
pytest tests --cov=mcp_gen --cov-fail-under=85

# Update golden files after intentional template changes
UPDATE_GOLDEN=1 pytest tests/golden

# Cross-layer e2e
bash tests/e2e/run.sh
```

## Generated MCP surface

| Primitive | Source |
|-----------|--------|
| Tools | One per OpenAPI operation or GraphQL query/mutation field |
| Resources | One `schema://...` resource per input schema, plus `meta://tools` tool indexes (merged when inputs share a URI) |

Each tool also carries hints derived from the schema, so the client sees more
than just a name and input schema:

- **`title`** from the OpenAPI `summary`.
- **`outputSchema`** from the first 2xx JSON response (OpenAPI) or the field's
  return type (GraphQL), so results can be validated and read field-by-field.
- **Annotations** from the operation: `readOnly`/`idempotent` for `GET`/`HEAD`
  and GraphQL queries, `destructive` for `DELETE`, `openWorld` always (it's an
  external API). Mutations and `POST`/`PATCH` are neither read-only nor
  idempotent.
- **Input schema** preserves `enum`, `format`, etc. (GraphQL enums become
  `{ "type": "string", "enum": [...] }`).

### Long-running tools (SEP-2663)

Tools whose work outlives a normal request can run as tasks. Opt in per tool:

```rust
let server = McpProxyServer::builder(config)
    .custom_tools(&tools)?
    .task_tool(
        "sync_account",
        TaskSpec::optional()
            .with_ttl_ms(30 * 60_000)
            .with_poll_interval_ms(500),
    )
    .build()?;
```

The runtime then:

- advertises `io.modelcontextprotocol/tasks` only when at least one tool opted
  in **and** the transport can scope a task (stateful HTTP or stdio), and
  rejects a `task_tool` name that is not registered;
- returns a `CreateTaskResult` for a task-capable client on those transports and
  runs the call in rmcp's `TaskManager`, answering `tasks/get`, `tasks/update`
  and `tasks/cancel` from it;
- keeps `TaskMode::Optional` tools inline for clients that did not declare the
  extension, and fails `TaskMode::Required` ones with `-32021`;
- exposes `ToolContext::task()` and `ToolContext::report_status()`, so a handler
  can report progress; `ToolContext::cancellation()` fires on `tasks/cancel`,
  not when the originating request ends (a task outlives it).

Background tasks require stateful HTTP or stdio: with `http_stateless = true`
the extension is not advertised, `TaskMode::Optional` tools run inline even for
a client that declared tasks, and `TaskMode::Required` tools return an error.

Tasks are held in process memory: a restart loses them. Durable storage behind
the same interface is the deployment's concern.

### Response mapping

The runtime adapts each upstream response into the richest MCP result it can:

| Upstream | MCP result |
|----------|------------|
| JSON body | text content **plus** `structuredContent` (the parsed JSON) |
| Non-JSON text | text content (decoded per the response charset) |
| Binary (image/audio/other) | `image` / `audio` / embedded blob resource, base64, with its MIME type |
| Large text (> 256 KiB) | embedded resource block instead of inline text |
| `204 No Content` | explicit success message |
| Non-2xx | tool error (`isError`) with `structuredContent` = `{ status, retryable, hint (401/403), retry_after, problem }` (RFC 7807 `problem+json` parsed when present) |

Useful response headers (`Location`, `Link`, `Retry-After`, `ETag`,
rate-limit, `Content-Range`) are surfaced under the result's `_meta` as
`http.<header>` so the client can chain requests and respect quotas.

In Rust extensions, `ToolResult::json()` consumes the result and returns its
structured value or parses its text body as JSON. It returns `None` when the
result has neither structured data nor JSON text.

For handwritten GraphQL requests, call
`GraphQLProxyExecutor::execute_operation(&operation, arguments)` with a
`GraphQLOperation` containing the document and variable bindings. The executor
uses its configured endpoint and auth provider. On partial success, the
structured result contains the available `data`, and the text contains both
`data` and `errors`. Check the text when you need to distinguish partial from
complete data.

### Media uploads

Google Discovery methods with a `mediaUpload.protocols.simple` block generate
a tool taking `mediaFile` (required, a path relative to `MCP_FACTORY_MEDIA_ROOT`)
and `mediaContentType`. Uploads fail closed unless `MCP_FACTORY_MEDIA_ROOT` is
set to an existing directory; the runtime canonicalizes and confines the file
to that root (rejecting traversal and symlink escapes), enforces the
Discovery document's `maxSize`/`accept` constraints, and streams the file
straight to the upstream request body without buffering it in memory.

## Configuration

Environment variables:

| Variable | Description |
|----------|-------------|
| `MCP_FACTORY_CONFIG` | Explicit path to `config.toml` |
| `MCP_FACTORY_BASE_URL` | Upstream API base URL |
| `MCP_FACTORY_BEARER_TOKEN` | Bearer auth token |
| `MCP_FACTORY_API_KEY` | API key (header mode) |
| `MCP_FACTORY_OAUTH_CLIENT_SECRET` | OAuth2 client secret (optional, for confidential clients) |
| `MCP_TRANSPORT` | `stdio`, `http`, or `both` |
| `MCP_FACTORY_BIND_ADDR` | HTTP bind address (default `127.0.0.1:8080`) |
| `MCP_FACTORY_HTTP_PATH` | HTTP mount path (default `/mcp`) |
| `MCP_FACTORY_HTTP_STATELESS` | `true`/`false`: disable MCP sessions (default `false`, config: `http_stateless`) |
| `MCP_FACTORY_TIMEOUT` | Upstream request timeout, seconds |
| `MCP_FACTORY_MEDIA_ROOT` | Directory media-upload tools may read files from (unset disables them) |
| `MCP_FACTORY_COMPACT_JSONAPI` | `1`/`0`: strip JSON:API `links` and link-only relationships, minify JSON responses (config: `compact_jsonapi`) |
| `MCP_FACTORY_PROFILES` | Comma-separated tool profiles to expose for servers generated with `--tool-config`; `all` exposes every profile, unknown names are a startup error (config: `profiles`) |
| `ASC_KEY_ID`, `ASC_ISSUER_ID`, `ASC_PRIVATE_KEY_PATH` | App Store Connect API key; when all three are set and no `[auth]` is configured, requests carry an ES256 JWT renewed before its 20-minute limit (App Store server adapter: `[auth] type = "external"`, `provider = "app_store_connect"`; custom environment names go in `[auth.options]`) |

Generated crates ship a `config.toml` template. At runtime, the server uses
the file named by `MCP_FACTORY_CONFIG`, or looks for `config.toml` in the
current directory and then beside the executable. The selected file overrides
generated defaults. Environment overrides are applied last.
When `[auth]` selects the same type and provider as the generated default,
omitted fields inherit their defaults. A different type, external provider,
or OAuth endpoint or client ID replaces the auth section.
Omitting `[auth]` uses the generated auth default, normally `auto`, which
permits credential environment defaults.
An explicit `[auth] type = "none"` disables authentication and these defaults.

`--base-url` is optional at generation time when the OpenAPI schema declares a
`servers[].url` — it's used as the default (and baked into `config.toml`),
still overridable via the flag or `MCP_FACTORY_BASE_URL` at runtime.

### OAuth2 (Authorization Code + PKCE)

For APIs that use OAuth2 instead of a static bearer token, configure `[auth]` with `type = "oauth2"` in `config.toml` (see the commented template in generated crates).

On a **stdio** server (the common case for local MCP clients like Cursor), the Authorization Code + PKCE flow launches **automatically** the first time a tool call needs a token: the server opens your browser, runs a loopback listener for the callback, stores the tokens, and completes the call. Subsequent calls reuse and silently refresh them. Progress is printed to stderr so it never corrupts the stdio protocol. (The very first call may exceed a client's tool-call timeout while you log in — just retry once tokens are stored, or pre-authenticate below.)

Auto-login is disabled for **HTTP** transport, where the server may be remote/headless; there you must log in ahead of time.

To log in ahead of time and store tokens locally (file mode `0600`, default `.mcp-factory/tokens.json`):

```bash
# Standalone CLI (from mcp-factory-core)
cargo run -p mcp-factory-core --bin mcp-factory-auth -- login --config config.toml

# Or via generated server
cargo run -- --auth-login
```

If `src/extensions.rs` defines `build_auth_provider(&ProxyConfig)`, the
generated server resolves that hook before handling `--auth-login`. `Ok(None)`
keeps the configured core authentication and the built-in OAuth login path.
`Ok(Some(provider))` uses the extension's provider and bypasses the built-in
login. The configured external adapter must be available for startup to
succeed. See the [provider adapter guide](crates/mcp-factory-provider-auth/README.md).

Check or clear stored tokens:

```bash
mcp-factory-auth status --config config.toml
mcp-factory-auth logout --config config.toml
```

The runtime refreshes access tokens automatically before upstream calls when a refresh token is present.

## Examples

- [`examples/petstore-openapi`](examples/petstore-openapi) — OpenAPI proxy with path/query/body params
- [`examples/graphql-example`](examples/graphql-example) — GraphQL query + mutation tools
- [`examples/grpc-library`](examples/grpc-library) — unary gRPC tools built from a protobuf descriptor set

### DreamHost

[DreamHost MCP](dreamhost-mcp/README.md) generates tools from DreamHost's v1
OpenAPI reference. Both read and write tools are enabled by default.
[Generate a DreamHost API key](https://panel.dreamhost.com/?tree=api.dashboard)
and set `DREAMHOST_API_KEY` in `.env`.

### Google Analytics

[Google Analytics MCP](google-analytics-mcp/README.md) exposes compact reporting,
metadata, configuration and audit workflows backed by pinned official Data and
Admin Discovery documents. Advanced profiles expose the generated API operations.

## License

MCP Factory is licensed under the [MIT License](LICENSE). This includes the
provider servers and their bundled configuration files.
