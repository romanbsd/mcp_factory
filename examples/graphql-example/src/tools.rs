use mcp_factory_core::ExecutionKind;
use mcp_factory_core::GraphQLOperation;
use mcp_factory_core::ToolHints;
use mcp_factory_core::ToolSpec;
#[allow(dead_code)]
pub fn build_tools() -> Vec<ToolSpec> {
    operation_catalog().iter().map(|operation| (operation.build)()).collect()
}

/// All generated capabilities; creating this catalog does not parse any schema.
pub fn operation_catalog() -> &'static [mcp_factory_core::OperationDescriptor] {
    &[
        mcp_factory_core::OperationDescriptor { name: "user", build: build_operation_0 },
        mcp_factory_core::OperationDescriptor { name: "createUser", build: build_operation_1 },
    ]
}
fn build_operation_0() -> ToolSpec {
        ToolSpec {
            name: "user".to_string(),
            description: "GraphQL query user".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"id":{"type":"string"}},"required":["id"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::GraphQL(GraphQLOperation {
                document: "query($id: ID!) { user(id: $id) { id name } }".to_string(),
                variable_bindings: vec![
                    "id".to_string(),
                ],
            }),
            hints: ToolHints {
                title: None,
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"user":{"properties":{"id":{"type":"string"},"name":{"type":"string"}},"type":["object","null"]}},"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(true),
                destructive: None,
                idempotent: Some(true),
                open_world: Some(true),
            },
        }
}
fn build_operation_1() -> ToolSpec {
        ToolSpec {
            name: "createUser".to_string(),
            description: "GraphQL mutation createUser".to_string(),
            input_schema: serde_json::from_str(r#"{"properties":{"name":{"type":"string"}},"required":["name"],"type":"object"}"#)
                .expect("generated input schema must be valid JSON"),
            execution: ExecutionKind::GraphQL(GraphQLOperation {
                document: "mutation($name: String!) { createUser(name: $name) { id name } }".to_string(),
                variable_bindings: vec![
                    "name".to_string(),
                ],
            }),
            hints: ToolHints {
                title: None,
                output_schema: Some(
                    serde_json::from_str(r#"{"properties":{"createUser":{"properties":{"id":{"type":"string"},"name":{"type":"string"}},"type":["object","null"]}},"type":"object"}"#)
                        .expect("generated output schema must be valid JSON"),
                ),
                read_only: Some(false),
                destructive: None,
                idempotent: Some(false),
                open_world: Some(true),
            },
        }
}
