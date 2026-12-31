"""Turn a protobuf descriptor set (or a .proto file) into one tool per unary RPC.

JSON Schemas are deliberately not produced here: the generated crate derives
them from the embedded descriptors, so `mcp-factory-grpc` stays the only place
that knows the protobuf JSON mapping.
"""

from __future__ import annotations

import tempfile
from collections import Counter
from pathlib import Path

from mcp_gen.models import (
    GenerationResult,
    GrpcOperation,
    ResourceSpec,
    ToolSpec,
    glob_match,
    sanitize_tool_name,
    unique_name,
    verb_annotations,
)
from mcp_gen.openapi.parser import UnknownOperationError
from mcp_gen.resources import tool_index_json

# Field numbers in FileDescriptorProto and ServiceDescriptorProto, as used by
# SourceCodeInfo paths.
_FILE_SERVICE = 6
_SERVICE_METHOD = 2
# Well-known request types whose JSON form is still an object. MCP arguments are
# always an object, so an RPC taking any other well-known type cannot be called.
_WELL_KNOWN_OBJECTS = {"Any", "Empty", "Struct"}


class GrpcSchemaError(ValueError):
    """The protobuf input is unusable or its tooling is not installed."""


def parse_grpc(
    path: Path,
    *,
    proto_paths: list[Path] | None = None,
    include_deprecated: bool = False,
    operations: set[str] | None = None,
    read_only: bool = False,
) -> GenerationResult:
    try:
        # Importing the annotation modules registers their extensions, so they
        # are decoded instead of being kept as unknown fields.
        from google.api import annotations_pb2, client_pb2
        from google.protobuf import descriptor_pb2
        from google.protobuf.message import DecodeError
    except ImportError as error:
        raise GrpcSchemaError(
            'gRPC schemas need extra packages; run: pip install "mcp-gen[grpc]"'
        ) from error

    data = _compile(path, proto_paths) if path.suffix == ".proto" else path.read_bytes()
    try:
        files = descriptor_pb2.FileDescriptorSet.FromString(data)
    except DecodeError as error:
        raise GrpcSchemaError(f"{path} is not a protobuf FileDescriptorSet") from error
    _check_imports(files)

    selected = []
    hosts = set()
    matched: set[str] = set()
    for file in files.file:
        comments = _comments(file)
        for service_index, service in enumerate(file.service):
            service_name = ".".join(filter(None, (file.package, service.name)))
            for method_index, method in enumerate(service.method):
                if method.options.deprecated and not include_deprecated:
                    continue
                if method.client_streaming or method.server_streaming:
                    continue
                if not _takes_object(method.input_type):
                    continue
                hints = _hints(method, annotations_pb2.http)
                if read_only and hints.get("read_only") is not True:
                    continue
                operation_id = f"{service_name}.{method.name}"
                if operations is not None:
                    hits = {p for p in operations if glob_match(operation_id, p)}
                    if not hits:
                        continue
                    matched |= hits
                comment = comments.get((service_index, method_index))
                selected.append((service.name, service_name, method.name, comment, hints))
                if host := service.options.Extensions[client_pb2.default_host]:
                    hosts.add(host)

    if operations is not None and operations - matched:
        raise UnknownOperationError(
            "Unknown or filtered operation(s): " + ", ".join(sorted(operations - matched))
        )
    if not selected:
        raise GrpcSchemaError(f"{path} has no unary RPC to generate a tool for")

    # Method names are unique per service only; qualify the ones that clash.
    counts = Counter(method for _, _, method, _, _ in selected)
    seen: set[str] = set()
    tools = []
    for short_service, service_name, method, comment, hints in selected:
        name = method if counts[method] == 1 else f"{short_service}_{method}"
        tools.append(
            ToolSpec(
                name=unique_name(sanitize_tool_name(name), seen),
                description=comment or f"gRPC {service_name}.{method}",
                input_schema={},
                execution_kind="grpc",
                grpc=GrpcOperation(service=service_name, method=method),
                operation_id=f"{service_name}.{method}",
                **hints,
            )
        )

    # Comments have been read; the runtime has no use for them.
    for file in files.file:
        file.ClearField("source_code_info")
    return GenerationResult(
        tools=tools,
        resources=[
            ResourceSpec(
                uri="meta://tools",
                name="tools",
                description="Generated tool index",
                mime_type="application/json",
                content=tool_index_json(tools),
            )
        ],
        schema_kind="grpc",
        base_url=f"https://{hosts.pop()}" if len(hosts) == 1 else None,
        descriptor_set=files.SerializeToString(deterministic=True),
    )


def _compile(path: Path, proto_paths: list[Path] | None) -> bytes:
    """Compile a .proto file and its imports with the protoc in grpcio-tools."""
    try:
        import grpc_tools
        from google.api import annotations_pb2
        from grpc_tools import protoc
    except ImportError as error:
        raise GrpcSchemaError(
            'compiling .proto files needs extra packages; run: pip install "mcp-gen[grpc]"'
        ) from error

    roots = [
        *(proto_paths or [path.parent]),
        # Bundled google/api/*.proto and google/protobuf/*.proto.
        Path(annotations_pb2.__file__).parents[2],
        Path(grpc_tools.__file__).parent / "_proto",
    ]
    with tempfile.TemporaryDirectory(prefix="mcp-gen-") as tmp:
        output = Path(tmp) / "descriptors.pb"
        status = protoc.main(
            [
                "protoc",
                *(f"--proto_path={root}" for root in roots),
                "--include_imports",
                "--include_source_info",
                f"--descriptor_set_out={output}",
                str(path),
            ]
        )
        if status != 0:
            raise GrpcSchemaError(
                f"protoc could not compile {path} (details above); "
                "use --proto-path to set the directories that imports are relative to"
            )
        return output.read_bytes()


def _check_imports(files) -> None:
    """The runtime needs every imported file; fail here, not at server start."""
    present = {file.name for file in files.file}
    missing = sorted({dep for file in files.file for dep in file.dependency} - present)
    if missing:
        raise GrpcSchemaError(
            f"descriptor set lacks imported file(s): {', '.join(missing)}; "
            "rebuild it with protoc --include_imports"
        )


def _comments(file) -> dict[tuple[int, int], str]:
    """Leading comments of RPCs, keyed by (service index, method index)."""
    comments = {}
    for location in file.source_code_info.location:
        path = location.path
        if len(path) == 4 and (path[0], path[2]) == (_FILE_SERVICE, _SERVICE_METHOD):
            lines = (line.strip() for line in location.leading_comments.splitlines())
            if text := "\n".join(lines).strip():
                comments[path[1], path[3]] = text
    return comments


def _takes_object(input_type: str) -> bool:
    package, _, name = input_type.lstrip(".").rpartition(".")
    return package != "google.protobuf" or name in _WELL_KNOWN_OBJECTS


def _hints(method, http_extension) -> dict[str, bool]:
    """Behavioral hints the schema states; anything else stays unset."""
    hints: dict[str, bool] = {}
    verb = method.options.Extensions[http_extension].WhichOneof("pattern")
    if verb and verb != "custom":
        hints = verb_annotations(verb)
    options = method.options
    if options.idempotency_level == options.NO_SIDE_EFFECTS:
        hints = verb_annotations("GET")
    elif options.idempotency_level == options.IDEMPOTENT:
        hints["idempotent"] = True
    return hints
