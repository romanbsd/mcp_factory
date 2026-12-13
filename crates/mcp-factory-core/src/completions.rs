//! Provider-neutral argument completion (`completion/complete`).

use std::collections::HashMap;

use async_trait::async_trait;

use crate::error::ProxyError;

/// What the client is asking to complete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompletionReference {
    Prompt { name: String },
    ResourceTemplate { uri: String },
}

/// One completion request. `value` is the partial input the user has typed.
#[derive(Debug, Clone, PartialEq)]
pub struct CompletionRequest {
    pub reference: CompletionReference,
    pub argument: String,
    pub value: String,
    /// Arguments the client already resolved for this request, if any.
    pub context: HashMap<String, String>,
}

/// Answer completion requests from one source. Values are returned in the order
/// they should appear in a picker. The server drops duplicates and empty
/// strings and caps the result at the protocol maximum, reporting the cap
/// through `total`/`has_more`.
#[async_trait]
pub trait CompletionProvider: Send + Sync {
    async fn complete(&self, request: &CompletionRequest) -> Result<Vec<String>, ProxyError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    #[async_trait]
    impl CompletionProvider for Echo {
        async fn complete(&self, request: &CompletionRequest) -> Result<Vec<String>, ProxyError> {
            Ok(vec![request.value.clone()])
        }
    }

    #[tokio::test]
    async fn provider_receives_the_partial_value() {
        let request = CompletionRequest {
            reference: CompletionReference::Prompt { name: "p".into() },
            argument: "note_id".into(),
            value: "abc".into(),
            context: HashMap::new(),
        };
        assert_eq!(Echo.complete(&request).await.unwrap(), vec!["abc"]);
    }
}
