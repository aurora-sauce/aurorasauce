"""scripts/generate_manifests.py の単体テスト。"""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "generate_manifests.py"
SPEC = importlib.util.spec_from_file_location("generate_manifests", SCRIPT)
assert SPEC is not None and SPEC.loader is not None
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)

SAMPLE_SUMS = "\n".join(
    [
        f"{'a' * 64}  asl-go-darwin-arm64",
        f"{'b' * 64}  asl-go-linux-amd64",
        f"{'c' * 64}  asl-go-linux-arm64",
        f"{'d' * 64}  asl-go-windows-amd64.exe",
        f"{'1' * 64}  asl-rust-darwin-arm64",
        f"{'2' * 64} *asl-rust-linux-amd64",
        f"{'3' * 64}  asl-rust-linux-arm64",
        f"{'4' * 64}  asl-rust-windows-amd64.exe",
    ]
)


def test_parse_checksums_handles_binary_marker():
    parsed = MOD.parse_checksums("# comment\n\n" + SAMPLE_SUMS)
    assert parsed["asl-go-darwin-arm64"] == "a" * 64
    assert parsed["asl-rust-linux-amd64"] == "2" * 64
    assert len(parsed) == 8


def test_generate_manifests_writes_homebrew_and_scoop(tmp_path):
    sums_file = tmp_path / "SHA256SUMS"
    sums_file.write_text(SAMPLE_SUMS, encoding="utf-8")
    out_dir = tmp_path / "out"

    code = MOD.main(
        [
            "--version",
            "2.71.0",
            "--checksums",
            str(sums_file),
            "--out-dir",
            str(out_dir),
        ]
    )
    assert code == 0

    asl_rb = (out_dir / "homebrew" / "asl.rb").read_text(encoding="utf-8")
    assert "class Asl < Formula" in asl_rb
    assert 'sha256 "' + "a" * 64 + '"' in asl_rb
    assert 'bin.install binary => "asl"' in asl_rb

    rust_rb = (out_dir / "homebrew" / "asl-rust.rb").read_text(encoding="utf-8")
    assert "class AslRust < Formula" in rust_rb
    assert 'sha256 "' + "2" * 64 + '"' in rust_rb
    assert 'bin.install binary => "asl-rust"' in rust_rb

    asl_json = json.loads(
        (out_dir / "scoop" / "asl.json").read_text(encoding="utf-8")
    )
    assert asl_json["version"] == "2.71.0"
    assert asl_json["architecture"]["64bit"]["hash"] == "d" * 64
    assert asl_json["bin"] == [["asl-go-windows-amd64.exe", "asl"]]

    rust_json = json.loads(
        (out_dir / "scoop" / "asl-rust.json").read_text(encoding="utf-8")
    )
    assert rust_json["architecture"]["64bit"]["hash"] == "4" * 64
    assert rust_json["bin"] == [["asl-rust-windows-amd64.exe", "asl-rust"]]


def test_generate_manifests_fails_when_checksum_missing(tmp_path):
    sums_file = tmp_path / "SHA256SUMS"
    sums_file.write_text(f"{'a' * 64}  asl-go-darwin-arm64\n", encoding="utf-8")

    code = MOD.main(
        [
            "--version",
            "2.71.0",
            "--checksums",
            str(sums_file),
            "--out-dir",
            str(tmp_path / "out"),
        ]
    )
    assert code == 1


def test_render_rejects_unknown_runtime():
    with pytest.raises(ValueError, match="未対応のランタイム"):
        MOD.render_homebrew_formula(
            version="2.71.0",
            repo=MOD.DEFAULT_REPO,
            runtime="python",
            checksums={},
        )
    with pytest.raises(ValueError, match="未対応のランタイム"):
        MOD.render_scoop_manifest(
            version="2.71.0",
            repo=MOD.DEFAULT_REPO,
            runtime="python",
            checksums={},
        )
