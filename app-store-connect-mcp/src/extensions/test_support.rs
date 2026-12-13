//! Shared server registration for workflow HTTP integration tests.

use std::io::Write;

use mcp_factory_core::{McpProxyServer, ProxyConfig};

pub(crate) fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

pub(super) fn server(config: ProxyConfig) -> McpProxyServer {
    McpProxyServer::builder(config.clone())
        .operation_catalog(crate::tools::operation_catalog())
        .unwrap()
        .tool_profiles(&crate::tools::build_tool_profiles())
        .unwrap()
        .custom_tools(&super::build_custom_tools(&config))
        .unwrap()
        .resources(&super::build_resources())
        .unwrap()
        .build()
        .unwrap()
}
