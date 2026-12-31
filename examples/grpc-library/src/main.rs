mod extensions;
mod resources;
mod tools;

use mcp_factory_core::{run_oauth_login, McpProxyServer, ProxyConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut config = ProxyConfig::load_runtime(ProxyConfig {
        base_url: "http://127.0.0.1:50051".to_string(),
        server_name: "grpc-library-mcp".to_string(),
        server_version: env!("CARGO_PKG_VERSION").to_string(),
        transport: "stdio".parse().unwrap_or_default(),
        ..ProxyConfig::default()
    })?;
    if config.base_url.is_empty() {
        config.base_url = "http://127.0.0.1:50051".to_string();
    }
    if config.server_name.is_empty() {
        config.server_name = "grpc-library-mcp".to_string();
    }


    let custom_tools = extensions::build_custom_tools(&config);
    let resources = resources::build_resources();
    if std::env::args().any(|a| a == "--auth-login") {
        return run_oauth_login(&config).await.map_err(Into::into);
    }
    let grpc = mcp_factory_grpc::GrpcAdapter::connect(
        mcp_factory_grpc::GrpcAdapterConfig::new(&config.base_url)
            .with_descriptor_set(tools::DESCRIPTOR_SET)
            .with_timeout(Some(config.timeout()))
            .with_allow_plaintext_credentials(
                std::env::var("MCP_FACTORY_ALLOW_PLAINTEXT_AUTH").is_ok_and(|value| value == "1"),
            ),
    )?;
    let server = McpProxyServer::builder(config)
        .grpc_executor(std::sync::Arc::new(grpc))
        .operation_catalog(tools::operation_catalog())?
        .custom_tools(&custom_tools)?
        .resources(&resources)?
        .build()?;

    drop(custom_tools);
    drop(resources);
    server.run().await?;
    Ok(())
}
