use std::collections::HashMap;

use async_trait::async_trait;
use rmcp::service::{Peer, RoleServer};
use serde::{Deserialize, Serialize};

use crate::error::ProxyError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceSpec {
    pub uri: String,
    pub name: String,
    pub description: String,
    pub mime_type: String,
    pub content: &'static str,
}

#[derive(Debug, Default)]
pub struct ResourceRegistry {
    resources: HashMap<String, ResourceSpec>,
}

impl ResourceRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, resource: ResourceSpec) -> Result<(), ProxyError> {
        if self.resources.contains_key(&resource.uri) {
            return Err(ProxyError::Other(format!(
                "duplicate resource uri: {}",
                resource.uri
            )));
        }
        self.resources.insert(resource.uri.clone(), resource);
        Ok(())
    }

    pub fn register_many(
        &mut self,
        resources: impl IntoIterator<Item = ResourceSpec>,
    ) -> Result<(), ProxyError> {
        for resource in resources {
            self.register(resource)?;
        }
        Ok(())
    }

    pub fn get(&self, uri: &str) -> Option<&ResourceSpec> {
        self.resources.get(uri)
    }

    pub fn iter(&self) -> impl Iterator<Item = &ResourceSpec> {
        self.resources.values()
    }
}

// --------------------------------------------------------------------------- //
// dynamic providers
// --------------------------------------------------------------------------- //

/// One concrete resource the provider can serve right now.
#[derive(Debug, Clone)]
pub struct ResourceEntry {
    pub uri: String,
    pub name: String,
    pub description: String,
    pub mime_type: String,
}

/// An RFC 6570 template for a family of resource URIs.
#[derive(Debug, Clone)]
pub struct ResourceTemplateEntry {
    pub uri_template: String,
    pub name: String,
    pub title: Option<String>,
    pub description: String,
    pub mime_type: String,
}

/// Resource payload returned by a provider.
pub enum ResourceBody {
    Text(String),
    Blob(Vec<u8>),
}

pub struct ResourcePayload {
    pub body: ResourceBody,
    pub mime_type: String,
}

impl ResourcePayload {
    pub fn text(text: impl Into<String>, mime_type: impl Into<String>) -> Self {
        Self {
            body: ResourceBody::Text(text.into()),
            mime_type: mime_type.into(),
        }
    }
}

/// Stable identity for one MCP session.
///
/// HTTP transports expose `Mcp-Session-Id`; stdio has a single session, which
/// is represented by [`SessionId::stdio`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(String);

impl SessionId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn stdio() -> Self {
        Self("stdio".into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Ownership scope for a task.
    ///
    /// The `Mcp-Session-Id` header identifies the client that created the task.
    /// Stateless HTTP has none, so tasks are refused there instead of letting
    /// every client share one ownership bucket: a task result can carry
    /// arbitrary tool output, and a foreign client must not be able to read or
    /// cancel it. Stdio has exactly one session.
    pub fn for_task_scope(
        parts: Option<&axum::http::request::Parts>,
        stateless_http: bool,
    ) -> Result<Self, ProxyError> {
        match parts {
            // The header is client-supplied and a stateless server never issued
            // it, so accepting it would let a caller pick another session's
            // owner (e.g. "stdio").
            Some(_) if stateless_http => Err(ProxyError::Validation(
                "tasks are unavailable on stateless HTTP".into(),
            )),
            Some(parts) => parts
                .headers
                .get("mcp-session-id")
                .and_then(|value| value.to_str().ok())
                .filter(|value| !value.trim().is_empty())
                .map(Self::new)
                .ok_or_else(|| {
                    ProxyError::Validation("task-augmented calls require an Mcp-Session-Id".into())
                }),
            None => Ok(Self::stdio()),
        }
    }

    /// Identity to use for a subscription request.
    ///
    /// Any HTTP request carries `http::request::Parts`, so the presence of
    /// parts means "HTTP": a subscription then requires an `Mcp-Session-Id`.
    /// Stateless HTTP (and a session-mode client that never initialized) gets a
    /// clear error instead of silently sharing the stdio bucket. Transports
    /// without parts (stdio) have exactly one session.
    pub fn for_subscription(
        parts: Option<&axum::http::request::Parts>,
    ) -> Result<Self, ProxyError> {
        match parts {
            Some(parts) => parts
                .headers
                .get("mcp-session-id")
                .and_then(|value| value.to_str().ok())
                .filter(|value| !value.trim().is_empty())
                .map(Self::new)
                .ok_or_else(|| {
                    ProxyError::Validation(
                        "resource subscriptions require an Mcp-Session-Id".into(),
                    )
                }),
            None => Ok(Self::stdio()),
        }
    }
}

/// Handle a provider can keep to announce resource changes for one session.
#[derive(Clone)]
pub struct ResourceNotifier {
    peer: Peer<RoleServer>,
    session: SessionId,
}

impl ResourceNotifier {
    pub(crate) fn new(peer: Peer<RoleServer>, session: SessionId) -> Self {
        Self { peer, session }
    }

    pub fn session(&self) -> &SessionId {
        &self.session
    }

    pub async fn updated(&self, uri: impl Into<String>) -> Result<(), ProxyError> {
        self.peer
            .notify_resource_updated(rmcp::model::ResourceUpdatedNotificationParam::new(uri))
            .await
            .map_err(|error| {
                ProxyError::Transport(format!("resource update notification: {error}"))
            })
    }

    pub async fn list_changed(&self) -> Result<(), ProxyError> {
        self.peer
            .notify_resource_list_changed()
            .await
            .map_err(|error| ProxyError::Transport(format!("resource list notification: {error}")))
    }
}

/// Provider-neutral dynamic resource surface.
#[async_trait]
pub trait ResourceProvider: Send + Sync {
    fn resources(&self) -> Vec<ResourceEntry> {
        Vec::new()
    }

    fn templates(&self) -> Vec<ResourceTemplateEntry> {
        Vec::new()
    }

    async fn read(&self, uri: &str) -> Result<Option<ResourcePayload>, ProxyError>;

    /// Called once when the MCP session initializes, with a notifier bound to
    /// that session. Providers that need to announce list changes without a
    /// subscription should keep it.
    async fn initialized(&self, _notifier: ResourceNotifier) {}

    /// Whether this provider implements [`ResourceProvider::subscribe`].
    ///
    /// The server advertises `resources.subscribe` only when this is true, so a
    /// provider that serves dynamic reads does not have to implement
    /// subscriptions. Override both together: advertising the capability while
    /// leaving the default `subscribe` makes every subscription attempt fail.
    fn supports_subscriptions(&self) -> bool {
        false
    }

    /// Called once per client subscription. A provider that stores the notifier
    /// can push updates for that URI in that session.
    async fn subscribe(
        &self,
        session: &SessionId,
        uri: &str,
        notifier: ResourceNotifier,
    ) -> Result<(), ProxyError> {
        let _ = (session, uri, notifier);
        Err(ProxyError::Validation(
            "this provider does not support resource subscriptions".into(),
        ))
    }

    /// Stop delivering updates for `uri` in `session`, leaving other sessions'
    /// subscriptions intact.
    async fn unsubscribe(&self, session: &SessionId, uri: &str) -> Result<(), ProxyError> {
        let _ = (session, uri);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasks_need_a_stateful_session_on_http() {
        let (parts, _) = axum::http::Request::builder()
            .header("mcp-session-id", "stdio")
            .body(())
            .unwrap()
            .into_parts();
        assert!(SessionId::for_task_scope(Some(&parts), true).is_err());
        assert_eq!(
            SessionId::for_task_scope(Some(&parts), false)
                .unwrap()
                .as_str(),
            "stdio"
        );
        assert_eq!(
            SessionId::for_task_scope(None, false).unwrap().as_str(),
            "stdio"
        );
    }

    #[test]
    fn subscriptions_need_a_session_on_http() {
        let (with_header, _) = axum::http::Request::builder()
            .header("mcp-session-id", "abc")
            .body(())
            .unwrap()
            .into_parts();
        assert_eq!(
            SessionId::for_subscription(Some(&with_header))
                .unwrap()
                .as_str(),
            "abc"
        );

        // Stateless HTTP: parts exist, the session header does not.
        let (without_header, _) = axum::http::Request::builder()
            .body(())
            .unwrap()
            .into_parts();
        assert!(SessionId::for_subscription(Some(&without_header)).is_err());

        // stdio has no parts and one implicit session.
        assert_eq!(SessionId::for_subscription(None).unwrap().as_str(), "stdio");
    }

    #[test]
    fn reads_registered_resource() {
        let mut registry = ResourceRegistry::new();
        registry
            .register(ResourceSpec {
                uri: "schema://openapi".to_string(),
                name: "openapi".to_string(),
                description: "schema".to_string(),
                mime_type: "application/yaml".to_string(),
                content: "openapi: 3.0.0",
            })
            .unwrap();
        assert_eq!(
            registry.get("schema://openapi").unwrap().content,
            "openapi: 3.0.0"
        );
    }
}
