mod extensions;
mod resources;
mod tools;

use mcp_factory_core::{run_oauth_login, McpProxyServer, ProxyConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut config = ProxyConfig::load_runtime(ProxyConfig {
        base_url: "http://127.0.0.1:8080/graphql".to_string(),
        server_name: "graphql-mcp".to_string(),
        server_version: env!("CARGO_PKG_VERSION").to_string(),
        transport: "stdio".parse().unwrap_or_default(),
        ..ProxyConfig::default()
    })?;
    if config.base_url.is_empty() {
        config.base_url = "http://127.0.0.1:8080/graphql".to_string();
    }
    if config.server_name.is_empty() {
        config.server_name = "graphql-mcp".to_string();
    }


    let custom_tools = extensions::build_custom_tools(&config);
    let resources = resources::build_resources();
    if std::env::args().any(|a| a == "--auth-login") {
        return run_oauth_login(&config).await.map_err(Into::into);
    }
    let server = McpProxyServer::builder(config)
        .operation_catalog(tools::operation_catalog())?
        .custom_tools(&custom_tools)?
        .resources(&resources)?
        .build()?;

    drop(custom_tools);
    drop(resources);
    server.run().await?;
    Ok(())
}
