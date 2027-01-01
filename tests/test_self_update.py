"""asl.self_update の単体テスト。

外部通信を行わず、ローカル HTTP サーバーや差し替えで
バージョン比較・エラー境界・更新案内を確認する。
"""

from __future__ import annotations

import json
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer

import pytest

from asl import __version__
from asl.cli import main
from asl.self_update import (
    fetch_latest_tag,
    is_newer_version,
    parse_version,
    run_self_update,
)


class _JsonHandler(BaseHTTPRequestHandler):
    payload: bytes = b"{}"
    status: int = 200

    def do_GET(self) -> None:  # noqa: N802
        self.send_response(self.status)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(self.payload)

    def log_message(self, format: str, *args: object) -> None:  # noqa: A002
        return


def _serve_json(payload: bytes, status: int = 200):
    handler = type(
        "_Handler",
        (_JsonHandler,),
        {"payload": payload, "status": status},
    )
    server = HTTPServer(("127.0.0.1", 0), handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    url = f"http://127.0.0.1:{server.server_port}/latest"
    return server, url


def test_parse_and_compare_versions():
    assert parse_version("v2.71.0") == (2, 71, 0)
    assert parse_version("2.72.1-rc1") == (2, 72, 1)
    assert parse_version("invalid") is None

    assert is_newer_version("v2.72.0", "2.71.0") is True
    assert is_newer_version("v2.71.0", "2.71.0") is False
    assert is_newer_version("v2.70.9", "2.71.0") is False
    assert is_newer_version("nightly-2", "nightly-1") is True
    assert is_newer_version("vnightly", "nightly") is False


def test_fetch_latest_tag_success_and_errors():
    server, url = _serve_json(json.dumps({"tag_name": "v9.9.9"}).encode("utf-8"))
    try:
        assert fetch_latest_tag(url) == "v9.9.9"
    finally:
        server.shutdown()
        server.server_close()

    server, url = _serve_json(b'{"name": "no-tag"}')
    try:
        with pytest.raises(RuntimeError, match="tag_name"):
            fetch_latest_tag(url)
    finally:
        server.shutdown()
        server.server_close()

    server, url = _serve_json(b"not-json")
    try:
        with pytest.raises(RuntimeError, match="読み取れませんでした"):
            fetch_latest_tag(url)
    finally:
        server.shutdown()
        server.server_close()

    server, url = _serve_json(b"{}", status=503)
    try:
        with pytest.raises(RuntimeError, match="HTTP 503"):
            fetch_latest_tag(url)
    finally:
        server.shutdown()
        server.server_close()


def test_fetch_latest_tag_url_error():
    with pytest.raises(RuntimeError, match="通信エラー"):
        fetch_latest_tag("http://127.0.0.1:1/unreachable", timeout=1.0)


def test_run_self_update_already_latest(monkeypatch, capsys):
    server, url = _serve_json(
        json.dumps({"tag_name": f"v{__version__}"}).encode("utf-8")
    )
    try:
        monkeypatch.setenv("ASL_RELEASE_API_URL", url)
        assert run_self_update(check=True) == 0
        out = capsys.readouterr().out
        assert "すでに最新版です" in out
        assert __version__ in out

        assert run_self_update(check=False, runtime="rust") == 0
        out = capsys.readouterr().out
        assert "--runtime rust" in out
    finally:
        server.shutdown()
        server.server_close()


def test_run_self_update_newer_and_cli_dispatch(monkeypatch, capsys):
    server, url = _serve_json(json.dumps({"tag_name": "v9.9.9"}).encode("utf-8"))
    try:
        monkeypatch.setenv("ASL_RELEASE_API_URL", url)
        assert main(["self-update", "--check"]) == 0
        out = capsys.readouterr().out
        assert "9.9.9" in out
        assert "aurora-sauce-language" in out
        assert "自動上書き" not in out

        assert main(["self-update", "--runtime", "go"]) == 0
        out = capsys.readouterr().out
        assert "自動上書き" in out
        assert "install.sh" in out
        assert "install.ps1" in out
    finally:
        server.shutdown()
        server.server_close()


def test_run_self_update_reports_fetch_error(monkeypatch, capsys):
    monkeypatch.setenv("ASL_RELEASE_API_URL", "http://127.0.0.1:1/unreachable")
    assert run_self_update(check=True) == 1
    captured = capsys.readouterr()
    assert "最新バージョンの確認に失敗しました" in captured.err
    assert "Traceback" not in captured.err
