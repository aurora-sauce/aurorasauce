#!/usr/bin/env python3
"""SHA256SUMS から Homebrew Formula / Scoop マニフェストを生成する。

標準ライブラリのみで動作し、リリースワークフロー（release.yml）や
手元でのパッケージマネージャ配布準備でそのまま利用できる。

使い方:
    python scripts/generate_manifests.py \\
        --version 2.71.0 \\
        --checksums dist/SHA256SUMS \\
        --out-dir packaging
"""

from __future__ import annotations

import argparse
import contextlib
import json
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_REPO = "aurora-sauce/aurorasauce"
DEFAULT_HOMEPAGE = "https://aurorasauce.vercel.app"
DESCRIPTION = "A small, cooking-themed programming language for learning"


def _configure_streams() -> None:
    # ⚙️ Windows コンソールでも絵文字や日本語で落ちないよう UTF-8 にそろえる。
    for stream in (sys.stdin, sys.stdout, sys.stderr):
        with contextlib.suppress(AttributeError, ValueError, OSError):
            stream.reconfigure(encoding="utf-8", errors="replace")


def read_project_version() -> str:
    """📦 pyproject.toml からプロジェクトの現在版を読む。"""
    with open(ROOT / "pyproject.toml", "rb") as stream:
        return str(tomllib.load(stream)["project"]["version"])


def parse_checksums(text: str) -> dict[str, str]:
    """🔒 SHA256SUMS の各行を {ファイル名: 小文字SHA256} へ変換する。"""
    result: dict[str, str] = {}
    for line in text.splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        parts = stripped.split(None, 1)
        if len(parts) != 2:
            continue
        digest, raw_name = parts
        name = raw_name.lstrip("*").strip()
        if len(digest) == 64 and name:
            result[name] = digest.lower()
    return result


def _require_hash(checksums: dict[str, str], asset: str) -> str:
    if asset not in checksums:
        raise ValueError(f"SHA256SUMS に {asset} が見つかりません")
    return checksums[asset]


def render_homebrew_formula(
    *,
    version: str,
    repo: str,
    runtime: str,
    checksums: dict[str, str],
) -> str:
    """🍺 Homebrew Formula（asl.rb / asl-rust.rb）の本文を生成する。"""
    if runtime == "go":
        class_name = "Asl"
        bin_name = "asl"
        desc = DESCRIPTION
    elif runtime == "rust":
        class_name = "AslRust"
        bin_name = "asl-rust"
        desc = f"{DESCRIPTION} (Rust runtime)"
    else:
        raise ValueError(f"未対応のランタイムです: {runtime}")

    tag = f"v{version.lstrip('v')}"
    base = f"https://github.com/{repo}/releases/download/{tag}"

    darwin_arm = f"asl-{runtime}-darwin-arm64"
    linux_arm = f"asl-{runtime}-linux-arm64"
    linux_amd = f"asl-{runtime}-linux-amd64"

    sha_darwin_arm = _require_hash(checksums, darwin_arm)
    sha_linux_arm = _require_hash(checksums, linux_arm)
    sha_linux_amd = _require_hash(checksums, linux_amd)

    return f'''# 📌 scripts/generate_manifests.py で自動生成（手編集時は再生成に注意）
class {class_name} < Formula
  desc "{desc}"
  homepage "{DEFAULT_HOMEPAGE}"
  version "{version.lstrip('v')}"
  license "Apache-2.0"

  on_macos do
    on_arm do
      url "{base}/{darwin_arm}"
      sha256 "{sha_darwin_arm}"
    end
  end

  on_linux do
    on_arm do
      url "{base}/{linux_arm}"
      sha256 "{sha_linux_arm}"
    end

    on_intel do
      url "{base}/{linux_amd}"
      sha256 "{sha_linux_amd}"
    end
  end

  def install
    binary = if OS.mac?
      "{darwin_arm}"
    elsif Hardware::CPU.arm?
      "{linux_arm}"
    else
      "{linux_amd}"
    end
    bin.install binary => "{bin_name}"
  end

  test do
    assert_match "asl #{{version}}", shell_output("#{{bin}}/{bin_name} --version")
  end
end
'''


def render_scoop_manifest(
    *,
    version: str,
    repo: str,
    runtime: str,
    checksums: dict[str, str],
) -> str:
    """🪣 Scoop マニフェスト（asl.json / asl-rust.json）の本文を生成する。"""
    if runtime == "go":
        bin_alias = "asl"
        description = DESCRIPTION
    elif runtime == "rust":
        bin_alias = "asl-rust"
        description = f"{DESCRIPTION} (Rust runtime)"
    else:
        raise ValueError(f"未対応のランタイムです: {runtime}")

    clean_version = version.lstrip("v")
    asset = f"asl-{runtime}-windows-amd64.exe"
    sha256 = _require_hash(checksums, asset)
    base = f"https://github.com/{repo}/releases/download/v{clean_version}"

    manifest = {
        "version": clean_version,
        "description": description,
        "homepage": DEFAULT_HOMEPAGE,
        "license": "Apache-2.0",
        "architecture": {
            "64bit": {
                "url": f"{base}/{asset}",
                "hash": sha256,
            }
        },
        "bin": [[asset, bin_alias]],
        "checkver": {
            "github": f"https://github.com/{repo}",
        },
        "autoupdate": {
            "architecture": {
                "64bit": {
                    "url": (
                        f"https://github.com/{repo}/releases/download/"
                        f"v$version/{asset}"
                    ),
                    "hash": {
                        "url": "$baseurl/SHA256SUMS",
                    },
                }
            }
        },
    }
    return json.dumps(manifest, indent=2, ensure_ascii=False) + "\n"


def generate_manifests(
    *,
    version: str,
    checksums: dict[str, str],
    out_dir: Path,
    repo: str = DEFAULT_REPO,
    runtime: str = "all",
) -> list[Path]:
    """📦 指定された出力先へ Homebrew Formula と Scoop マニフェストを書く。"""
    runtimes = ("go", "rust") if runtime == "all" else (runtime,)
    homebrew_dir = out_dir / "homebrew"
    scoop_dir = out_dir / "scoop"
    homebrew_dir.mkdir(parents=True, exist_ok=True)
    scoop_dir.mkdir(parents=True, exist_ok=True)

    written: list[Path] = []
    for rt in runtimes:
        stem = "asl" if rt == "go" else "asl-rust"
        formula_path = homebrew_dir / f"{stem}.rb"
        formula_path.write_text(
            render_homebrew_formula(
                version=version,
                repo=repo,
                runtime=rt,
                checksums=checksums,
            ),
            encoding="utf-8",
            newline="\n",
        )
        written.append(formula_path)

        scoop_path = scoop_dir / f"{stem}.json"
        scoop_path.write_text(
            render_scoop_manifest(
                version=version,
                repo=repo,
                runtime=rt,
                checksums=checksums,
            ),
            encoding="utf-8",
            newline="\n",
        )
        written.append(scoop_path)
    return written


def main(argv: list[str] | None = None) -> int:
    _configure_streams()
    parser = argparse.ArgumentParser(
        description="SHA256SUMS から Homebrew / Scoop 用マニフェストを生成する"
    )
    parser.add_argument(
        "--version",
        default=None,
        help="対象バージョン（省略時は pyproject.toml の version）",
    )
    parser.add_argument(
        "--checksums",
        required=True,
        type=Path,
        help="SHA256SUMS ファイルのパス",
    )
    parser.add_argument(
        "--out-dir",
        default=ROOT / "packaging",
        type=Path,
        help="出力先ディレクトリ（既定: packaging）",
    )
    parser.add_argument(
        "--repo",
        default=DEFAULT_REPO,
        help=f"GitHub リポジトリ（既定: {DEFAULT_REPO}）",
    )
    parser.add_argument(
        "--runtime",
        choices=("go", "rust", "all"),
        default="all",
        help="生成対象のランタイム（既定: all）",
    )
    args = parser.parse_args(argv)

    version = args.version or read_project_version()
    checksum_text = args.checksums.read_text(encoding="utf-8")
    checksums = parse_checksums(checksum_text)

    try:
        written = generate_manifests(
            version=version,
            checksums=checksums,
            out_dir=args.out_dir,
            repo=args.repo,
            runtime=args.runtime,
        )
    except ValueError as error:
        print(f"❌ {error}", file=sys.stderr)
        return 1

    print("✅ マニフェストを生成しました:")
    for path in written:
        print(f"  - {path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
