use std::env;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::error::ProxyError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TransportMode {
    #[default]
    Stdio,
    Http,
    Both,
}

impl std::str::FromStr for TransportMode {
    type Err = ProxyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "stdio" => Ok(TransportMode::Stdio),
            "http" => Ok(TransportMode::Http),
            "both" => Ok(TransportMode::Both),
            other => Err(ProxyError::Config(format!(
                "invalid transport value: {other} (expected stdio, http, or both)"
            ))),
        }
    }
}

fn default_client_secret_env() -> String {
    "MCP_FACTORY_OAUTH_CLIENT_SECRET".to_string()
}

pub fn default_token_store_path() -> PathBuf {
    if let Ok(dir) = env::var("XDG_CONFIG_HOME") {
        return PathBuf::from(dir).join("mcp-factory").join("tokens.json");
    }
    PathBuf::from(".mcp-factory/tokens.json")
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthConfig {
    /// Allow environment defaults when authentication was not configured.
    #[default]
    Auto,
    /// Explicitly disable authentication, including environment defaults.
    None,
    Bearer {
        #[serde(default = "default_bearer_env")]
        env_var: String,
    },
    ApiKeyHeader {
        header: String,
        #[serde(default = "default_api_key_env")]
        env_var: String,
    },
    ApiKeyQuery {
        param: String,
        #[serde(default = "default_api_key_env")]
        env_var: String,
    },
    #[serde(rename = "oauth2")]
    OAuth2 {
        authorization_endpoint: String,
        token_endpoint: String,
        client_id: String,
        #[serde(default = "default_client_secret_env")]
        client_secret_env: String,
        scopes: Vec<String>,
        #[serde(default)]
        redirect_uri: Option<String>,
        #[serde(default = "default_token_store_path")]
        token_store: PathBuf,
    },
    /// Configuration interpreted by a server-owned auth adapter.
    External {
        provider: String,
        #[serde(default)]
        options: serde_json::Map<String, serde_json::Value>,
    },
}

fn default_bearer_env() -> String {
    "MCP_FACTORY_BEARER_TOKEN".to_string()
}

fn default_api_key_env() -> String {
    "MCP_FACTORY_API_KEY".to_string()
}

impl AuthConfig {
    pub fn bearer() -> Self {
        Self::Bearer {
            env_var: default_bearer_env(),
        }
    }

    pub fn api_key_header(header: impl Into<String>) -> Self {
        Self::ApiKeyHeader {
            header: header.into(),
            env_var: default_api_key_env(),
        }
    }

    pub fn api_key_query(param: impl Into<String>) -> Self {
        Self::ApiKeyQuery {
            param: param.into(),
            env_var: default_api_key_env(),
        }
    }

    pub fn resolve_secret(&self) -> Option<String> {
        let env_var = match self {
            Self::Auto | Self::None | Self::OAuth2 { .. } | Self::External { .. } => return None,
            Self::Bearer { env_var } => env_var,
            Self::ApiKeyHeader { env_var, .. } => env_var,
            Self::ApiKeyQuery { env_var, .. } => env_var,
        };
        env::var(env_var).ok().filter(|v| !v.is_empty())
    }

    pub fn oauth_client_secret(&self) -> Option<String> {
        let Self::OAuth2 {
            client_secret_env, ..
        } = self
        else {
            return None;
        };
        env::var(client_secret_env).ok().filter(|v| !v.is_empty())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub base_url: String,
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default = "default_timeout_secs")]
    pub timeout_secs: u64,
    #[serde(default)]
    pub transport: TransportMode,
    #[serde(default = "default_bind_addr")]
    pub bind_addr: String,
    #[serde(default = "default_http_path")]
    pub http_path: String,
    /// Disable MCP sessions; every HTTP request is independently authenticated.
    #[serde(default)]
    pub http_stateless: bool,
    #[serde(default)]
    pub server_name: String,
    #[serde(default = "default_server_version")]
    pub server_version: String,
    /// Root containing files exposed to generated media-upload tools. Media
    /// tools fail closed when this is not configured.
    #[serde(default)]
    pub media_root: Option<PathBuf>,
    /// Strip JSON:API `links` and empty relationships from REST JSON
    /// responses and minify them, to save LLM context. `None` (unset) means
    /// off; generated servers fill in their generation-time default.
    #[serde(default)]
    pub compact_jsonapi: Option<bool>,
    /// Tool profiles to expose (see `McpProxyServerBuilder::tool_profiles`).
    /// `None` exposes every tool; `"all"` matches every profile.
    #[serde(default)]
    pub profiles: Option<Vec<String>>,
}

fn default_timeout_secs() -> u64 {
    30
}

fn default_bind_addr() -> String {
    "127.0.0.1:8080".to_string()
}

fn default_http_path() -> String {
    "/mcp".to_string()
}

fn default_server_version() -> String {
    "0.1.0".to_string()
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            base_url: String::new(),
            auth: AuthConfig::Auto,
            timeout_secs: default_timeout_secs(),
            transport: TransportMode::Stdio,
            bind_addr: default_bind_addr(),
            http_path: default_http_path(),
            http_stateless: false,
            server_name: String::new(),
            server_version: default_server_version(),
            media_root: None,
            compact_jsonapi: None,
            profiles: None,
        }
    }
}

impl ProxyConfig {
    pub fn timeout(&self) -> Duration {
        Duration::from_secs(self.timeout_secs)
    }

    /// Whether tools in `profile` should be exposed under this configuration.
    pub fn profile_enabled(&self, profile: &str) -> bool {
        self.profiles
            .as_ref()
            .is_none_or(|enabled| enabled.iter().any(|name| name == profile || name == "all"))
    }

    pub fn from_env() -> Result<Self, ProxyError> {
        Self::default().apply_env_overrides()
    }

    fn apply_env_overrides(mut self) -> Result<Self, ProxyError> {
        if let Ok(base_url) = env::var("MCP_FACTORY_BASE_URL") {
            self.base_url = base_url;
        }
        if let Ok(transport) = env::var("MCP_TRANSPORT") {
            self.transport = transport.parse()?;
        }
        if let Ok(bind) = env::var("MCP_FACTORY_BIND_ADDR") {
            self.bind_addr = bind;
        }
        if let Ok(path) = env::var("MCP_FACTORY_HTTP_PATH") {
            self.http_path = path;
        }
        if let Ok(value) = env::var("MCP_FACTORY_HTTP_STATELESS") {
            self.http_stateless = match value.trim().to_ascii_lowercase().as_str() {
                "1" | "true" | "yes" => true,
                "0" | "false" | "no" | "" => false,
                _ => {
                    return Err(ProxyError::Config(
                        "invalid MCP_FACTORY_HTTP_STATELESS boolean".into(),
                    ))
                }
            };
        }
        if let Ok(timeout) = env::var("MCP_FACTORY_TIMEOUT") {
            self.timeout_secs = timeout.parse().map_err(|_| {
                ProxyError::Config(format!("invalid MCP_FACTORY_TIMEOUT: {timeout}"))
            })?;
        }
        if let Some(media_root) =
            env::var_os("MCP_FACTORY_MEDIA_ROOT").filter(|value| !value.is_empty())
        {
            self.media_root = Some(PathBuf::from(media_root));
        }
        if let Ok(compact) = env::var("MCP_FACTORY_COMPACT_JSONAPI") {
            self.compact_jsonapi = Some(match compact.trim().to_ascii_lowercase().as_str() {
                "1" | "true" | "yes" => true,
                "0" | "false" | "no" | "" => false,
                _ => {
                    return Err(ProxyError::Config(format!(
                        "invalid MCP_FACTORY_COMPACT_JSONAPI: {compact}"
                    )))
                }
            });
        }
        if let Ok(profiles) = env::var("MCP_FACTORY_PROFILES") {
            let profiles: Vec<String> = profiles
                .split(',')
                .map(str::trim)
                .filter(|profile| !profile.is_empty())
                .map(str::to_string)
                .collect();
            // A blank variable means "not configured", like the other knobs;
            // an empty list would silently hide every profiled tool.
            if !profiles.is_empty() {
                self.profiles = Some(profiles);
            }
        }
        if matches!(self.auth, AuthConfig::Auto) {
            if env::var("MCP_FACTORY_BEARER_TOKEN")
                .ok()
                .filter(|v| !v.is_empty())
                .is_some()
            {
                self.auth = AuthConfig::bearer();
            } else if env::var("MCP_FACTORY_API_KEY")
                .ok()
                .filter(|v| !v.is_empty())
                .is_some()
            {
                self.auth = AuthConfig::api_key_header("X-API-Key");
            }
        }
        Ok(self)
    }

    pub fn load(path: impl AsRef<Path>) -> Result<Self, ProxyError> {
        let contents = std::fs::read_to_string(path.as_ref())
            .map_err(|e| ProxyError::Config(format!("failed to read config: {e}")))?;
        toml::from_str(&contents)
            .map_err(|e| ProxyError::Config(format!("failed to parse config: {e}")))
    }

    /// Load runtime configuration using an explicit override first, then the
    /// process working directory, then the directory containing the executable.
    /// File values override generated defaults, and environment values override both.
    pub fn load_runtime(defaults: Self) -> Result<Self, ProxyError> {
        let explicit = env::var_os("MCP_FACTORY_CONFIG")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
        let config = match select_runtime_config_path(explicit, env::current_dir, env::current_exe)?
        {
            Some(path) => {
                let contents = std::fs::read_to_string(path)
                    .map_err(|e| ProxyError::Config(format!("failed to read config: {e}")))?;
                let mut file: toml::Table = toml::from_str(&contents)
                    .map_err(|e| ProxyError::Config(format!("failed to parse config: {e}")))?;
                let mut merged = toml::Table::try_from(defaults)
                    .map_err(|e| ProxyError::Config(format!("failed to encode defaults: {e}")))?;
                if let (Some(default_auth), Some(file_auth)) = (
                    merged.get("auth").and_then(toml::Value::as_table),
                    file.get_mut("auth").and_then(toml::Value::as_table_mut),
                ) {
                    inherit_auth_defaults(default_auth, file_auth);
                }
                merged.extend(file);
                merged
                    .try_into()
                    .map_err(|e| ProxyError::Config(format!("failed to parse config: {e}")))?
            }
            None => defaults,
        };
        config.apply_env_overrides()
    }

    pub fn merge_env(self) -> Result<Self, ProxyError> {
        self.apply_env_overrides()
    }
}

fn inherit_auth_defaults(defaults: &toml::Table, file: &mut toml::Table) {
    let Some(auth_type) = file.get("type").and_then(toml::Value::as_str) else {
        return;
    };
    if defaults.get("type").and_then(toml::Value::as_str) != Some(auth_type) {
        return;
    }
    // Keep credentials and adapter options scoped to the same identity.
    let same_identity = match auth_type {
        "external" => file.get("provider") == defaults.get("provider"),
        "oauth2" => ["authorization_endpoint", "token_endpoint", "client_id"]
            .into_iter()
            .all(|key| {
                file.get(key)
                    .is_none_or(|value| Some(value) == defaults.get(key))
            }),
        _ => true,
    };
    if same_identity {
        inherit_table_defaults(defaults, file);
    }
}

fn inherit_table_defaults(defaults: &toml::Table, file: &mut toml::Table) {
    for (key, value) in defaults {
        match file.get_mut(key) {
            Some(toml::Value::Table(table)) => {
                if let Some(default_table) = value.as_table() {
                    inherit_table_defaults(default_table, table);
                }
            }
            Some(_) => {}
            None => {
                file.insert(key.clone(), value.clone());
            }
        }
    }
}

/// Select the runtime config path: explicit override first, then a
/// `config.toml` beside the working directory, then beside the executable.
/// The working directory and executable path are resolved lazily (via the
/// provided closures) so a failure to read either never aborts startup when
/// an earlier candidate already answers.
fn select_runtime_config_path<C, E>(
    explicit: Option<PathBuf>,
    cwd: C,
    executable: E,
) -> Result<Option<PathBuf>, ProxyError>
where
    C: FnOnce() -> std::io::Result<PathBuf>,
    E: FnOnce() -> std::io::Result<PathBuf>,
{
    if explicit.is_some() {
        return Ok(explicit);
    }
    let cwd =
        cwd().map_err(|e| ProxyError::Config(format!("failed to read current directory: {e}")))?;
    let cwd_config = cwd.join("config.toml");
    if cwd_config.is_file() {
        return Ok(Some(cwd_config));
    }
    // A missing executable path only means we skip the beside-binary config
    // candidate and fall back to generation-time defaults; it must not abort.
    let executable_config = executable()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("config.toml")));
    Ok(executable_config.filter(|path| path.is_file()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stateless_config_is_opt_in_and_env_is_validated() {
        assert!(!ProxyConfig::default().http_stateless);
        let config: ProxyConfig =
            toml::from_str("base_url = 'https://example.com'\nhttp_stateless = true").unwrap();
        assert!(config.http_stateless);
        temp_env::with_var("MCP_FACTORY_HTTP_STATELESS", Some("TRUE"), || {
            assert!(
                ProxyConfig::default()
                    .apply_env_overrides()
                    .unwrap()
                    .http_stateless
            );
        });
        temp_env::with_var("MCP_FACTORY_HTTP_STATELESS", Some("false"), || {
            assert!(!config.clone().apply_env_overrides().unwrap().http_stateless);
        });
        temp_env::with_var("MCP_FACTORY_HTTP_STATELESS", Some("maybe"), || {
            assert!(ProxyConfig::default().apply_env_overrides().is_err());
        });
    }
    #[test]
    fn explicit_none_opts_out_of_environment_auth() {
        temp_env::with_var("MCP_FACTORY_BEARER_TOKEN", Some("ambient"), || {
            let automatic: ProxyConfig =
                toml::from_str("base_url = 'https://example.com'").unwrap();
            assert_eq!(automatic.auth, AuthConfig::Auto);
            assert!(matches!(
                automatic.merge_env().unwrap().auth,
                AuthConfig::Bearer { .. }
            ));
            let disabled: ProxyConfig =
                toml::from_str("base_url = 'https://example.com'\n[auth]\ntype = 'none'").unwrap();
            assert_eq!(disabled.merge_env().unwrap().auth, AuthConfig::None);
        });
    }

    #[test]
    fn auth_resolve_secret_from_env() {
        temp_env::with_var("MCP_FACTORY_BEARER_TOKEN", Some("secret"), || {
            let auth = AuthConfig::bearer();
            assert_eq!(auth.resolve_secret(), Some("secret".to_string()));
        });
    }

    #[test]
    fn transport_mode_from_env() {
        temp_env::with_var("MCP_TRANSPORT", Some("http"), || {
            let config = ProxyConfig::from_env().unwrap();
            assert_eq!(config.transport, TransportMode::Http);
        });
    }

    #[test]
    fn timeout_from_env() {
        temp_env::with_var("MCP_FACTORY_TIMEOUT", Some("5"), || {
            let config = ProxyConfig::default().merge_env().unwrap();
            assert_eq!(config.timeout_secs, 5);
        });
        temp_env::with_var("MCP_FACTORY_TIMEOUT", Some("nope"), || {
            assert!(ProxyConfig::default().merge_env().is_err());
        });
    }

    #[test]
    fn media_root_from_env() {
        temp_env::with_var("MCP_FACTORY_MEDIA_ROOT", Some("/tmp/mcp-media"), || {
            let config = ProxyConfig::default().merge_env().unwrap();
            assert_eq!(config.media_root, Some(PathBuf::from("/tmp/mcp-media")));
        });
    }

    #[test]
    fn compact_jsonapi_from_toml_and_env() {
        let config: ProxyConfig =
            toml::from_str("base_url = \"http://x\"\ncompact_jsonapi = true").unwrap();
        assert_eq!(config.compact_jsonapi, Some(true));
        let omitted: ProxyConfig = toml::from_str("base_url = \"http://x\"").unwrap();
        assert_eq!(omitted.compact_jsonapi, None);
        assert_eq!(ProxyConfig::default().compact_jsonapi, None);

        temp_env::with_var("MCP_FACTORY_COMPACT_JSONAPI", Some("0"), || {
            assert_eq!(
                config.clone().merge_env().unwrap().compact_jsonapi,
                Some(false)
            );
        });
        temp_env::with_var("MCP_FACTORY_COMPACT_JSONAPI", Some("TRUE"), || {
            assert_eq!(
                ProxyConfig::default().merge_env().unwrap().compact_jsonapi,
                Some(true)
            );
        });
        temp_env::with_var("MCP_FACTORY_COMPACT_JSONAPI", Some("maybe"), || {
            assert!(ProxyConfig::default().merge_env().is_err());
        });
    }

    #[test]
    fn profiles_from_env_and_profile_enabled() {
        let all = ProxyConfig::default();
        assert!(all.profile_enabled("anything"));

        temp_env::with_var("MCP_FACTORY_PROFILES", Some(" core, assets ,,"), || {
            let config = ProxyConfig::default().merge_env().unwrap();
            assert_eq!(
                config.profiles,
                Some(vec!["core".to_string(), "assets".to_string()])
            );
            assert!(config.profile_enabled("assets"));
            assert!(!config.profile_enabled("signing"));
        });
        temp_env::with_var("MCP_FACTORY_PROFILES", Some(" , "), || {
            assert_eq!(ProxyConfig::default().merge_env().unwrap().profiles, None);
        });

        let everything = ProxyConfig {
            profiles: Some(vec!["all".to_string()]),
            ..ProxyConfig::default()
        };
        assert!(everything.profile_enabled("signing"));
    }

    #[test]
    fn runtime_config_preserves_explicit_core_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config.toml");
        std::fs::write(&config, "transport = 'stdio'\nserver_version = '0.1.0'\n").unwrap();
        let config_path = config.to_str().unwrap();
        let defaults = ProxyConfig {
            base_url: "https://example.test".into(),
            server_name: "generated".into(),
            server_version: "2.0.0".into(),
            transport: TransportMode::Http,
            ..ProxyConfig::default()
        };
        temp_env::with_var("MCP_FACTORY_CONFIG", Some(config_path), || {
            let explicit = ProxyConfig::load_runtime(defaults.clone()).unwrap();
            assert_eq!(explicit.transport, TransportMode::Stdio);
            assert_eq!(explicit.server_version, "0.1.0");
            assert_eq!(explicit.base_url, defaults.base_url);
            assert_eq!(explicit.server_name, defaults.server_name);
            std::fs::write(&config, "").unwrap();
            let omitted = ProxyConfig::load_runtime(defaults.clone()).unwrap();
            assert_eq!(omitted.transport, TransportMode::Http);
            assert_eq!(omitted.server_version, "2.0.0");
        });
    }

    #[test]
    fn runtime_config_keeps_generated_api_key_environment() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("config.toml");
        let defaults = ProxyConfig {
            auth: AuthConfig::ApiKeyQuery {
                param: "generated_key".into(),
                env_var: "CUSTOM_GENERATED_KEY_ENV".into(),
            },
            ..ProxyConfig::default()
        };
        temp_env::with_var("MCP_FACTORY_CONFIG", config.to_str(), || {
            std::fs::write(&config, "[auth]\ntype = 'api_key_query'\nparam = 'key'\n").unwrap();
            let loaded = ProxyConfig::load_runtime(defaults.clone()).unwrap();
            assert_eq!(
                loaded.auth,
                AuthConfig::ApiKeyQuery {
                    param: "key".into(),
                    env_var: "CUSTOM_GENERATED_KEY_ENV".into(),
                }
            );
            std::fs::write(&config, "[auth]\ntype = 'none'\n").unwrap();
            assert_eq!(
                ProxyConfig::load_runtime(defaults).unwrap().auth,
                AuthConfig::None
            );
        });
    }

    #[test]
    fn external_auth_options_inherit_only_for_the_same_provider() {
        let defaults: toml::Table = toml::from_str(
            "type = 'external'\nprovider = 'adapter'\n[options]\nkey_env = 'GENERATED_KEY_ENV'\n[options.nested]\nkeep = true\nreplace = 'old'\n",
        )
        .unwrap();
        let partial =
            "type = 'external'\nprovider = 'adapter'\n[options.nested]\nreplace = 'new'\n";
        let mut same: toml::Table = toml::from_str(partial).unwrap();
        inherit_auth_defaults(&defaults, &mut same);
        let AuthConfig::External { options, .. } = same.try_into().unwrap() else {
            panic!("expected external authentication");
        };
        assert_eq!(options["key_env"], "GENERATED_KEY_ENV");
        assert_eq!(
            options["nested"],
            serde_json::json!({"keep": true, "replace": "new"})
        );

        let mut different: toml::Table =
            toml::from_str("type = 'external'\nprovider = 'other'").unwrap();
        inherit_auth_defaults(&defaults, &mut different);
        assert!(different.get("options").is_none());
    }

    #[test]
    fn oauth_defaults_are_scoped_to_the_same_client_and_endpoints() {
        let defaults: toml::Table = toml::from_str(
            "type = 'oauth2'\nclient_id = 'client'\ntoken_endpoint = 'https://example.test/token'\nclient_secret_env = 'GENERATED_SECRET_ENV'\n",
        )
        .unwrap();
        let mut same: toml::Table =
            toml::from_str("type = 'oauth2'\nclient_id = 'client'").unwrap();
        inherit_auth_defaults(&defaults, &mut same);
        assert_eq!(
            same["client_secret_env"].as_str(),
            Some("GENERATED_SECRET_ENV")
        );

        let mut different: toml::Table =
            toml::from_str("type = 'oauth2'\ntoken_endpoint = 'https://other.test/token'").unwrap();
        inherit_auth_defaults(&defaults, &mut different);
        assert!(different.get("client_secret_env").is_none());
    }

    #[test]
    fn runtime_config_path_precedence() {
        let dir = tempfile::tempdir().unwrap();
        let cwd = dir.path().join("cwd");
        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&cwd).unwrap();
        std::fs::create_dir_all(&bin).unwrap();
        let cwd_config = cwd.join("config.toml");
        let executable_config = bin.join("config.toml");
        std::fs::write(&cwd_config, "cwd").unwrap();
        std::fs::write(&executable_config, "bin").unwrap();
        let executable = bin.join("server");

        let cwd_provider = || Ok(cwd.clone());
        let exe_provider = || Ok(executable.clone());
        assert_eq!(
            select_runtime_config_path(None, cwd_provider, exe_provider).unwrap(),
            Some(cwd_config.clone())
        );
        let explicit = dir.path().join("explicit.toml");
        assert_eq!(
            select_runtime_config_path(Some(explicit.clone()), cwd_provider, exe_provider).unwrap(),
            Some(explicit)
        );
        std::fs::remove_file(cwd_config).unwrap();
        assert_eq!(
            select_runtime_config_path(None, cwd_provider, exe_provider).unwrap(),
            Some(executable_config)
        );
    }

    #[test]
    fn oauth_config_deserializes() {
        let toml_str = r#"
            type = "oauth2"
            authorization_endpoint = "https://auth.example.com/authorize"
            token_endpoint = "https://auth.example.com/token"
            client_id = "cid"
            scopes = ["read"]
        "#;
        let auth: AuthConfig = toml::from_str(toml_str).unwrap();
        assert!(matches!(auth, AuthConfig::OAuth2 { .. }));
    }

    #[test]
    fn external_auth_config_is_provider_agnostic() {
        let auth: AuthConfig =
            toml::from_str("type = 'external'\nprovider = 'example'\n[options]\nregion = 'local'")
                .unwrap();
        assert!(
            matches!(auth, AuthConfig::External { provider, options } if provider == "example" && options["region"] == "local")
        );
    }
}

#[cfg(test)]
mod temp_env {
    use std::env;
    use std::sync::Mutex;

    // Env is process-global and tests run in parallel; serialize every mutation
    // so one test's override never leaks into another's `merge_env`.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    pub fn with_var<F: FnOnce()>(key: &str, value: Option<&str>, f: F) {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let previous = env::var(key).ok();
        match value {
            Some(v) => env::set_var(key, v),
            None => env::remove_var(key),
        }
        f();
        match previous {
            Some(v) => env::set_var(key, v),
            None => env::remove_var(key),
        }
    }
}
