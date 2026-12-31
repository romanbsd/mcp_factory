use mcp_factory_core::ResourceSpec;

pub fn build_resources() -> Vec<ResourceSpec> {
    vec![
        ResourceSpec {
            uri: "meta://tools".to_string(),
            name: "tools".to_string(),
            description: "Generated tool index".to_string(),
            mime_type: "application/json".to_string(),
            content: "[\n  {\n    \"name\": \"CreateShelf\",\n    \"description\": \"Creates a shelf, and returns the new Shelf.\"\n  },\n  {\n    \"name\": \"GetShelf\",\n    \"description\": \"Gets a shelf. Returns NOT_FOUND if the shelf does not exist.\"\n  },\n  {\n    \"name\": \"ListShelves\",\n    \"description\": \"Lists shelves. The order is unspecified but deterministic. Newly created\\nshelves will not necessarily be added to the end of this list.\"\n  },\n  {\n    \"name\": \"DeleteShelf\",\n    \"description\": \"Deletes a shelf. Returns NOT_FOUND if the shelf does not exist.\"\n  },\n  {\n    \"name\": \"MergeShelves\",\n    \"description\": \"Merges two shelves by adding all books from the shelf named\\n`other_shelf_name` to shelf `name`, and deletes\\n`other_shelf_name`. Returns the updated shelf.\\nThe book ids of the moved books may not be the same as the original books.\\n\\nReturns NOT_FOUND if either shelf does not exist.\\nThis call is a no-op if the specified shelves are the same.\"\n  },\n  {\n    \"name\": \"CreateBook\",\n    \"description\": \"Creates a book, and returns the new Book.\"\n  },\n  {\n    \"name\": \"GetBook\",\n    \"description\": \"Gets a book. Returns NOT_FOUND if the book does not exist.\"\n  },\n  {\n    \"name\": \"ListBooks\",\n    \"description\": \"Lists books in a shelf. The order is unspecified but deterministic. Newly\\ncreated books will not necessarily be added to the end of this list.\\nReturns NOT_FOUND if the shelf does not exist.\"\n  },\n  {\n    \"name\": \"DeleteBook\",\n    \"description\": \"Deletes a book. Returns NOT_FOUND if the book does not exist.\"\n  },\n  {\n    \"name\": \"UpdateBook\",\n    \"description\": \"Updates a book. Returns INVALID_ARGUMENT if the name of the book\\nis non-empty and does not equal the existing name.\"\n  },\n  {\n    \"name\": \"MoveBook\",\n    \"description\": \"Moves a book to another shelf, and returns the new book. The book\\nid of the new book may not be the same as the original book.\"\n  }\n]",
        },
    ]
}
