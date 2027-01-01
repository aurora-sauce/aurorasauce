"""asl の更新確認（self-update）モジュール。

Python 版は PyPI / pip 管理環境を安全に保つため、本体を上書きせずに
GitHub Releases の最新版と照合し、適切な更新コマンドを案内する。
単体バイナリ（asl-go / asl-rust）では各ランタイムのネイティブ実装が
SHA-256 検証付きで実行ファイルを差し替える。
"""

from __future__ import annotations

import json
import os
import re
import sys
import urllib.error
import urllib.request

from . import __version__

DEFAULT_REPO = "aurora-sauce/aurorasauce"
DEFAULT_API_URL = f"https://api.github.com/repos/{DEFAULT_REPO}/releases/latest"
_VERSION_RE = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)(?:[-+].*)?$")


def parse_version(raw: str) -> tuple[int, int, int] | None:
    """🔖 バージョン文字列（例: v2.71.0）を比較可能な数値タプルへ変換する。"""
    match = _VERSION_RE.match(raw.strip())
    if not match:
        return None
    return (int(match.group(1)), int(match.group(2)), int(match.group(3)))


def is_newer_version(latest: str, current: str) -> bool:
    """🔍 latest が current より新しい版かを判定する。"""
    latest_tuple = parse_version(latest)
    current_tuple = parse_version(current)
    if latest_tuple is not None and current_tuple is not None:
        return latest_tuple > current_tuple
    return latest.strip().lstrip("v") != current.strip().lstrip("v")


def fetch_latest_tag(
    api_url: str | None = None,
    *,
    timeout: float = 15.0,
) -> str:
    """🌐 GitHub Releases API から最新リリースのタグ名を取得する。"""
    url = api_url or os.environ.get("ASL_RELEASE_API_URL") or DEFAULT_API_URL
    request = urllib.request.Request(
        url,
        headers={
            "Accept": "application/vnd.github+json",
            "User-Agent": f"asl-self-update/{__version__}",
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            payload = json.loads(response.read().decode("utf-8"))
    except urllib.error.HTTPError as error:
        raise RuntimeError(
            f"最新バージョンの確認に失敗しました（HTTP {error.code}）"
        ) from error
    except urllib.error.URLError as error:
        raise RuntimeError(
            f"最新バージョンの確認に失敗しました（通信エラー: {error.reason}）"
        ) from error
    except (UnicodeDecodeError, json.JSONDecodeError, OSError) as error:
        raise RuntimeError(
            f"最新バージョンの応答を読み取れませんでした（{error}）"
        ) from error

    tag = payload.get("tag_name") if isinstance(payload, dict) else None
    if not isinstance(tag, str) or not tag.strip():
        raise RuntimeError("最新バージョンの情報（tag_name）が見つかりません")
    return tag.strip()


def _format_update_hint(runtime: str | None) -> str:
    """💡 利用形態に応じた更新コマンドの案内文を組み立てる。"""
    lines = [
        "Python 版を更新するには次を実行してください:",
        "  python -m pip install -U aurora-sauce-language",
    ]
    if runtime in ("go", "rust"):
        lines.extend(
            [
                f"単体バイナリ（{runtime} 版）へ切り替える場合:",
                "  macOS / Linux: "
                "curl -fsSL "
                f"https://raw.githubusercontent.com/{DEFAULT_REPO}/main/install.sh"
                f" | sh -s -- --runtime {runtime}",
                "  Windows:       "
                "& ([scriptblock]::Create((irm "
                f"https://raw.githubusercontent.com/{DEFAULT_REPO}/main/install.ps1"
                f"))) -Runtime {runtime}",
            ]
        )
    return "\n".join(lines)


def run_self_update(
    *,
    check: bool = False,
    runtime: str | None = None,
) -> int:
    """🚀 最新版を確認し、Python 版向けの更新案内を表示する。"""
    try:
        latest_tag = fetch_latest_tag()
    except RuntimeError as error:
        print(f"❌ {error}", file=sys.stderr)
        return 1

    latest_version = latest_tag.lstrip("v")
    if not is_newer_version(latest_tag, __version__):
        print(f"✅ すでに最新版です（asl {__version__}）")
        if not check and runtime in ("go", "rust"):
            print(_format_update_hint(runtime))
        return 0

    print(
        f"🆕 新しいバージョンが利用可能です: asl {__version__} → {latest_version}"
    )
    if not check:
        print(
            "💡 Python 版は pip 等の管理環境を壊さないため自動上書きを行いません。"
        )
    print(_format_update_hint(runtime))
    return 0
