//! Provider-neutral argument completion (`completion/complete`).

use async_trait::async_trait;
use rmcp::model::CompleteRequestParams;

use crate::error::ProxyError;

/// Answer completion requests from one source. Values are returned in the order
/// they should appear in a picker. The server drops duplicates and empty
/// strings and caps the result at the protocol maximum, reporting the cap
/// through `total`/`has_more`.
#[async_trait]
pub trait CompletionProvider: Send + Sync {
    async fn complete(&self, request: &CompleteRequestParams) -> Result<Vec<String>, ProxyError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;

    #[async_trait]
    impl CompletionProvider for Echo {
        async fn complete(
            &self,
            request: &CompleteRequestParams,
        ) -> Result<Vec<String>, ProxyError> {
            Ok(vec![request.argument.value.clone()])
        }
    }

    #[tokio::test]
    async fn provider_receives_the_partial_value() {
        let request = CompleteRequestParams::new(
            crate::Reference::for_prompt("p"),
            crate::ArgumentInfo::new("note_id", "abc"),
        );
        assert_eq!(Echo.complete(&request).await.unwrap(), vec!["abc"]);
    }
}
