#!/usr/bin/env python3
"""Markdown の相対リンク切れを検査する（標準ライブラリのみ）。

リポジトリ内の全 `.md` を走査し、相対パスリンクの参照先が実在するか
確かめる。外部 URL（http / https / mailto）と同一ページ内アンカーは
対象外。コードブロック・インラインコード内の記述はリンクとして
扱わない。CI のドキュメントジョブと手元確認の両方で使う。

使い方: python scripts/check_links.py
"""
from __future__ import annotations

import contextlib
import re
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[1]
# 💡 [text](target) と ![alt](target) の両方。target 内の空白は
#    タイトル付きリンク（"..."）として切り分ける。
LINK_RE = re.compile(r"!?\[[^\]]*\]\(\s*([^)\s]+)(?:\s+\"[^\"]*\")?\s*\)")
FENCE_RE = re.compile(r"^\s*(```|~~~)")
INLINE_CODE_RE = re.compile(r"`[^`]*`")


def _configure_streams() -> None:
    # ⚙️ Windows コンソールでも日本語メッセージで落ちないようにする。
    for stream in (sys.stdout, sys.stderr):
        with contextlib.suppress(AttributeError, ValueError, OSError):
            stream.reconfigure(encoding="utf-8", errors="replace")


def iter_markdown_files() -> list[Path]:
    """検査対象の Markdown を返す（生成物・仮想環境は除く）。"""
    skip = {".git", ".venv", ".venv-lock", "dist", "build", "__pycache__"}
    return sorted(
        path
        for path in ROOT.rglob("*.md")
        if not skip.intersection(path.relative_to(ROOT).parts)
    )


def broken_links(path: Path) -> list[tuple[int, str]]:
    """1 ファイル分のリンク切れ（行番号, 参照先）を返す。"""
    broken: list[tuple[int, str]] = []
    in_fence = False
    text = path.read_text(encoding="utf-8", errors="replace")
    for lineno, line in enumerate(text.splitlines(), start=1):
        if FENCE_RE.match(line):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        line = INLINE_CODE_RE.sub("", line)
        for match in LINK_RE.finditer(line):
            target = match.group(1).strip("<>")
            if target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            # 💡 アンカーとクエリは実在確認の対象から外す。
            rel = unquote(target.split("#", 1)[0].split("?", 1)[0])
            if not rel:
                continue
            if not (path.parent / rel).exists():
                broken.append((lineno, target))
    return broken


def main() -> int:
    """全 Markdown を検査し、リンク切れがあれば失敗する。"""
    _configure_streams()
    files = iter_markdown_files()
    total = 0
    for path in files:
        for lineno, target in broken_links(path):
            total += 1
            print(f"❌ {path.relative_to(ROOT)}:{lineno}: {target}")
    if total:
        print(f"❌ リンク切れ {total} 件（検査 {len(files)} ファイル）")
        return 1
    print(f"✅ リンク切れなし（検査 {len(files)} ファイル）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
