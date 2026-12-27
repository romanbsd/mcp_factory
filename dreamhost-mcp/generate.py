"""Generate the stdio server from the pinned DreamHost v1 reference."""

import json
import subprocess
from pathlib import Path

from mcp_gen.openapi.parser import parse_openapi
from mcp_gen.render import render_crate

ROOT = Path(__file__).resolve().parent
SPEC = ROOT / "openapi.json"


def generate() -> None:
    result = parse_openapi(SPEC)
    schemas = json.loads(SPEC.read_text())["components"]["schemas"]
    result.default_profiles = ["read", "write"]
    for tool in result.tools:
        result.tool_profiles[tool.name] = ["read" if tool.read_only else "write"]
        # Conversions, power cycles and credential changes can disrupt service
        # even when the underlying HTTP verb is POST or PUT.
        if not tool.read_only:
            tool.destructive = True

        # Flattening a JSON body alongside path/header parameters retains
        # fields but drops object-level conditions. These rules refer only to
        # the flattened body fields. Count those fields alone for minProperties.
        if tool.name == "createServerUser":
            tool.input_schema["allOf"] = schemas["ServerUserCreateRequest"]["allOf"]
        elif tool.name == "updateServerUser":
            body = schemas["ServerUserUpdateRequest"]
            tool.input_schema["if"] = body["if"]
            tool.input_schema["then"] = body["then"]
            tool.input_schema["anyOf"] = [
                {"required": [field]} for field in body["properties"]
            ]

    render_crate(
        result,
        output_dir=ROOT,
        crate_name="dreamhost-mcp",
        base_url=result.base_url,
        core_path="../crates/mcp-factory-core",
        transport="stdio",
        config_text=(ROOT / "config.toml").read_text(),
    )
    subprocess.run(["cargo", "fmt", "-p", "dreamhost-mcp"], cwd=ROOT, check=True)


if __name__ == "__main__":
    generate()
