use std::sync::Arc;

use mcp_factory_core::{AuthConfig, AuthProvider, CustomToolSpec, ProxyConfig, ProxyError};

const KEY: &str = "DREAMHOST_API_KEY";

pub fn configure_config(config: &mut ProxyConfig) -> Result<(), ProxyError> {
    if matches!(config.auth, AuthConfig::Auto) {
        config.auth = AuthConfig::Bearer {
            env_var: KEY.into(),
        };
    }
    Ok(())
}

struct DreamHostKey(String);

#[async_trait::async_trait]
impl AuthProvider for DreamHostKey {
    async fn apply_request_auth(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<reqwest::RequestBuilder, ProxyError> {
        Ok(request.bearer_auth(&self.0))
    }
}

/// Read only this server's credential. Never import other .env settings into
/// the process or include a malformed line (which may contain secrets) in errors.
pub fn build_auth_provider(
    config: &ProxyConfig,
) -> Result<Option<Arc<dyn AuthProvider>>, ProxyError> {
    if !matches!(&config.auth, AuthConfig::Bearer { env_var } if env_var == KEY)
        || std::env::var_os(KEY).is_some()
    {
        return Ok(None);
    }
    let entries = match dotenvy::from_path_iter(".env") {
        Ok(entries) => entries,
        Err(error) if error.not_found() => return Ok(None),
        Err(_) => return Err(ProxyError::Config("Could not open .env".into())),
    };
    for entry in entries {
        let (name, value) = entry.map_err(|_| ProxyError::Config("Invalid .env entry".into()))?;
        if name == KEY && !value.is_empty() {
            return Ok(Some(Arc::new(DreamHostKey(value))));
        }
    }
    Ok(None)
}

pub fn build_custom_tools(_config: &ProxyConfig) -> Vec<CustomToolSpec> {
    Vec::new()
}
