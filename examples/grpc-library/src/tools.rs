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
        mcp_factory_core::OperationDescriptor { name: "CreateShelf", build: build_operation_0 },
        mcp_factory_core::OperationDescriptor { name: "GetShelf", build: build_operation_1 },
        mcp_factory_core::OperationDescriptor { name: "ListShelves", build: build_operation_2 },
        mcp_factory_core::OperationDescriptor { name: "DeleteShelf", build: build_operation_3 },
        mcp_factory_core::OperationDescriptor { name: "MergeShelves", build: build_operation_4 },
        mcp_factory_core::OperationDescriptor { name: "CreateBook", build: build_operation_5 },
        mcp_factory_core::OperationDescriptor { name: "GetBook", build: build_operation_6 },
        mcp_factory_core::OperationDescriptor { name: "ListBooks", build: build_operation_7 },
        mcp_factory_core::OperationDescriptor { name: "DeleteBook", build: build_operation_8 },
        mcp_factory_core::OperationDescriptor { name: "UpdateBook", build: build_operation_9 },
        mcp_factory_core::OperationDescriptor { name: "MoveBook", build: build_operation_10 },
    ]
}
fn build_operation_0() -> ToolSpec {
        grpc_tool(
            "CreateShelf",
            "Creates a shelf, and returns the new Shelf.",
            ("google.example.library.v1.LibraryService", "CreateShelf"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        )
}
fn build_operation_1() -> ToolSpec {
        grpc_tool(
            "GetShelf",
            "Gets a shelf. Returns NOT_FOUND if the shelf does not exist.",
            ("google.example.library.v1.LibraryService", "GetShelf"),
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
fn build_operation_2() -> ToolSpec {
        grpc_tool(
            "ListShelves",
            "Lists shelves. The order is unspecified but deterministic. Newly created\nshelves will not necessarily be added to the end of this list.",
            ("google.example.library.v1.LibraryService", "ListShelves"),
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
            "DeleteShelf",
            "Deletes a shelf. Returns NOT_FOUND if the shelf does not exist.",
            ("google.example.library.v1.LibraryService", "DeleteShelf"),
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
fn build_operation_4() -> ToolSpec {
        grpc_tool(
            "MergeShelves",
            "Merges two shelves by adding all books from the shelf named\n`other_shelf_name` to shelf `name`, and deletes\n`other_shelf_name`. Returns the updated shelf.\nThe book ids of the moved books may not be the same as the original books.\n\nReturns NOT_FOUND if either shelf does not exist.\nThis call is a no-op if the specified shelves are the same.",
            ("google.example.library.v1.LibraryService", "MergeShelves"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        )
}
fn build_operation_5() -> ToolSpec {
        grpc_tool(
            "CreateBook",
            "Creates a book, and returns the new Book.",
            ("google.example.library.v1.LibraryService", "CreateBook"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        )
}
fn build_operation_6() -> ToolSpec {
        grpc_tool(
            "GetBook",
            "Gets a book. Returns NOT_FOUND if the book does not exist.",
            ("google.example.library.v1.LibraryService", "GetBook"),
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
fn build_operation_7() -> ToolSpec {
        grpc_tool(
            "ListBooks",
            "Lists books in a shelf. The order is unspecified but deterministic. Newly\ncreated books will not necessarily be added to the end of this list.\nReturns NOT_FOUND if the shelf does not exist.",
            ("google.example.library.v1.LibraryService", "ListBooks"),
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
fn build_operation_8() -> ToolSpec {
        grpc_tool(
            "DeleteBook",
            "Deletes a book. Returns NOT_FOUND if the book does not exist.",
            ("google.example.library.v1.LibraryService", "DeleteBook"),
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
fn build_operation_9() -> ToolSpec {
        grpc_tool(
            "UpdateBook",
            "Updates a book. Returns INVALID_ARGUMENT if the name of the book\nis non-empty and does not equal the existing name.",
            ("google.example.library.v1.LibraryService", "UpdateBook"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        )
}
fn build_operation_10() -> ToolSpec {
        grpc_tool(
            "MoveBook",
            "Moves a book to another shelf, and returns the new book. The book\nid of the new book may not be the same as the original book.",
            ("google.example.library.v1.LibraryService", "MoveBook"),
            true,
            ToolHints {
                title: None,
                output_schema: None,
                read_only: Some(false),
                destructive: Some(false),
                idempotent: Some(false),
                open_world: Some(true),
            },
        )
}
