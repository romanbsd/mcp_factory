from pathlib import Path

import pytest
from google.protobuf import descriptor_pb2
from typer.testing import CliRunner

from mcp_gen.cli import app, detect_kind
from mcp_gen.composition import CompositionError, compose_generation_results
from mcp_gen.grpc import GrpcSchemaError, parse_grpc
from mcp_gen.openapi.parser import UnknownOperationError

runner = CliRunner()


@pytest.fixture
def proto(fixtures_dir: Path) -> Path:
    return fixtures_dir / "minimal.proto"


def _hints(tool) -> tuple:
    return tool.read_only, tool.destructive, tool.idempotent


def test_one_tool_per_callable_method(proto: Path) -> None:
    result = parse_grpc(proto)
    tools = {tool.name: tool for tool in result.tools}
    # Clashing names are qualified; streaming, deprecated and bare-scalar RPCs
    # are left out.
    assert list(tools) == ["Items_Get", "Delete", "Search", "Put", "Ping", "Archive_Get"]
    assert tools["Items_Get"].description == 'Gets an "item".\nFails if it does not exist.'
    assert tools["Archive_Get"].description == "gRPC test.v1.Archive.Get"
    assert tools["Archive_Get"].operation_id == "test.v1.Archive.Get"
    assert result.base_url == "https://items.example.com"


def test_hints_come_only_from_the_schema(proto: Path) -> None:
    tools = {tool.name: tool for tool in parse_grpc(proto).tools}
    assert _hints(tools["Items_Get"]) == (True, False, True)
    assert _hints(tools["Delete"]) == (False, True, True)
    assert _hints(tools["Search"]) == (True, False, True)
    assert _hints(tools["Put"]) == (None, None, True)
    assert _hints(tools["Archive_Get"]) == (None, None, None)


def test_filters(proto: Path) -> None:
    def names(**options) -> list[str]:
        return [tool.name for tool in parse_grpc(proto, **options).tools]

    assert names(read_only=True) == ["Get", "Search"]
    assert "Old" in names(include_deprecated=True)
    assert names(operations={"test.v1.Archive.*"}) == ["Get"]
    with pytest.raises(UnknownOperationError, match="test.v1.Nope"):
        names(operations={"test.v1.Nope", "test.v1.Items.*"})
    with pytest.raises(GrpcSchemaError, match="no unary RPC"):
        names(operations=set())


def test_descriptor_set_input_matches_proto_input(proto: Path, tmp_path: Path) -> None:
    compiled = parse_grpc(proto)
    files = descriptor_pb2.FileDescriptorSet.FromString(compiled.descriptor_set)
    assert not any(file.HasField("source_code_info") for file in files.file)

    path = tmp_path / "items.pb"
    path.write_bytes(compiled.descriptor_set)
    assert detect_kind(path) == detect_kind(proto) == "grpc"
    result = parse_grpc(path)
    assert [t.name for t in result.tools] == [t.name for t in compiled.tools]
    assert result.descriptor_set == compiled.descriptor_set


def test_unusable_input_is_rejected(proto: Path, tmp_path: Path) -> None:
    garbage = tmp_path / "bad.pb"
    garbage.write_bytes(b"\xff\xff")
    with pytest.raises(GrpcSchemaError, match="not a protobuf"):
        parse_grpc(garbage)

    files = descriptor_pb2.FileDescriptorSet.FromString(parse_grpc(proto).descriptor_set)
    alone = descriptor_pb2.FileDescriptorSet(file=[files.file[-1]])
    incomplete = tmp_path / "incomplete.pb"
    incomplete.write_bytes(alone.SerializeToString())
    with pytest.raises(GrpcSchemaError, match="--include_imports"):
        parse_grpc(incomplete)

    broken = tmp_path / "broken.proto"
    broken.write_text('syntax = "proto3"; import "missing.proto";')
    with pytest.raises(GrpcSchemaError, match="--proto-path"):
        parse_grpc(broken)


def test_missing_extra_names_the_install_command(
    proto: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setitem(__import__("sys").modules, "google.api", None)
    with pytest.raises(GrpcSchemaError, match=r"mcp-gen\[grpc\]"):
        parse_grpc(proto)


def test_composition_is_rejected(proto: Path) -> None:
    with pytest.raises(CompositionError, match="gRPC"):
        compose_generation_results([parse_grpc(proto)])


def _generate(proto: Path, output: Path, *options: str):
    return runner.invoke(
        app, ["generate", "--input", str(proto), "--output", str(output), *options]
    )


def test_tool_config_profiles_apply(proto: Path, tmp_path: Path) -> None:
    config = tmp_path / "tools.toml"
    config.write_text(
        '[profiles]\nread = ["test.v1.Items.Get"]\n[descriptions]\nGet = "Fetch it"\n'
    )
    result = _generate(proto, tmp_path / "out", "--tool-config", str(config), "--no-output-schema")
    assert result.exit_code == 0, result.output
    tools = (tmp_path / "out/src/tools.rs").read_text()
    assert '"Fetch it",\n            ("test.v1.Items", "Get"),\n            false,' in tools
    assert '("Get", &["read"])' in tools


def test_tool_config_rejects_schema_edits(proto: Path, tmp_path: Path) -> None:
    config = tmp_path / "tools.toml"
    config.write_text('cursor_param = "cursor"\n[profiles]\nread = ["test.v1.Items.Get"]\n')
    result = _generate(proto, tmp_path / "out", "--tool-config", str(config))
    assert result.exit_code != 0
