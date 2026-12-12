//! Handwritten prompt providers.
//!
//! This is the provider-neutral prompt surface: a spec describes the prompt and
//! its arguments, and a handler renders messages for one invocation. Nothing
//! here knows about any particular API.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
pub use rmcp::model::PromptMessage;
use rmcp::model::{Prompt, PromptArgument, Role};
use serde_json::Value;

use crate::error::ProxyError;

/// One declared prompt argument.
#[derive(Debug, Clone, Default)]
pub struct PromptArgumentSpec {
    pub name: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub required: bool,
}

impl PromptArgumentSpec {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn required(mut self) -> Self {
        self.required = true;
        self
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Render one prompt invocation. Arguments arrive as the client sent them.
#[async_trait]
pub trait PromptHandler: Send + Sync {
    async fn render(&self, arguments: Value) -> Result<Vec<PromptMessage>, ProxyError>;
}

/// Metadata and implementation for one prompt.
#[derive(Clone)]
pub struct PromptSpec {
    pub name: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub arguments: Vec<PromptArgumentSpec>,
    pub handler: Arc<dyn PromptHandler>,
}

impl PromptSpec {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        handler: Arc<dyn PromptHandler>,
    ) -> Self {
        Self {
            name: name.into(),
            title: None,
            description: Some(description.into()),
            arguments: Vec::new(),
            handler,
        }
    }

    pub fn with_arguments(mut self, arguments: Vec<PromptArgumentSpec>) -> Self {
        self.arguments = arguments;
        self
    }

    pub fn with_title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
}

/// Build one user-visible text message. Handlers may return any
/// `PromptMessage`, including embedded resources.
pub fn user_message(text: impl Into<String>) -> PromptMessage {
    PromptMessage::new_text(Role::User, text)
}

#[derive(Default)]
pub(crate) struct PromptRegistry {
    prompts: HashMap<String, PromptSpec>,
}

impl PromptRegistry {
    pub(crate) fn register_many(
        &mut self,
        prompts: impl IntoIterator<Item = PromptSpec>,
    ) -> Result<(), ProxyError> {
        for prompt in prompts {
            if prompt.name.trim().is_empty() {
                return Err(ProxyError::Config("prompt name must not be blank".into()));
            }
            if self.prompts.contains_key(&prompt.name) {
                return Err(ProxyError::Config(format!(
                    "duplicate prompt name: {}",
                    prompt.name
                )));
            }
            if prompt
                .arguments
                .iter()
                .any(|argument| argument.name.trim().is_empty())
            {
                return Err(ProxyError::Config(format!(
                    "prompt {} declares an empty argument name",
                    prompt.name
                )));
            }
            let mut names = std::collections::HashSet::new();
            if let Some(duplicate) = prompt
                .arguments
                .iter()
                .map(|argument| argument.name.as_str())
                .find(|name| !names.insert(*name))
            {
                return Err(ProxyError::Config(format!(
                    "prompt {} declares argument {duplicate:?} more than once",
                    prompt.name
                )));
            }
            self.prompts.insert(prompt.name.clone(), prompt);
        }
        Ok(())
    }

    pub(crate) fn metadata(&self) -> Vec<Prompt> {
        let mut prompts: Vec<Prompt> = self
            .prompts
            .values()
            .map(|spec| {
                let arguments = spec.arguments.iter().map(|argument| {
                    let mut entry = PromptArgument::new(argument.name.clone());
                    if let Some(title) = &argument.title {
                        entry = entry.with_title(title.clone());
                    }
                    if let Some(description) = &argument.description {
                        entry = entry.with_description(description.clone());
                    }
                    entry.with_required(argument.required)
                });
                let mut prompt = Prompt::new(
                    spec.name.clone(),
                    spec.description.clone(),
                    Some(arguments.collect()),
                );
                if let Some(title) = &spec.title {
                    prompt = prompt.with_title(title.clone());
                }
                prompt
            })
            .collect();
        prompts.sort_by(|left, right| left.name.cmp(&right.name));
        prompts
    }

    pub(crate) fn get(&self, name: &str) -> Option<&PromptSpec> {
        self.prompts.get(name)
    }

    pub(crate) fn len(&self) -> usize {
        self.prompts.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.prompts.is_empty()
    }

    /// Resolve a prompt and check its arguments in one step.
    pub(crate) fn resolve<'a>(
        &'a self,
        name: &str,
        arguments: &Value,
    ) -> Result<&'a PromptSpec, ProxyError> {
        let Some(spec) = self.get(name) else {
            return Err(ProxyError::Validation(format!("prompt not found: {name}")));
        };
        let object = arguments.as_object();
        for argument in &spec.arguments {
            if !argument.required {
                continue;
            }
            let present = object
                .and_then(|object| object.get(&argument.name))
                .map(|value| match value {
                    Value::Null => false,
                    Value::String(text) => !text.trim().is_empty(),
                    _ => true,
                })
                .unwrap_or(false);
            if !present {
                return Err(ProxyError::Validation(format!(
                    "prompt {name} requires argument {:?}",
                    argument.name
                )));
            }
        }
        if let Some(object) = object {
            for key in object.keys() {
                if !spec.arguments.iter().any(|argument| &argument.name == key) {
                    return Err(ProxyError::Validation(format!(
                        "prompt {name} has no argument {key:?}"
                    )));
                }
            }
        }
        Ok(spec)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    #[async_trait]
    impl PromptHandler for Echo {
        async fn render(&self, arguments: Value) -> Result<Vec<PromptMessage>, ProxyError> {
            Ok(vec![user_message(format!("echo {arguments}"))])
        }
    }

    fn spec() -> PromptSpec {
        PromptSpec::new("echo", "Echo input", Arc::new(Echo))
            .with_arguments(vec![PromptArgumentSpec::new("text").required()])
    }

    #[test]
    fn required_arguments_are_enforced() {
        let mut registry = PromptRegistry::default();
        registry.register_many([spec()]).unwrap();
        assert!(registry.resolve("echo", &serde_json::json!({})).is_err());
        assert!(registry
            .resolve("echo", &serde_json::json!({"text": "hi"}))
            .is_ok());
        assert!(registry
            .resolve("echo", &serde_json::json!({"text": "hi", "other": 1}))
            .is_err());
        assert!(registry.resolve("missing", &serde_json::json!({})).is_err());
    }

    #[test]
    fn blank_prompt_names_are_rejected() {
        let mut registry = PromptRegistry::default();
        let mut prompt = spec();
        prompt.name = "  ".into();
        assert!(registry.register_many([prompt]).is_err());
    }

    #[test]
    fn duplicate_prompt_names_are_rejected() {
        let mut registry = PromptRegistry::default();
        registry.register_many([spec()]).unwrap();
        assert!(registry.register_many([spec()]).is_err());
    }
}
