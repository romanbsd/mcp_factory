from __future__ import annotations

import json
import re
import tomllib
from pathlib import Path
from typing import Any

from jinja2 import Environment, PackageLoader, select_autoescape

from mcp_gen.models import GenerationResult

# Optional hooks detected in handwritten extensions.rs. Each one may take
# `&config` or nothing (older scaffolds); main.rs calls it the way it is written.
_EXTENSION_HOOKS = (
    "build_custom_tools",
    "build_extra_tools",
    "build_resources",
    "build_auth_provider",
    "build_grpc_adapter",
    "configure_config",
    "build_prompts",
    "build_contextual_tools",
    "build_resource_provider",
    "build_completion_provider",
    "build_task_tools",
)


def _rust_string_literal(value: str) -> str:
    """Return a Rust string literal without JSON-only escape sequences."""
    escaped: list[str] = []
    replacements = {
        '"': r'\"',
        "\\": r"\\",
        "\n": r"\n",
        "\r": r"\r",
        "\t": r"\t",
    }
    for char in value:
        if char in replacements:
            escaped.append(replacements[char])
        elif ord(char) < 0x20 or ord(char) == 0x7F:
            escaped.append(f"\\u{{{ord(char):x}}}")
        else:
            escaped.append(char)
    return f'"{"".join(escaped)}"'


def _rust_json_literal(value: Any) -> str:
    """Serialize JSON into a Rust raw string with a collision-free delimiter."""
    serialized = json.dumps(
        value,
        ensure_ascii=False,
        separators=(",", ":"),
        sort_keys=True,
    )
    hashes = ""
    while f'"{hashes}' in serialized:
        hashes += "#"
    return f'r{hashes}"{serialized}"{hashes}'


def _json_schema(value: Any) -> Any:
    """Translate OpenAPI 3.0 nullable into JSON Schema null unions."""
    if isinstance(value, list):
        return [_json_schema(item) for item in value]
    if not isinstance(value, dict):
        return value
    result = {key: _json_schema(item) for key, item in value.items() if key != "nullable"}
    if value.get("nullable") is True:
        if "type" in result:
            types = result["type"] if isinstance(result["type"], list) else [result["type"]]
            result["type"] = list(dict.fromkeys([*types, "null"]))
            if "enum" in result and None not in result["enum"]:
                result["enum"] = [*result["enum"], None]
        else:
            result = {"anyOf": [result, {"type": "null"}]}
    return result

def _env() -> Environment:
    env = Environment(
        loader=PackageLoader("mcp_gen", "templates"),
        autoescape=select_autoescape(enabled_extensions=()),
        trim_blocks=True,
        lstrip_blocks=True,
    )
    env.filters["rust_string"] = _rust_string_literal
    env.filters["rust_json"] = _rust_json_literal
    env.filters["json_schema"] = _json_schema
    return env


def _is_workspace_member_manifest(path: Path) -> bool:
    """An existing manifest without its own `[workspace]` belongs to an enclosing
    workspace; it is handwritten from then on, so regeneration must keep it."""
    if not path.exists():
        return False
    return "workspace" not in tomllib.loads(path.read_text(encoding="utf-8"))


def render_crate(
    result: GenerationResult,
    *,
    output_dir: Path,
    crate_name: str,
    base_url: str,
    core_path: str,
    transport: str,
    config_text: str | None = None,
    compact_jsonapi: bool = False,
) -> None:
    env = _env()
    context = {
        "crate_name": crate_name,
        "base_url": base_url,
        "core_path": core_path,
        "transport": transport,
        "compact_jsonapi": compact_jsonapi,
        "tools": result.tools,
        "tool_profiles": result.tool_profiles,
        "default_profiles": result.default_profiles,
        "resources": result.resources,
        "has_grpc": result.descriptor_set is not None,
        # The adapter crate lives next to the core crate.
        "grpc_path": (Path(core_path).parent / "mcp-factory-grpc").as_posix(),
    }

    output_dir.mkdir(parents=True, exist_ok=True)
    (output_dir / "src").mkdir(exist_ok=True)

    # Handwritten extension code is scaffolded once and never generator-owned.
    extension_path = output_dir / "src" / "extensions.rs"
    if not extension_path.exists():
        rendered = env.get_template("extensions.rs.j2").render(**context)
        extension_path.write_text(f"{rendered.rstrip()}\n", encoding="utf-8")
    extension_source = extension_path.read_text(encoding="utf-8")

    # Hook name -> its call expression, for the hooks extensions.rs declares.
    hooks = {}
    for hook in _EXTENSION_HOOKS:
        declared = re.search(rf"pub\s+fn\s+{hook}\s*\((\s*[^)\s])?", extension_source)
        if declared:
            hooks[hook] = f"extensions::{hook}({'&config' if declared.group(1) else ''})"
    # A hook the signature regex cannot see (`pub use`, `pub(crate) fn`) must not
    # silently drop the server's custom tools: call it the pre-detection way.
    if "build_custom_tools" not in hooks and re.search(
        r"^\s*pub(\([^)]*\))?\s+(fn\s+build_custom_tools\b|use\s[^;]*(\bbuild_custom_tools\b|\*))",
        extension_source,
        re.MULTILINE,
    ):
        hooks["build_custom_tools"] = "extensions::build_custom_tools()"
    context["hooks"] = hooks
    # The adapter hook also serves handwritten gRPC tools on a non-gRPC schema.
    context["uses_grpc_adapter"] = context["has_grpc"] or "build_grpc_adapter" in hooks

    templates = {
        "Cargo.toml.j2": output_dir / "Cargo.toml",
        "main.rs.j2": output_dir / "src" / "main.rs",
        "tools.rs.j2": output_dir / "src" / "tools.rs",
        "resources.rs.j2": output_dir / "src" / "resources.rs",
        "config.toml.j2": output_dir / "config.toml",
    }

    for template_name, target in templates.items():
        if template_name == "Cargo.toml.j2" and _is_workspace_member_manifest(target):
            continue
        if template_name == "config.toml.j2" and config_text is not None:
            rendered = config_text
        else:
            rendered = env.get_template(template_name).render(**context)
        target.write_text(f"{rendered.rstrip()}\n", encoding="utf-8")

    if result.descriptor_set is not None:
        (output_dir / "descriptors.pb").write_bytes(result.descriptor_set)

    manifest = {
        "crate_name": crate_name,
        "tool_count": len(result.tools),
        "resource_count": len(result.resources),
        "schema_kind": result.schema_kind,
    }
    (output_dir / "mcp-gen.manifest.json").write_text(
        json.dumps(manifest, indent=2),
        encoding="utf-8",
    )
