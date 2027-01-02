from pathlib import Path

import pytest

from mcp_gen.models import GenerationResult
from mcp_gen.render import _rust_json_literal, _rust_string_literal, render_crate


def test_rust_string_literal_preserves_unicode_and_escapes_controls() -> None:
    assert _rust_string_literal('buyer’s "name"\n\b') == (
        '"buyer’s \\"name\\"\\n\\u{8}"'
    )


def test_rust_json_literal_uses_collision_free_raw_delimiter() -> None:
    literal = _rust_json_literal({"description": 'buyer’s "# account'})

    assert literal == 'r##"{"description":"buyer’s \\"# account"}"##'
    assert "\\u2019" not in literal


def test_render_preserves_handwritten_extensions(tmp_path: Path) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    extension = output / "src" / "extensions.rs"
    handwritten = "// sentinel: handwritten reporting code\n"
    extension.write_text(handwritten, encoding="utf-8")

    render_crate(
        GenerationResult(tools=[], resources=[], schema_kind="openapi", base_url=None),
        output_dir=output,
        crate_name="demo-mcp",
        base_url="https://example.test",
        core_path="../core",
        transport="stdio",
    )

    assert extension.read_text(encoding="utf-8") == handwritten
    main = (output / "src" / "main.rs").read_text(encoding="utf-8")
    assert "mod extensions;" in main
    assert "custom_tools" not in main


def _render_empty(output: Path) -> str:
    render_crate(
        GenerationResult(tools=[], resources=[], schema_kind="openapi", base_url=None),
        output_dir=output,
        crate_name="demo-mcp",
        base_url="https://example.test",
        core_path="../core",
        transport="stdio",
    )
    return (output / "src" / "main.rs").read_text(encoding="utf-8")


def test_new_extensions_scaffold_receives_config(tmp_path: Path) -> None:
    main = _render_empty(tmp_path / "server")

    extensions = (tmp_path / "server" / "src" / "extensions.rs").read_text()
    assert "pub fn build_custom_tools(_config: &ProxyConfig)" in extensions
    assert "extensions::build_custom_tools(&config);" in main
    assert "extra_tools" not in main


@pytest.mark.parametrize(
    ("signature", "call"),
    [
        # Scaffold from before the config parameter existed.
        ("pub fn build_custom_tools() -> Vec<CustomToolSpec>", "build_custom_tools();"),
        ("pub fn build_custom_tools( ) -> Vec<CustomToolSpec>", "build_custom_tools();"),
        (
            "pub fn build_custom_tools(config: &ProxyConfig) -> Vec<CustomToolSpec>",
            "build_custom_tools(&config);",
        ),
        (
            "pub fn build_custom_tools(\n    cfg: &mcp_factory_core::ProxyConfig,\n) -> Vec<CustomToolSpec>",
            "build_custom_tools(&config);",
        ),
    ],
)
def test_main_matches_existing_extensions_signature(
    tmp_path: Path, signature: str, call: str
) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    extension = output / "src" / "extensions.rs"
    extension.write_text(f"{signature} {{\n    Vec::new()\n}}\n", encoding="utf-8")

    main = _render_empty(output)

    assert f"    let custom_tools = extensions::{call}\n" in main
    assert extension.read_text(encoding="utf-8").startswith(signature)


@pytest.mark.parametrize(
    "declaration",
    [
        "pub use high_level::build_custom_tools;",
        "pub use high_level::{\n    build_custom_tools,\n    Other,\n};",
        "pub use high_level::*;",
        "pub(crate) fn build_custom_tools() -> Vec<CustomToolSpec> { Vec::new() }",
    ],
)
def test_indirect_custom_tools_are_not_silently_dropped(
    tmp_path: Path, declaration: str
) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    (output / "src" / "extensions.rs").write_text(f"mod high_level;\n{declaration}\n")

    main = _render_empty(output)

    assert "let custom_tools = extensions::build_custom_tools();" in main
    assert ".custom_tools(&custom_tools)?" in main


def test_extra_tools_hook_registers_tool_specs(tmp_path: Path) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    extension = output / "src" / "extensions.rs"
    extension.write_text(
        "pub fn build_extra_tools(config: &mcp_factory_core::ProxyConfig)"
        " -> Vec<mcp_factory_core::ToolSpec> { Vec::new() }\n",
        encoding="utf-8",
    )

    main = _render_empty(output)

    assert "    let extra_tools = extensions::build_extra_tools(&config);\n" in main
    assert ".operation_catalog(tools::operation_catalog())?\n" in main
    assert ".tools_owned(extra_tools)?\n" in main
    assert "custom_tools" not in main


def test_render_preserves_workspace_member_manifest(tmp_path: Path) -> None:
    output = tmp_path / "server"
    output.mkdir()
    manifest = output / "Cargo.toml"
    member = '[package]\nname = "demo-mcp"\n\n[dependencies]\nextra.workspace = true\n'
    manifest.write_text(member, encoding="utf-8")
    result = GenerationResult(tools=[], resources=[], schema_kind="openapi", base_url=None)
    kwargs = dict(
        output_dir=output,
        crate_name="demo-mcp",
        base_url="https://example.test",
        core_path="../core",
        transport="stdio",
    )

    render_crate(result, **kwargs)
    assert manifest.read_text(encoding="utf-8") == member

    manifest.write_text("[workspace]\n", encoding="utf-8")
    render_crate(result, **kwargs)
    assert "[workspace.dependencies]" in manifest.read_text(encoding="utf-8")


def test_nullable_schema_translation_preserves_enum_constraints() -> None:
    from mcp_gen.render import _json_schema
    schema = {"type": "object", "properties": {
        "url": {"type": "string", "nullable": True},
        "state": {"type": "string", "enum": ["A", "B"], "nullable": True},
        "enabled": {"type": "boolean"},
    }}
    translated = _json_schema(schema)
    assert translated["properties"]["url"] == {"type": ["string", "null"]}
    assert translated["properties"]["state"] == {"type": ["string", "null"], "enum": ["A", "B", None]}
    assert translated["properties"]["enabled"] == {"type": "boolean"}
    assert schema["properties"]["url"]["nullable"] is True


def test_render_emits_lazy_catalog_and_preserves_resource_extension(tmp_path: Path, fixtures_dir: Path) -> None:
    from mcp_gen.openapi.parser import parse_openapi
    result = parse_openapi(fixtures_dir / "minimal-openapi.yaml")
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    output.joinpath("src/extensions.rs").write_text("pub fn build_custom_tools() {}\npub fn build_resources() {}\n")
    render_crate(result, output_dir=output, crate_name="demo-mcp", base_url="https://example.test", core_path="../core", transport="stdio")
    tools = (output / "src/tools.rs").read_text()
    main = (output / "src/main.rs").read_text()
    catalog = tools.split("pub fn operation_catalog()", 1)[1].split("fn build_operation_", 1)[0]
    assert "OperationDescriptor" in catalog and "serde_json::from_str" not in catalog
    assert "serde_json::from_str" in tools.split("fn build_operation_", 1)[1]
    assert ".operation_catalog(tools::operation_catalog())?" in main
    assert "resources.extend(extensions::build_resources());" in main


def test_openapi_explode_false_arrays_keep_serialization_contract(tmp_path: Path) -> None:
    from mcp_gen.openapi.parser import parse_openapi
    source = tmp_path / "query.yaml"
    source.write_text("""openapi: 3.0.3
info: {title: Query encoding, version: '1'}
paths:
  /apps:
    get:
      operationId: apps
      parameters:
        - name: fields[apps]
          in: query
          style: form
          explode: false
          schema: {type: array, items: {type: string}}
        - name: tags
          in: query
          schema: {type: array, items: {type: string}}
      responses:
        '200': {description: OK}
""")
    props = parse_openapi(source).tools[0].input_schema["properties"]
    assert props["fields[apps]"]["type"] == "array"
    assert props["fields[apps]"]["x-mcp-query-explode"] is False
    assert "x-mcp-query-explode" not in props["tags"]


def test_openapi_query_alias_preserves_wire_name(tmp_path: Path) -> None:
    from mcp_gen.openapi.parser import parse_openapi

    source = tmp_path / "query.yaml"
    document = """openapi: 3.0.3
info: {title: Query aliases, version: '1'}
paths:
  /reports:
    get:
      parameters:
        - name: fields[]
          in: query
          x-mcp-argument-name: fields
          required: true
          schema: {type: array, items: {type: string}}
      responses:
        '200': {description: OK}
"""
    source.write_text(document)
    result = parse_openapi(source)
    tool = result.tools[0]
    assert tool.input_schema["required"] == ["fields"]
    assert tool.input_schema["properties"] == {
        "fields": {"type": "array", "items": {"type": "string"}},
    }
    render_crate(
        result,
        output_dir=tmp_path,
        crate_name="reports",
        base_url="https://example.test",
        core_path="../core",
        transport="stdio",
    )
    generated = (tmp_path / "src/tools.rs").read_text()
    assert 'name: "fields".to_string()' in generated
    assert 'ParamLocation::QueryAlias("fields[]".to_string())' in generated

    conflicting_source = tmp_path / "conflicting-query.yaml"
    conflicting_source.write_text(document.replace("      responses:", """        - name: fields
          in: query
          schema: {type: string}
      responses:"""))
    with pytest.raises(ValueError, match="conflicts with another argument"):
        parse_openapi(conflicting_source)


@pytest.mark.parametrize(
    ("signature", "call"),
    [
        ("pub fn build_prompts() -> Vec<PromptSpec>", "build_prompts();"),
        (
            "pub fn build_prompts(cfg: &mcp_factory_core::ProxyConfig) -> Vec<PromptSpec>",
            "build_prompts(&config);",
        ),
    ],
)
def test_prompt_hook_call_shape_follows_its_own_signature(
    tmp_path: Path, signature: str, call: str
) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    (output / "src" / "extensions.rs").write_text(
        f"{signature} {{\n    Vec::new()\n}}\n", encoding="utf-8"
    )

    main = _render_empty(output)

    assert f"    let prompts = extensions::{call}\n" in main
    assert ".prompts(&prompts)?" in main
    assert "    drop(prompts);" in main


def test_contextual_and_provider_hooks_are_wired(tmp_path: Path) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    (output / "src" / "extensions.rs").write_text(
        "\n".join(
            [
                "pub fn build_contextual_tools(cfg: &mcp_factory_core::ProxyConfig) -> Vec<ContextualToolSpec> { Vec::new() }",
                "pub fn build_resource_provider(cfg: &mcp_factory_core::ProxyConfig)"
                " -> std::sync::Arc<dyn mcp_factory_core::resources::ResourceProvider> { unimplemented!() }",
            ]
        ),
        encoding="utf-8",
    )

    main = _render_empty(output)

    assert "extensions::build_contextual_tools(&config);" in main
    assert "extensions::build_resource_provider(&config);" in main
    assert ".contextual_tools(&contextual_tools)?" in main
    assert ".resource_provider(resource_provider)" in main


def test_completion_provider_hook_is_wired(tmp_path: Path) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    (output / "src" / "extensions.rs").write_text(
        "pub fn build_completion_provider(cfg: &mcp_factory_core::ProxyConfig)"
        " -> std::sync::Arc<dyn mcp_factory_core::completions::CompletionProvider> { unimplemented!() }",
        encoding="utf-8",
    )

    main = _render_empty(output)

    assert "extensions::build_completion_provider(&config);" in main
    assert ".completion_provider(completion_provider)" in main


def test_custom_auth_provider_gates_oauth_login_on_its_result(tmp_path: Path) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    (output / "src" / "extensions.rs").write_text(
        "pub fn build_auth_provider(_config: &mcp_factory_core::ProxyConfig)"
        " -> Result<Option<std::sync::Arc<dyn mcp_factory_core::AuthProvider>>,"
        " mcp_factory_core::ProxyError> { Ok(None) }\n",
        encoding="utf-8",
    )

    main = _render_empty(output)

    assert "if auth.is_none() && std::env::args().any(|a| a == \"--auth-login\")" in main
    assert ".auth_provider(auth)" in main
    config = (output / "config.toml").read_text(encoding="utf-8")
    assert "cargo run -- --auth-login" not in config


def test_servers_without_a_custom_provider_keep_the_plain_login_check(
    tmp_path: Path,
) -> None:
    main = _render_empty(tmp_path / "server")

    assert "auth.is_none()" not in main
    assert "if std::env::args().any(|a| a == \"--auth-login\")" in main
    config = (tmp_path / "server" / "config.toml").read_text(encoding="utf-8")
    assert "cargo run -- --auth-login" in config


def test_task_tools_hook_is_wired_into_the_builder(tmp_path: Path) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    (output / "src" / "extensions.rs").write_text(
        "pub fn build_task_tools(_config: &mcp_factory_core::ProxyConfig)\n"
        "    -> Vec<(String, mcp_factory_core::tasks::TaskSpec)> { Vec::new() }\n",
        encoding="utf-8",
    )

    main = _render_empty(output)

    assert "extensions::build_task_tools(&config)" in main
    assert ".task_tools(task_tools)" in main


def test_servers_without_task_tools_do_not_reference_them(tmp_path: Path) -> None:
    main = _render_empty(tmp_path / "server")

    assert "build_task_tools" not in main
    assert "task_tools" not in main


@pytest.mark.parametrize("descriptor_set", [b"descriptor", None])
def test_grpc_adapter_hook_supplies_the_shared_executor(
    tmp_path: Path, descriptor_set: bytes | None
) -> None:
    output = tmp_path / "server"
    output.joinpath("src").mkdir(parents=True)
    (output / "src" / "extensions.rs").write_text(
        "pub fn build_grpc_adapter(config: &mcp_factory_core::ProxyConfig)\n"
        "    -> Result<std::sync::Arc<mcp_factory_grpc::GrpcAdapter>,"
        " mcp_factory_core::ProxyError> { unimplemented!() }\n",
        encoding="utf-8",
    )
    render_crate(
        GenerationResult(
            tools=[],
            resources=[],
            schema_kind="grpc" if descriptor_set else "openapi",
            base_url=None,
            descriptor_set=descriptor_set,
        ),
        output_dir=output,
        crate_name="demo-mcp",
        base_url="https://example.test",
        core_path="../core",
        transport="stdio",
    )

    assert "mcp-factory-grpc.workspace = true" in (output / "Cargo.toml").read_text()
    tools = (output / "src" / "tools.rs").read_text()
    assert ("descriptors.pb" in tools) == (descriptor_set is not None)
    main = (output / "src" / "main.rs").read_text(encoding="utf-8")
    assert "    let grpc = extensions::build_grpc_adapter(&config)?;\n" in main
    assert ".grpc_executor(grpc)" in main
    assert "GrpcAdapter::connect" not in main
    assert "Arc::new(grpc)" not in main
