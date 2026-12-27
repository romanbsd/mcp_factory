use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

use crate::auth::AuthProvider;
use crate::error::ProxyError;
use crate::tools::{ExecutionKind, ToolResult, ToolSpec};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphQLOperation {
    pub document: String,
    pub variable_bindings: Vec<String>,
}

#[derive(Clone)]
pub struct GraphQLProxyExecutor {
    client: reqwest::Client,
    base_url: String,
    auth: Arc<dyn AuthProvider>,
    max_response_bytes: u64,
}

impl GraphQLProxyExecutor {
    pub fn new(client: reqwest::Client, base_url: String, auth: Arc<dyn AuthProvider>) -> Self {
        Self {
            client,
            base_url,
            auth,
            max_response_bytes: crate::rest::MAX_RESPONSE_BYTES,
        }
    }

    #[cfg(test)]
    fn new_with_response_limit(
        client: reqwest::Client,
        base_url: String,
        auth: Arc<dyn AuthProvider>,
        max_response_bytes: u64,
    ) -> Self {
        Self {
            client,
            base_url,
            auth,
            max_response_bytes,
        }
    }

    pub async fn execute(&self, tool: &ToolSpec, args: Value) -> Result<ToolResult, ProxyError> {
        let ExecutionKind::GraphQL(operation) = &tool.execution else {
            return Err(ProxyError::Other("expected GraphQL execution".to_string()));
        };
        self.execute_operation(operation, args).await
    }

    /// Execute a GraphQL operation independently of MCP tool metadata.
    pub async fn execute_operation(
        &self,
        operation: &GraphQLOperation,
        args: Value,
    ) -> Result<ToolResult, ProxyError> {
        self.execute_with_auth(operation, &args, self.auth.as_ref())
            .await
    }

    pub(crate) async fn execute_with_auth(
        &self,
        operation: &GraphQLOperation,
        args: &Value,
        auth: &dyn AuthProvider,
    ) -> Result<ToolResult, ProxyError> {
        let payload = GraphQLRequest {
            query: &operation.document,
            variables: variables_for(operation, args),
        };
        let request = self.client.post(&self.base_url).json(&payload);
        let request = auth.apply_request_auth(request).await?;

        let response = request.send().await?;
        let status = response.status();
        let text =
            crate::rest::read_limited_text_with_limit(response, self.max_response_bytes).await?;
        if !status.is_success() {
            return Err(ProxyError::Other(format!(
                "upstream returned {status}: {text}"
            )));
        }
        parse_graphql_response(&text)
    }
}

#[derive(Serialize)]
struct GraphQLRequest<'a> {
    query: &'a str,
    variables: BTreeMap<&'a str, &'a Value>,
}

// Bind only declared variables. Borrow nested values all the way to reqwest
// and collapse repeated bindings to one key in the outgoing object.
fn variables_for<'a>(
    operation: &'a GraphQLOperation,
    args: &'a Value,
) -> BTreeMap<&'a str, &'a Value> {
    operation
        .variable_bindings
        .iter()
        .filter_map(|name| args.get(name).map(|value| (name.as_str(), value)))
        .collect()
}

pub fn build_variables(operation: &GraphQLOperation, args: &Value) -> Result<Value, ProxyError> {
    serde_json::to_value(variables_for(operation, args))
        .map_err(|error| ProxyError::Other(error.to_string()))
}

pub fn format_graphql_response(text: &str) -> Result<String, ProxyError> {
    parse_graphql_response(text).map(ToolResult::into_text)
}

fn parse_graphql_response(text: &str) -> Result<ToolResult, ProxyError> {
    #[derive(Serialize)]
    struct PartialResponse<'a> {
        data: &'a Value,
        errors: &'a Value,
    }

    let mut parsed: Value = serde_json::from_str(text)
        .map_err(|e| ProxyError::Other(format!("invalid GraphQL JSON response: {e}")))?;
    let data = parsed
        .as_object_mut()
        .and_then(|object| object.remove("data"))
        .filter(|data| !data.is_null());

    // GraphQL allows partial success: `data` and `errors` can both be present.
    let errors = parsed
        .get("errors")
        .filter(|e| e.as_array().is_some_and(|arr| !arr.is_empty()));
    let formatted = match (data.as_ref(), errors) {
        // Keep field errors visible in the text while exposing the available data.
        (Some(data), Some(errors)) => {
            serde_json::to_string_pretty(&PartialResponse { data, errors })
        }
        (Some(data), None) => serde_json::to_string_pretty(data),
        (None, Some(errors)) => return Err(ProxyError::Other(format!("GraphQL errors: {errors}"))),
        (None, None) => return Ok(ToolResult::text(text)),
    }
    .map_err(|e| ProxyError::Other(format!("could not format GraphQL response: {e}")))?;

    Ok(ToolResult::text(formatted).with_structured(data))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::auth_provider_from_config;
    use crate::config::AuthConfig;
    use serde_json::json;
    use wiremock::matchers::{body_json, method};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn builds_variables_from_args() {
        let op = GraphQLOperation {
            document: "query($id: ID!) { user(id: $id) { name } }".to_string(),
            variable_bindings: vec!["id".to_string()],
        };
        let vars = build_variables(&op, &json!({"id": "1", "ignored": true})).unwrap();
        assert_eq!(vars, json!({"id": "1"}));
    }

    #[test]
    fn request_borrows_nested_variables_and_preserves_explicit_nulls() {
        let op = GraphQLOperation {
            document: "mutation Save { save }".into(),
            variable_bindings: vec![
                "filter".into(),
                "absent".into(),
                "filter".into(),
                "cursor".into(),
            ],
        };
        let args = json!({"filter": {"items": [1,2]}, "cursor": null, "extra": 1});
        let variables = variables_for(&op, &args);
        assert!(std::ptr::eq(variables["filter"], &args["filter"]));
        let payload = GraphQLRequest {
            query: &op.document,
            variables,
        };
        assert_eq!(
            serde_json::to_value(payload).unwrap(),
            json!({
                "query": op.document, "variables": {"filter": {"items": [1,2]}, "cursor": null}
            })
        );
    }

    #[test]
    fn formats_successful_graphql_response() {
        let text = r#"{"data":{"user":{"name":"alice"}}}"#;
        let formatted = format_graphql_response(text).unwrap();
        assert!(formatted.contains("alice"));
    }

    #[test]
    fn surfaces_graphql_errors() {
        let text = r#"{"errors":[{"message":"not found"}]}"#;
        assert!(format_graphql_response(text).is_err());
    }

    #[test]
    fn null_data_with_errors_is_error() {
        let text = r#"{"data":null,"errors":[{"message":"boom"}]}"#;
        assert!(format_graphql_response(text).is_err());
    }

    #[test]
    fn partial_data_with_errors_is_returned() {
        // data present alongside field-level errors must not be discarded, and
        // the errors stay visible so the caller knows it is partial.
        let text = r#"{"data":{"user":{"name":"alice"}},"errors":[{"message":"nickname failed"}]}"#;
        let formatted = format_graphql_response(text).unwrap();
        assert!(formatted.contains("alice"));
        assert!(formatted.contains("nickname failed"));
    }

    #[tokio::test]
    async fn execute_operation_returns_partial_data_and_errors() {
        let mock_server = MockServer::start().await;
        let document = "query ($id: ID!) { user(id: $id) { name nickname } }";
        let data = json!({"user": {"name": "alice", "nickname": null}});
        let response = json!({
            "data": data,
            "errors": [{"message": "nickname failed"}],
        });
        Mock::given(method("POST"))
            .and(body_json(
                json!({"query": document, "variables": {"id": "1"}}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(&response))
            .expect(1)
            .mount(&mock_server)
            .await;

        let client = reqwest::Client::new();
        let auth = auth_provider_from_config(&AuthConfig::None, client.clone(), false).unwrap();
        let executor = GraphQLProxyExecutor::new(client, mock_server.uri(), auth);
        let operation = GraphQLOperation {
            document: document.into(),
            variable_bindings: vec!["id".into()],
        };

        let result = executor
            .execute_operation(&operation, json!({"id": "1", "ignored": true}))
            .await
            .unwrap();
        assert_eq!(result.structured, Some(data));
        assert_eq!(
            serde_json::from_str::<Value>(&result.into_text()).unwrap(),
            response
        );
    }

    #[tokio::test]
    async fn execute_rejects_oversized_graphql_response() {
        let mock_server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_string("{\"data\":\"too-large\"}"))
            .mount(&mock_server)
            .await;

        let auth =
            auth_provider_from_config(&AuthConfig::None, reqwest::Client::new(), false).unwrap();
        let executor = GraphQLProxyExecutor::new_with_response_limit(
            reqwest::Client::new(),
            mock_server.uri(),
            auth,
            10,
        );
        let tool = ToolSpec {
            name: "query".to_string(),
            description: "query".to_string(),
            input_schema: json!({"type": "object", "properties": {}}),
            execution: ExecutionKind::GraphQL(GraphQLOperation {
                document: "query { value }".to_string(),
                variable_bindings: vec![],
            }),
            hints: Default::default(),
        };

        let err = executor.execute(&tool, json!({})).await.unwrap_err();
        assert!(err.to_string().contains("upstream response too large"));
    }
}
