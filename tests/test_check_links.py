"""scripts/check_links.py の相対リンク検査を検証するテスト。"""

import importlib.util
from pathlib import Path

_ROOT = Path(__file__).resolve().parents[1]
_spec = importlib.util.spec_from_file_location(
    "check_links", _ROOT / "scripts" / "check_links.py"
)
assert _spec is not None and _spec.loader is not None
check_links = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(check_links)


def test_repository_markdown_has_no_broken_links():
    for path in check_links.iter_markdown_files():
        assert check_links.broken_links(path) == [], path


def test_broken_relative_link_is_reported(tmp_path):
    doc = tmp_path / "doc.md"
    doc.write_text("[無い](missing.md)\n[有る](doc.md)\n", encoding="utf-8")
    assert check_links.broken_links(doc) == [(1, "missing.md")]


def test_external_anchor_and_code_are_ignored(tmp_path):
    doc = tmp_path / "doc.md"
    doc.write_text(
        "[外部](https://example.com/x.md)\n"
        "[同一ページ](#見出し)\n"
        "`[コード内](missing.md)`\n"
        "```\n[ブロック内](missing.md)\n```\n",
        encoding="utf-8",
    )
    assert check_links.broken_links(doc) == []
