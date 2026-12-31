use mcp_factory_core::ResourceSpec;

pub fn build_resources() -> Vec<ResourceSpec> {
    vec![
        ResourceSpec {
            uri: "meta://tools".to_string(),
            name: "tools".to_string(),
            description: "Generated tool index".to_string(),
            mime_type: "application/json".to_string(),
            content: "[\n  {\n    \"name\": \"Items_Get\",\n    \"description\": \"Gets an \\\"item\\\".\\nFails if it does not exist.\"\n  },\n  {\n    \"name\": \"Delete\",\n    \"description\": \"gRPC test.v1.Items.Delete\"\n  },\n  {\n    \"name\": \"Search\",\n    \"description\": \"gRPC test.v1.Items.Search\"\n  },\n  {\n    \"name\": \"Put\",\n    \"description\": \"gRPC test.v1.Items.Put\"\n  },\n  {\n    \"name\": \"Ping\",\n    \"description\": \"gRPC test.v1.Items.Ping\"\n  },\n  {\n    \"name\": \"Archive_Get\",\n    \"description\": \"gRPC test.v1.Archive.Get\"\n  }\n]",
        },
    ]
}
