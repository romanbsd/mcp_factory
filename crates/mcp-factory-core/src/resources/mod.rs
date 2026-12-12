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

/// Handle a provider can keep to announce resource changes.
#[derive(Clone)]
pub struct ResourceNotifier {
    peer: Peer<RoleServer>,
}

impl ResourceNotifier {
    pub(crate) fn new(peer: Peer<RoleServer>) -> Self {
        Self { peer }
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
    /// can push updates for that URI.
    ///
    /// `unsubscribe` currently receives only the URI: the runtime does not expose
    /// a stable session identity, so a multi-client deployment must keep its own
    /// per-session bookkeeping if two clients may subscribe to the same URI.
    async fn subscribe(&self, uri: &str, notifier: ResourceNotifier) -> Result<(), ProxyError> {
        let _ = (uri, notifier);
        Err(ProxyError::Validation(
            "this provider does not support resource subscriptions".into(),
        ))
    }

    /// Stop delivering updates for `uri`. See [`ResourceProvider::subscribe`]
    /// for the session-identity limitation.
    async fn unsubscribe(&self, uri: &str) -> Result<(), ProxyError> {
        let _ = uri;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
