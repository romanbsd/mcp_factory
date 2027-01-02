#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
GENERATOR="$ROOT/generator"
VENV="$GENERATOR/.venv"

if [[ ! -x "$VENV/bin/mcp-gen" ]]; then
  python3 -m venv "$VENV"
fi
# Always run: an existing venv may predate newer extras. Quick when satisfied.
"$VENV/bin/pip" install -e "$GENERATOR[dev]" -q

TMPDIR="$(mktemp -d)"
trap 'rm -rf "$TMPDIR"' EXIT

# Shared by the plain cargo steps so core and its dependencies compile once.
SHARED_TARGET="$TMPDIR/target"

"$VENV/bin/mcp-gen" generate \
  --input "$GENERATOR/tests/fixtures/minimal-openapi.yaml" \
  --output "$TMPDIR/openapi-server" \
  --base-url "http://127.0.0.1:1" \
  --name e2e-openapi

"$VENV/bin/mcp-gen" generate \
  --input "$GENERATOR/tests/fixtures/minimal.graphql" \
  --output "$TMPDIR/graphql-server" \
  --base-url "http://127.0.0.1:1/graphql" \
  --name e2e-graphql

(
  cd "$TMPDIR/openapi-server"
  CARGO_TARGET_DIR="$SHARED_TARGET" cargo check -q
)
(
  cd "$TMPDIR/graphql-server"
  CARGO_TARGET_DIR="$SHARED_TARGET" cargo check -q
)

# Optional hooks must type-check without build_custom_tools, and the gRPC adapter
# hook must pull in its crate even for a non-gRPC schema.
cat >"$TMPDIR/graphql-server/src/extensions.rs" <<'EOF'
use std::sync::Arc;

use mcp_factory_core::{ProxyConfig, ProxyError, ToolSpec};
use mcp_factory_grpc::{GrpcAdapter, GrpcAdapterConfig};

pub fn build_extra_tools(_config: &ProxyConfig) -> Vec<ToolSpec> {
    Vec::new()
}

pub fn build_grpc_adapter(config: &ProxyConfig) -> Result<Arc<GrpcAdapter>, ProxyError> {
    GrpcAdapter::connect(GrpcAdapterConfig::new(&config.base_url)).map(Arc::new)
}
EOF
"$VENV/bin/mcp-gen" generate \
  --input "$GENERATOR/tests/fixtures/minimal.graphql" \
  --output "$TMPDIR/graphql-server" \
  --base-url "http://127.0.0.1:1/graphql" \
  --name e2e-graphql
(
  cd "$TMPDIR/graphql-server"
  CARGO_TARGET_DIR="$SHARED_TARGET" cargo check -q
)

PKG_OUT="$TMPDIR/dist/petstore-mcp"
"$VENV/bin/mcp-gen" package \
  --input "$GENERATOR/tests/fixtures/minimal-openapi.yaml" \
  --output "$PKG_OUT" \
  --base-url "http://127.0.0.1:1" \
  --name e2e-openapi

test -x "$PKG_OUT/e2e-openapi"
test -f "$PKG_OUT/config.toml"
test -f "$PKG_OUT/README.txt"

# Launch the packaged binary from a different working directory. Its sibling
# config must still win over generated defaults.
cat >"$PKG_OUT/config.toml" <<'EOF'
base_url = "http://127.0.0.1:1"
server_name = "portable-config-name"
transport = "stdio"
EOF
PORTABLE_RESPONSE="$({
  cd "$TMPDIR"
  unset MCP_FACTORY_CONFIG
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"e2e","version":"1.0"}}}' \
    | "$PKG_OUT/e2e-openapi"
})"
grep -q 'portable-config-name' <<<"$PORTABLE_RESPONSE"

# Generated gRPC server against an independent (Python grpcio) upstream.
"$VENV/bin/mcp-gen" generate \
  --input "$ROOT/examples/grpc-library/proto/google/example/library/v1/library.proto" \
  --proto-path "$ROOT/examples/grpc-library/proto" \
  --output "$TMPDIR/grpc-server" \
  --name grpc-library-mcp
CARGO_TARGET_DIR="$SHARED_TARGET" cargo build -q \
  --manifest-path "$TMPDIR/grpc-server/Cargo.toml"
"$VENV/bin/python" "$ROOT/tests/e2e/grpc_library.py" \
  "$SHARED_TARGET/debug/grpc-library-mcp"

echo "cross-layer e2e: ok"
