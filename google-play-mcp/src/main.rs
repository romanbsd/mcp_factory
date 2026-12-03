mod extensions;
mod resources;
mod tools;

use mcp_factory_core::{run_oauth_login, McpProxyServer, ProxyConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut config = ProxyConfig::load_runtime(ProxyConfig {
        base_url: "https://androidpublisher.googleapis.com".to_string(),
        server_name: "google-play-mcp".to_string(),
        server_version: env!("CARGO_PKG_VERSION").to_string(),
        transport: "stdio".parse().unwrap_or_default(),
        ..ProxyConfig::default()
    })?;
    if config.base_url.is_empty() {
        config.base_url = "https://androidpublisher.googleapis.com".to_string();
    }
    if config.server_name.is_empty() {
        config.server_name = "google-play-mcp".to_string();
    }

    if std::env::args().any(|a| a == "--auth-login") {
        return run_oauth_login(&config).await.map_err(Into::into);
    }

    let custom_tools = extensions::build_custom_tools(&config);
    let resources = resources::build_resources();
    let auth = extensions::build_auth_provider(&config)?;
    let server = McpProxyServer::builder(config)
        .auth_provider(auth)
        .tools(&tools::build_tools())?
        .custom_tools(&custom_tools)?
        .resources(&resources)?
        .build()?;

    drop(custom_tools);
    drop(resources);
    server.run().await?;
    Ok(())
}
