from __future__ import annotations

import json
from collections.abc import Callable
from pathlib import Path
from typing import Annotated, Literal

import typer
import yaml

from mcp_gen.composition import CompositionError, compose_generation_results
from mcp_gen.graphql.parser import parse_graphql
from mcp_gen.google_discovery.parser import parse_google_discovery
from mcp_gen.grpc import GrpcSchemaError, parse_grpc
from mcp_gen.models import GenerationResult, UnknownOperationError
from mcp_gen.openapi.parser import parse_openapi
from mcp_gen.tool_config import ToolConfigError, apply_tool_config, load_tool_config
from mcp_gen.packaging import package_with_temp_crate
from mcp_gen.paths import resolve_core_path
from mcp_gen.render import render_crate

from . import __version__

app = typer.Typer(no_args_is_help=True, add_completion=False, name="mcp-gen")

_TRANSPORTS = {"stdio", "http", "both"}


def _validate_transport(transport: str) -> str:
    if transport not in _TRANSPORTS:
        raise typer.BadParameter(
            f"invalid transport: {transport!r} (expected stdio, http, or both)"
        )
    return transport


def _resolve_base_url(explicit: str | None, detected: str | None) -> str:
    """Prefer an explicit --base-url, else the URL detected from the schema
    (OpenAPI servers[0]); error if neither is available."""
    base_url = explicit or detected
    if not base_url:
        raise typer.BadParameter(
            "--base-url is required (the schema declares no server URL to default to)"
        )
    return base_url


def detect_kind(path: Path) -> Literal["openapi", "graphql", "google_discovery", "grpc"]:
    if path.suffix in {".graphql", ".gql"}:
        return "graphql"
    if path.suffix in {".proto", ".pb", ".binpb", ".protoset"}:
        return "grpc"
    if path.suffix == ".json":
        text = path.read_text(encoding="utf-8")
        try:
            data = json.loads(text)
        except json.JSONDecodeError as exc:
            raise typer.BadParameter(f"invalid JSON schema file: {exc}") from exc
        if not isinstance(data, dict):
            raise typer.BadParameter("unsupported JSON input: expected a JSON object")
        if "openapi" in data:
            return "openapi"
        if data.get("kind") == "discovery#restDescription":
            return "google_discovery"
        inner = data.get("data")
        inner = inner if isinstance(inner, dict) else {}
        if data.get("__schema") or inner.get("__schema"):
            return "graphql"
        raise typer.BadParameter(
            "unsupported JSON input: expected OpenAPI, Google Discovery, or GraphQL introspection"
        )
    if path.suffix in {".yaml", ".yml"}:
        data = yaml.safe_load(path.read_text(encoding="utf-8"))
        if isinstance(data, dict) and "openapi" in data:
            return "openapi"
    raise typer.BadParameter(f"could not detect schema kind for {path}")


def _csv(value: str | None) -> set[str] | None:
    return {item.strip() for item in value.split(",") if item.strip()} if value else None


_CURATED_KINDS = {"openapi", "google_discovery", "grpc"}


def _parse_schema(
    input: Path,
    *,
    kind: str | None,
    include_deprecated: bool,
    tags: str | None,
    read_only: bool,
    operations: str | None = None,
    output_schema: bool = True,
    tool_config: Path | None = None,
    proto_paths: list[Path] | None = None,
):
    schema_kind = (kind or detect_kind(input)).replace("-", "_")
    tag_set = _csv(tags)
    operation_set = _csv(operations)
    if operations is not None and not operation_set:
        raise typer.BadParameter("--operations needs at least one operationId")
    if operation_set and schema_kind not in _CURATED_KINDS:
        raise typer.BadParameter("--operations is only supported for OpenAPI, Google Discovery, or gRPC schemas")
    curation = None
    if tool_config is not None:
        if schema_kind not in _CURATED_KINDS:
            raise typer.BadParameter("--tool-config is only supported for OpenAPI, Google Discovery, or gRPC schemas")
        if operation_set:
            raise typer.BadParameter("use either --operations or --tool-config, not both")
        try:
            curation = load_tool_config(tool_config)
        except ToolConfigError as error:
            raise typer.BadParameter(str(error)) from error
        operation_set = curation.operation_patterns

    try:
        if schema_kind == "openapi":
            result = parse_openapi(
                input,
                include_deprecated=include_deprecated,
                tags=tag_set,
                operations=operation_set,
                read_only=read_only,
            )
        elif schema_kind == "graphql":
            result = parse_graphql(input, read_only=read_only)
        elif schema_kind == "google_discovery":
            result = parse_google_discovery(input, tags=tag_set, read_only=read_only, operations=operation_set)
        elif schema_kind == "grpc":
            result = parse_grpc(
                input,
                proto_paths=proto_paths,
                include_deprecated=include_deprecated,
                operations=operation_set,
                read_only=read_only,
            )
        else:
            raise typer.BadParameter(f"unsupported kind: {kind}")
        if curation is not None:
            apply_tool_config(result, curation)
    except (UnknownOperationError, ToolConfigError, GrpcSchemaError) as error:
        raise typer.BadParameter(str(error)) from error
    if not output_schema:
        for tool in result.tools:
            tool.output_schema = None
            if tool.grpc:
                tool.grpc.output_schema = False
    return result


def _prepare_crate(
    input: Path,
    *,
    base_url: str | None,
    name: str,
    transport: str,
    core_path: str | None,
    compact_jsonapi: bool,
    **schema_options,
) -> tuple[GenerationResult, str, Callable[[Path], None]]:
    """Parse one schema; return it, its base URL and a function that writes the
    crate into a given directory."""
    _validate_transport(transport)
    result = _parse_schema(input, **schema_options)
    resolved_base_url = _resolve_base_url(base_url, result.base_url)

    def render(crate_dir: Path) -> None:
        render_crate(
            result,
            output_dir=crate_dir,
            crate_name=name,
            base_url=resolved_base_url,
            core_path=resolve_core_path(core_path, relative_to=crate_dir),
            transport=transport,
            compact_jsonapi=compact_jsonapi,
        )

    return result, resolved_base_url, render


# Options shared by generate, compose and package.
Input = Annotated[Path, typer.Option("--input", "-i", exists=True, dir_okay=False, readable=True)]
Kind = Annotated[str | None, typer.Option("--kind", help="openapi, google-discovery, graphql, or grpc")]
BaseUrl = Annotated[
    str | None, typer.Option("--base-url", help="Upstream base URL (default: OpenAPI servers[0].url or gRPC default_host)")
]
Name = Annotated[str, typer.Option("--name")]
Transport = Annotated[str, typer.Option("--transport", help="stdio, http, or both")]
CorePath = Annotated[
    str | None,
    typer.Option(
        "--core-path",
        help="Override path to mcp-factory-core (default: auto-detected from mcp-gen install)",
    ),
]
IncludeDeprecated = Annotated[bool, typer.Option("--include-deprecated")]
Tags = Annotated[str | None, typer.Option("--tags", help="Comma-separated OpenAPI tags filter")]
Operations = Annotated[
    str | None,
    typer.Option(
        "--operations",
        help="Comma-separated OpenAPI operationIds, Google Discovery method IDs, or gRPC package.Service.Method names (* and ? wildcards allowed)",
    ),
]
ToolConfig = Annotated[
    Path | None,
    typer.Option(
        "--tool-config",
        exists=True,
        dir_okay=False,
        readable=True,
        help="TOML with tool profiles, description overrides and pagination cursor",
    ),
]
ProtoPath = Annotated[
    list[Path] | None,
    typer.Option(
        "--proto-path",
        exists=True,
        file_okay=False,
        help="Directory that .proto imports are relative to; repeatable (default: the input's directory)",
    ),
]
ReadOnly = Annotated[bool, typer.Option("--read-only", help="Only generate non-mutating tools")]
OutputSchema = Annotated[
    bool,
    typer.Option(
        "--output-schema/--no-output-schema",
        help="Emit response schemas as MCP outputSchema (can be very large)",
    ),
]
CompactJsonapi = Annotated[
    bool,
    typer.Option("--compact-jsonapi", help="Strip JSON:API links and minify JSON responses at runtime"),
]


@app.command("generate")
def generate(
    input: Input,
    output: Annotated[Path, typer.Option("--output", "-o", file_okay=False)],
    kind: Kind = None,
    base_url: BaseUrl = None,
    name: Name = "generated-mcp",
    transport: Transport = "stdio",
    core_path: CorePath = None,
    include_deprecated: IncludeDeprecated = False,
    tags: Tags = None,
    operations: Operations = None,
    tool_config: ToolConfig = None,
    proto_path: ProtoPath = None,
    read_only: ReadOnly = False,
    output_schema: OutputSchema = True,
    compact_jsonapi: CompactJsonapi = False,
) -> None:
    """Generate a Rust MCP proxy crate from an OpenAPI, Google Discovery, GraphQL, or gRPC schema."""
    result, _, render = _prepare_crate(
        input,
        base_url=base_url,
        name=name,
        transport=transport,
        core_path=core_path,
        compact_jsonapi=compact_jsonapi,
        kind=kind,
        include_deprecated=include_deprecated,
        tags=tags,
        read_only=read_only,
        operations=operations,
        output_schema=output_schema,
        tool_config=tool_config,
        proto_paths=proto_path,
    )
    render(output)
    typer.echo(f"Generated {len(result.tools)} tools into {output}")


@app.command("compose")
def compose(
    inputs: Annotated[
        list[Path], typer.Option("--input", "-i", exists=True, dir_okay=False, readable=True)
    ],
    output: Annotated[Path, typer.Option("--output", "-o", file_okay=False)],
    base_url: Annotated[
        str | None,
        typer.Option("--base-url", help="Shared upstream base URL for relative operations"),
    ] = None,
    name: Name = "generated-mcp",
    transport: Transport = "stdio",
    core_path: CorePath = None,
    config: Annotated[
        Path | None,
        typer.Option(
            "--config",
            exists=True,
            dir_okay=False,
            readable=True,
            help="Use an existing config.toml instead of the generated default",
        ),
    ] = None,
    include_deprecated: IncludeDeprecated = False,
    tags: Annotated[
        str | None, typer.Option("--tags", help="Comma-separated schema tags filter")
    ] = None,
    read_only: ReadOnly = False,
    output_schema: OutputSchema = True,
    compact_jsonapi: CompactJsonapi = False,
) -> None:
    """Compose multiple schemas into one generated Rust MCP proxy crate."""
    _validate_transport(transport)
    parsed = [
        _parse_schema(
            input,
            kind=None,
            include_deprecated=include_deprecated,
            tags=tags,
            read_only=read_only,
            output_schema=output_schema,
        )
        for input in inputs
    ]
    try:
        result = compose_generation_results(parsed, base_url_override=base_url)
    except CompositionError as error:
        raise typer.BadParameter(str(error)) from error
    resolved_base_url = _resolve_base_url(base_url, result.base_url)
    config_text = config.read_text(encoding="utf-8") if config else None
    render_crate(
        result,
        output_dir=output,
        crate_name=name,
        base_url=resolved_base_url,
        core_path=resolve_core_path(core_path, relative_to=output),
        transport=transport,
        compact_jsonapi=compact_jsonapi,
        config_text=config_text,
    )
    typer.echo(f"Composed {len(inputs)} schemas and {len(result.tools)} tools into {output}")


@app.command("package")
def package(
    input: Input,
    output: Annotated[
        Path, typer.Option("--output", "-o", file_okay=False, help="Directory for the portable dist")
    ],
    kind: Kind = None,
    base_url: BaseUrl = None,
    name: Name = "generated-mcp",
    transport: Transport = "stdio",
    core_path: CorePath = None,
    include_deprecated: IncludeDeprecated = False,
    tags: Tags = None,
    operations: Operations = None,
    tool_config: ToolConfig = None,
    proto_path: ProtoPath = None,
    read_only: ReadOnly = False,
    output_schema: OutputSchema = True,
    compact_jsonapi: CompactJsonapi = False,
    target: Annotated[
        str | None,
        typer.Option(
            "--target",
            help="Rust target triple for cross-compilation (e.g. x86_64-unknown-linux-gnu)",
        ),
    ] = None,
    archive: Annotated[
        bool, typer.Option("--archive", help="Also create a .tar.gz next to the dist directory")
    ] = False,
    keep_source: Annotated[
        bool, typer.Option("--keep-source", help="Keep generated Rust source beside the dist")
    ] = False,
) -> None:
    """Generate, build, and package a portable MCP server binary."""
    result, resolved_base_url, render = _prepare_crate(
        input,
        base_url=base_url,
        name=name,
        transport=transport,
        core_path=core_path,
        compact_jsonapi=compact_jsonapi,
        kind=kind,
        include_deprecated=include_deprecated,
        tags=tags,
        read_only=read_only,
        operations=operations,
        output_schema=output_schema,
        tool_config=tool_config,
        proto_paths=proto_path,
    )
    dist_dir, archive_path, source_dir = package_with_temp_crate(
        render_fn=render,
        dist_dir=output,
        crate_name=name,
        base_url=resolved_base_url,
        transport=transport,
        target=target,
        archive=archive,
        keep_source=keep_source,
    )
    typer.echo(f"Packaged {len(result.tools)} tools into {dist_dir}")
    if archive_path:
        typer.echo(f"Archive: {archive_path}")
    if source_dir:
        typer.echo(f"Source: {source_dir}")


@app.command("version")
def version() -> None:
    """Print the generator version."""
    typer.echo(__version__)


if __name__ == "__main__":
    app()
