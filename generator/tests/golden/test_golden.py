import os
import re
import subprocess
from pathlib import Path
from shutil import which

import pytest

from mcp_gen.cli import app
from typer.testing import CliRunner

runner = CliRunner()
FIXTURES = Path(__file__).resolve().parents[1] / "fixtures"
CORE_PATH_RE = re.compile(r'(mcp-factory-(?:core|grpc)) = \{ path = "[^"]+" \}')
CASES = [("minimal-openapi.yaml", "minimal-openapi"), ("minimal.proto", "minimal-grpc")]


def _normalize_cargo_toml(text: str) -> str:
    return CORE_PATH_RE.sub(
        lambda match: f'{match[1]} = {{ path = "<{match[1][12:].upper()}>" }}', text
    )


def _generate(tmp_path: Path, fixture: str, name: str) -> Path:
    output = tmp_path / name
    result = runner.invoke(
        app,
        [
            "generate",
            "--input",
            str(FIXTURES / fixture),
            "--output",
            str(output),
            "--base-url",
            "http://127.0.0.1:9",
            "--name",
            name,
        ],
    )
    assert result.exit_code == 0, result.output
    return output


@pytest.mark.skipif(which("cargo") is None, reason="cargo not installed")
def test_generated_openapi_crate_checks(tmp_path: Path) -> None:
    output = _generate(tmp_path, "minimal-openapi.yaml", "minimal-mcp")
    proc = subprocess.run(
        ["cargo", "check"],
        cwd=output,
        capture_output=True,
        text=True,
        check=False,
    )
    assert proc.returncode == 0, proc.stdout + proc.stderr


@pytest.mark.parametrize(("fixture", "golden"), CASES)
def test_golden(tmp_path: Path, fixture: str, golden: str) -> None:
    output = _generate(tmp_path, fixture, "minimal-mcp")
    golden_dir = Path(__file__).resolve().parents[1] / "golden" / golden
    if os.environ.get("UPDATE_GOLDEN") == "1":
        golden_dir.mkdir(parents=True, exist_ok=True)
        for name in ("tools.rs", "resources.rs", "Cargo.toml"):
            if name == "Cargo.toml":
                # The core path is machine/tmp-specific; store the normalized
                # placeholder so the golden file is stable across checkouts.
                content = _normalize_cargo_toml((output / name).read_text())
            else:
                content = (output / "src" / name).read_text()
            (golden_dir / name).write_text(content)
        return

    for name in ("tools.rs", "resources.rs", "Cargo.toml"):
        generated = (
            (output / "src" / name).read_text()
            if name != "Cargo.toml"
            else (output / name).read_text()
        )
        expected = (golden_dir / name).read_text()
        if name == "Cargo.toml":
            generated = _normalize_cargo_toml(generated)
            expected = _normalize_cargo_toml(expected)
        assert generated == expected
