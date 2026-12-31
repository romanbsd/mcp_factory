from __future__ import annotations

import json

from mcp_gen.models import ResourceSpec, ToolSpec


def tool_index_json(tools: list[ToolSpec]) -> str:
    """The `meta://tools` payload: every tool's name and description."""
    return json.dumps(
        [{"name": tool.name, "description": tool.description} for tool in tools],
        indent=2,
    )


def tool_index_resource(
    tools: list[ToolSpec], *, uri: str = "meta://tools", name: str = "tools"
) -> ResourceSpec:
    return ResourceSpec(
        uri=uri,
        name=name,
        description="Generated tool index",
        mime_type="application/json",
        content=tool_index_json(tools),
    )


def build_embedded_resources(
    tools: list[ToolSpec],
    *,
    schema_uri: str,
    schema_name: str,
    schema_description: str,
    schema_mime_type: str,
    schema_text: str,
    tool_index_uri: str = "meta://tools",
    tool_index_name: str = "tools",
) -> list[ResourceSpec]:
    """Build the schema and generated-tool-index resources for one input."""
    return [
        ResourceSpec(
            uri=schema_uri,
            name=schema_name,
            description=schema_description,
            mime_type=schema_mime_type,
            content=schema_text,
        ),
        tool_index_resource(tools, uri=tool_index_uri, name=tool_index_name),
    ]
