//! Exposes every unary RPC of `google.example.library.v1.LibraryService` as an
//! MCP tool, using only the compiled descriptor set.

use std::sync::Arc;

use mcp_factory_core::{McpProxyServer, ProxyConfig};
use mcp_factory_grpc::{GrpcAdapter, GrpcAdapterConfig};

const DESCRIPTORS: &[u8] = include_bytes!("../library.pb");
const SERVICE: &str = "google.example.library.v1.LibraryService";

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = ProxyConfig::load_runtime(ProxyConfig {
        base_url: "http://127.0.0.1:50051".into(),
        server_name: "grpc-library-mcp".into(),
        server_version: env!("CARGO_PKG_VERSION").into(),
        ..ProxyConfig::default()
    })?;

    let adapter = GrpcAdapter::connect(
        GrpcAdapterConfig::new(&config.base_url).with_descriptor_set(DESCRIPTORS),
    )?;
    let mut tools = adapter.method_tools(SERVICE, true)?;
    for tool in &mut tools {
        let is = |verbs: &[&str]| verbs.iter().any(|verb| tool.name.starts_with(verb));
        tool.hints.read_only = Some(is(&["Get", "List"]));
        // MergeShelves deletes the shelf it merges from.
        tool.hints.destructive = Some(is(&["Delete", "Merge", "Update"]));
    }

    McpProxyServer::builder(config)
        .grpc_executor(Arc::new(adapter))
        .tools_owned(tools)?
        .build()?
        .run()
        .await?;
    Ok(())
}
