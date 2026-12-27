//! Handwritten prompt providers.
//!
//! This is the provider-neutral prompt surface: a spec describes the prompt and
//! its arguments, and a handler renders messages for one invocation. Nothing
//! here knows about any particular API.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use async_trait::async_trait;
pub use rmcp::model::PromptMessage;
use rmcp::model::{Prompt, Role};
use serde_json::Value;

use crate::error::ProxyError;

/// Render one prompt invocation. Arguments arrive as the client sent them.
#[async_trait]
pub trait PromptHandler: Send + Sync {
    async fn render(&self, arguments: Value) -> Result<Vec<PromptMessage>, ProxyError>;
}

/// Pair rmcp prompt metadata with its runtime handler.
#[derive(Clone)]
pub struct PromptSpec {
    pub prompt: Prompt,
    pub handler: Arc<dyn PromptHandler>,
}

impl PromptSpec {
    pub fn new(prompt: Prompt, handler: Arc<dyn PromptHandler>) -> Self {
        Self { prompt, handler }
    }
}

/// Build one user-visible text message. Handlers may return any
/// `PromptMessage`, including embedded resources.
pub fn user_message(text: impl Into<String>) -> PromptMessage {
    PromptMessage::new_text(Role::User, text)
}

#[derive(Default)]
pub(crate) struct PromptRegistry {
    prompts: BTreeMap<String, PromptSpec>,
}

impl PromptRegistry {
    pub(crate) fn register_many(
        &mut self,
        prompts: impl IntoIterator<Item = PromptSpec>,
    ) -> Result<(), ProxyError> {
        for spec in prompts {
            let prompt = &spec.prompt;
            if prompt.name.trim().is_empty() {
                return Err(ProxyError::Config("prompt name must not be blank".into()));
            }
            if self.prompts.contains_key(&prompt.name) {
                return Err(ProxyError::Config(format!(
                    "duplicate prompt name: {}",
                    prompt.name
                )));
            }
            let mut names = HashSet::new();
            for argument in prompt.arguments.as_deref().unwrap_or_default() {
                if argument.name.trim().is_empty() {
                    return Err(ProxyError::Config(format!(
                        "prompt {} declares an empty argument name",
                        prompt.name
                    )));
                }
                if !names.insert(&argument.name) {
                    return Err(ProxyError::Config(format!(
                        "prompt {} declares argument {:?} more than once",
                        prompt.name, argument.name
                    )));
                }
            }
            self.prompts.insert(prompt.name.clone(), spec);
        }
        Ok(())
    }

    pub(crate) fn metadata(&self) -> Vec<Prompt> {
        self.prompts
            .values()
            .map(|spec| spec.prompt.clone())
            .collect()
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
        let declared = spec.prompt.arguments.as_deref().unwrap_or_default();
        for argument in declared {
            if !argument.required.unwrap_or(false) {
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
                if !declared.iter().any(|argument| &argument.name == key) {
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
    use crate::PromptArgument;

    struct Echo;

    #[async_trait]
    impl PromptHandler for Echo {
        async fn render(&self, arguments: Value) -> Result<Vec<PromptMessage>, ProxyError> {
            Ok(vec![user_message(format!("echo {arguments}"))])
        }
    }

    fn spec() -> PromptSpec {
        PromptSpec::new(
            Prompt::new(
                "echo",
                Some("Echo input"),
                Some(vec![PromptArgument::new("text").with_required(true)]),
            ),
            Arc::new(Echo),
        )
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
        prompt.prompt.name = "  ".into();
        assert!(registry.register_many([prompt]).is_err());
    }

    #[test]
    fn invalid_argument_declarations_are_rejected() {
        for name in [" ", "text"] {
            let mut prompt = spec();
            prompt
                .prompt
                .arguments
                .as_mut()
                .unwrap()
                .push(PromptArgument::new(name));
            assert!(PromptRegistry::default().register_many([prompt]).is_err());
        }
    }

    #[test]
    fn duplicate_prompt_names_are_rejected() {
        let mut registry = PromptRegistry::default();
        registry.register_many([spec()]).unwrap();
        assert!(registry.register_many([spec()]).is_err());
    }
}
