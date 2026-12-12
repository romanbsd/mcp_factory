from __future__ import annotations

import json
import re
import tomllib
from pathlib import Path
from typing import Any

from jinja2 import Environment, PackageLoader, select_autoescape

from mcp_gen.models import GenerationResult

_EXTENSIONS_TAKE_CONFIG = re.compile(r"fn\s+build_custom_tools\s*\(\s*[^)\s]")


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
    }

    output_dir.mkdir(parents=True, exist_ok=True)
    (output_dir / "src").mkdir(exist_ok=True)

    # Handwritten extension code is scaffolded once and never generator-owned.
    extension_path = output_dir / "src" / "extensions.rs"
    if not extension_path.exists():
        rendered = env.get_template("extensions.rs.j2").render(**context)
        extension_path.write_text(f"{rendered.rstrip()}\n", encoding="utf-8")
    # Older scaffolds declare `build_custom_tools()` without the config
    # parameter; keep calling them the way they were written.
    context["extensions_take_config"] = bool(
        _EXTENSIONS_TAKE_CONFIG.search(extension_path.read_text(encoding="utf-8"))
    )

    context["extensions_have_resources"] = bool(re.search(r"pub\s+fn\s+build_resources\s*\(", extension_path.read_text(encoding="utf-8")))

    context["extensions_have_auth"] = bool(re.search(r"pub\s+fn\s+build_auth_provider\s*\(", extension_path.read_text(encoding="utf-8")))

    context["extensions_configure_config"] = bool(re.search(r"pub\s+fn\s+configure_config\s*\(", extension_path.read_text(encoding="utf-8")))

    context["extensions_have_prompts"] = bool(
        re.search(r"pub\s+fn\s+build_prompts\s*\(", extension_path.read_text(encoding="utf-8"))
    )

    context["extensions_have_contextual_tools"] = bool(
        re.search(r"pub\s+fn\s+build_contextual_tools\s*\(", extension_path.read_text(encoding="utf-8"))
    )

    context["extensions_have_resource_provider"] = bool(
        re.search(r"pub\s+fn\s+build_resource_provider\s*\(", extension_path.read_text(encoding="utf-8"))
    )

    # Each hook has its own signature; do not infer their call shape from
    # build_custom_tools, which is unrelated to them.
    extension_source = extension_path.read_text(encoding="utf-8")

    def takes_config(function: str) -> bool:
        return bool(
            re.search(
                rf"pub\s+fn\s+{function}\s*\(\s*_?config\s*:",
                extension_source,
            )
        )

    context["extensions_prompts_take_config"] = takes_config("build_prompts")
    context["extensions_contextual_take_config"] = takes_config("build_contextual_tools")
    context["extensions_resource_provider_take_config"] = takes_config(
        "build_resource_provider"
    )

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
