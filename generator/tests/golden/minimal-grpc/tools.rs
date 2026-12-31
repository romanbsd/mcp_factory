use mcp_factory_core::ToolHints;
use mcp_factory_core::ToolSpec;

/// Protobuf descriptors of the upstream services, including imports.
pub const DESCRIPTOR_SET: &[u8] = include_bytes!("../descriptors.pb");

/// Input and output schemas are derived from the descriptors on first use.
fn grpc_tool(
    name: &str,
    description: &str,
    (service, method): (&str, &str),
    output_schema: bool,
    hints: ToolHints,
) -> ToolSpec {
    use mcp_factory_grpc::DescriptorPool;
    static POOL: std::sync::LazyLock<DescriptorPool> = std::sync::LazyLock::new(|| {
        DescriptorPool::decode(DESCRIPTOR_SET).expect("embedded descriptor set must be valid")
    });
    let tool = mcp_factory_grpc::method_tool(&POOL, service, method, output_schema)
        .expect("embedded descriptor set must contain every generated method");
    ToolSpec {
        name: name.to_string(),
        description: description.to_string(),
        hints: ToolHints {
            output_schema: tool.hints.output_schema,
            ..hints
        },
        ..tool
    }
}

#[allow(dead_code)]
pub fn build_tools() -> Vec<ToolSpec> {
    operation_catalog().iter().map(|operation| (operation.build)()).collect()
}

/// All generated capabilities; creating this catalog does not parse any schema.
pub fn operation_catalog() -> &'static [mcp_factory_core::OperationDescriptor] {
    &[
        mcp_factory_core::OperationDescriptor { name: "Items_Get", build: build_operation_0 },
        mcp_factory_core::OperationDescriptor { name: "Delete", build: build_operation_1 },
        mcp_factory_core::OperationDescriptor { name: "Search", build: build_operation_2 },
        mcp_factory_core::OperationDescriptor { name: "Put", build: build_operation_3 },
        mcp_factory_core::OperationDescriptor { name: "Ping", build: build_operation_4 },
        mcp_factory_core::OperationDescriptor { name: "Archive_Get", build: build_operation_5 },
    ]
}
fn build_operation_0() -> ToolSpec {
        grpc_tool(
            "Items_Get",
            "Gets an \"item\".\nFails if it does not exist.",
            ("test.v1.Items", "Get"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        )
}
fn build_operation_1() -> ToolSpec {
        grpc_tool(
            "Delete",
            "gRPC test.v1.Items.Delete",
            ("test.v1.Items", "Delete"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(false),
                destructive: Some(true),
                idempotent: Some(true),
                open_world: Some(true),
            },
        )
}
fn build_operation_2() -> ToolSpec {
        grpc_tool(
            "Search",
            "gRPC test.v1.Items.Search",
            ("test.v1.Items", "Search"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(true),
                destructive: Some(false),
                idempotent: Some(true),
                open_world: Some(true),
            },
        )
}
fn build_operation_3() -> ToolSpec {
        grpc_tool(
            "Put",
            "gRPC test.v1.Items.Put",
            ("test.v1.Items", "Put"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: None,
                destructive: None,
                idempotent: Some(true),
                open_world: None,
            },
        )
}
fn build_operation_4() -> ToolSpec {
        grpc_tool(
            "Ping",
            "gRPC test.v1.Items.Ping",
            ("test.v1.Items", "Ping"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: None,
                destructive: None,
                idempotent: None,
                open_world: None,
            },
        )
}
fn build_operation_5() -> ToolSpec {
        grpc_tool(
            "Archive_Get",
            "gRPC test.v1.Archive.Get",
            ("test.v1.Archive", "Get"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: None,
                destructive: None,
                idempotent: None,
                open_world: None,
            },
        )
}
