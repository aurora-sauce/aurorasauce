#!/bin/sh
# 📌 Aurora Sauce Language（asl）ワンラインインストーラー（macOS / Linux）
# 💡 GitHub Release から単体バイナリを取得し、SHA256SUMS を検証してから配置します。
#
# 使い方:
#   curl -fsSL https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.sh | sh
#   curl -fsSL https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.sh | sh -s -- --runtime rust
#
# 主なオプション / 環境変数:
#   --runtime go|rust      (ASL_RUNTIME, 既定: go)
#   --version latest|vX.Y  (ASL_VERSION, 既定: latest)
#   --install-dir DIR      (ASL_INSTALL_DIR, 既定: /usr/local/bin または ~/.local/bin)
#   --dry-run              取得先・配置先を表示するだけで終了する
#   --uninstall            配置済みの asl を削除する
#   -h, --help             使い方を表示する
set -eu

REPO="${ASL_REPO:-aurora-sauce/aurorasauce}"
RUNTIME="${ASL_RUNTIME:-go}"
VERSION="${ASL_VERSION:-latest}"
INSTALL_DIR="${ASL_INSTALL_DIR:-}"
BASE_URL="${ASL_BASE_URL:-}"
BIN_NAME="asl"
DRY_RUN=0
UNINSTALL=0

say_info() {
    printf '%s\n' "$*"
}

say_err() {
    printf '❌ %s\n' "$*" >&2
}

show_help() {
    cat <<'EOF'
🍅 Aurora Sauce Language（asl）インストーラー

オプション:
  --runtime <go|rust>      導入する単体バイナリ（既定: go）
  --version <latest|vX.Y>  導入する版（既定: latest）
  --install-dir <DIR>      配置先ディレクトリ
  --dry-run                ダウンロードせず確認内容だけ表示する
  --uninstall              配置済みの asl を削除する
  -h, --help               このヘルプを表示する

環境変数:
  ASL_RUNTIME      --runtime と同じ
  ASL_VERSION      --version と同じ
  ASL_INSTALL_DIR  --install-dir と同じ
  ASL_REPO         配布元リポジトリ（既定: aurora-sauce/aurorasauce）
  ASL_BASE_URL     ダウンロード元のベース URL（テスト・ミラー用）
EOF
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --runtime)
            if [ "$#" -lt 2 ]; then
                say_err "--runtime には go または rust を指定してください。"
                exit 1
            fi
            RUNTIME="$2"
            shift 2
            ;;
        --runtime=*)
            RUNTIME="${1#--runtime=}"
            shift
            ;;
        --version)
            if [ "$#" -lt 2 ]; then
                say_err "--version には latest または vX.Y.Z を指定してください。"
                exit 1
            fi
            VERSION="$2"
            shift 2
            ;;
        --version=*)
            VERSION="${1#--version=}"
            shift
            ;;
        --install-dir)
            if [ "$#" -lt 2 ]; then
                say_err "--install-dir には配置先ディレクトリを指定してください。"
                exit 1
            fi
            INSTALL_DIR="$2"
            shift 2
            ;;
        --install-dir=*)
            INSTALL_DIR="${1#--install-dir=}"
            shift
            ;;
        --dry-run)
            DRY_RUN=1
            shift
            ;;
        --uninstall)
            UNINSTALL=1
            shift
            ;;
        -h|--help)
            show_help
            exit 0
            ;;
        *)
            say_err "不明なオプションです: ${1}（--help で使い方を確認できます）"
            exit 1
            ;;
    esac
done

case "$RUNTIME" in
    go|rust) ;;
    *)
        say_err "未対応のランタイムです: ${RUNTIME}（go または rust を指定してください）"
        exit 1
        ;;
esac

# 💡 バージョン表記の妥当性を確認する（latest または v?X.Y.Z）
if [ "$VERSION" != "latest" ]; then
    case "$VERSION" in
        v*) NORMALIZED_VER="$VERSION" ;;
        *) NORMALIZED_VER="v$VERSION" ;;
    esac
    printf '%s\n' "$NORMALIZED_VER" | grep -Eq '^v[0-9]+\.[0-9]+\.[0-9]+([.-][0-9A-Za-z.]+)?$' || {
        say_err "不正なバージョン形式です: ${VERSION}（latest または vX.Y.Z を指定してください）"
        exit 1
    }
    VERSION="$NORMALIZED_VER"
fi

# 💡 既定の配置先を決める（書込みできるなら /usr/local/bin、なければ ~/.local/bin）
choose_install_dir() {
    if [ -n "$INSTALL_DIR" ]; then
        printf '%s' "$INSTALL_DIR"
        return
    fi
    if [ -d /usr/local/bin ] && [ -w /usr/local/bin ]; then
        printf '%s' "/usr/local/bin"
        return
    fi
    printf '%s' "${HOME}/.local/bin"
}

TARGET_DIR="$(choose_install_dir)"
TARGET_PATH="${TARGET_DIR}/${BIN_NAME}"

if [ "$UNINSTALL" -eq 1 ]; then
    if [ ! -e "$TARGET_PATH" ]; then
        say_err "削除対象が見つかりません: $TARGET_PATH"
        exit 1
    fi
    if [ "$DRY_RUN" -eq 1 ]; then
        say_info "🔍 [dry-run] 削除予定: $TARGET_PATH"
        exit 0
    fi
    rm -f "$TARGET_PATH"
    say_info "🗑️  $TARGET_PATH を削除しました。"
    exit 0
fi

# 💡 OS とアーキテクチャを検出し、配布アセット名へ対応付ける
detect_os() {
    os_raw="$(uname -s)"
    case "$os_raw" in
        Linux) printf '%s' "linux" ;;
        Darwin) printf '%s' "darwin" ;;
        *)
            say_err "未対応の OS です: ${os_raw}（Windows では install.ps1 を使用してください）"
            exit 1
            ;;
    esac
}

detect_arch() {
    arch_raw="$(uname -m)"
    case "$arch_raw" in
        x86_64|amd64) printf '%s' "amd64" ;;
        aarch64|arm64) printf '%s' "arm64" ;;
        *)
            say_err "未対応のアーキテクチャです: $arch_raw"
            exit 1
            ;;
    esac
}

OS="$(detect_os)"
ARCH="$(detect_arch)"

# 💡 配布済み 4 プラットフォーム（linux/amd64, linux/arm64, darwin/arm64, windows/amd64）
case "${OS}-${ARCH}" in
    linux-amd64|linux-arm64|darwin-arm64) ;;
    *)
        say_err "${OS}/${ARCH} 向けの単体バイナリは現在配布していません。"
        say_err "代わりに PyPI から導入してください: python3 -m pip install aurora-sauce-language"
        exit 1
        ;;
esac

ASSET="asl-${RUNTIME}-${OS}-${ARCH}"

# 💡 ダウンロード元 URL（ASL_BASE_URL があればそのまま使う）
if [ -n "$BASE_URL" ]; then
    DOWNLOAD_BASE="${BASE_URL%/}"
elif [ "$VERSION" = "latest" ]; then
    DOWNLOAD_BASE="https://github.com/${REPO}/releases/latest/download"
else
    case "$VERSION" in
        v*) TAG="$VERSION" ;;
        *) TAG="v${VERSION}" ;;
    esac
    DOWNLOAD_BASE="https://github.com/${REPO}/releases/download/${TAG}"
fi

ASSET_URL="${DOWNLOAD_BASE}/${ASSET}"
SUMS_URL="${DOWNLOAD_BASE}/SHA256SUMS"

if [ "$DRY_RUN" -eq 1 ]; then
    say_info "🔍 [dry-run] ランタイム: $RUNTIME"
    say_info "🔍 [dry-run] バイナリ URL: $ASSET_URL"
    say_info "🔍 [dry-run] 検証ファイル URL: $SUMS_URL"
    say_info "🔍 [dry-run] 配置先: $TARGET_PATH"
    exit 0
fi

# 💡 ダウンロード手段を選ぶ（curl 優先、なければ wget）
download_file() {
    url="$1"
    out="$2"
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL --retry 2 --connect-timeout 15 -o "$out" "$url"
    elif command -v wget >/dev/null 2>&1; then
        wget -q -O "$out" "$url"
    else
        say_err "curl または wget が必要です。"
        exit 1
    fi
}

# 💡 SHA-256 計算手段を選ぶ
compute_sha256() {
    file="$1"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$file" | awk '{print $1}'
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$file" | awk '{print $1}'
    elif command -v openssl >/dev/null 2>&1; then
        openssl dgst -sha256 "$file" | awk '{print $NF}'
    else
        say_err "SHA-256 検証ツール（sha256sum / shasum / openssl）が見つかりません。"
        exit 1
    fi
}

TMP_DIR="$(mktemp -d "${TMPDIR:-/tmp}/asl-install.XXXXXX")"
STAGED_PATH=""
cleanup() {
    rm -rf "$TMP_DIR"
    if [ -n "$STAGED_PATH" ] && [ -e "$STAGED_PATH" ]; then
        rm -f "$STAGED_PATH"
    fi
}
trap cleanup EXIT INT TERM

say_info "📦 Aurora Sauce Language（${RUNTIME} 版 / ${OS}-${ARCH}）を取得しています..."
download_file "$SUMS_URL" "${TMP_DIR}/SHA256SUMS"

# 💡 SHA256SUMS から対象アセットのハッシュを厳密に取り出して検証する
EXPECTED_HASH="$(awk -v target="$ASSET" '$2 == target || $2 == "*" target { print $1; exit }' "${TMP_DIR}/SHA256SUMS" | tr '[:upper:]' '[:lower:]')"
if [ -z "$EXPECTED_HASH" ]; then
    say_err "SHA256SUMS に ${ASSET} のエントリが見つかりませんでした。導入を中止します。"
    exit 1
fi
printf '%s\n' "$EXPECTED_HASH" | grep -Eq '^[0-9a-f]{64}$' || {
    say_err "SHA256SUMS のハッシュ形式が不正です（${ASSET}）。導入を中止します。"
    exit 1
}

download_file "$ASSET_URL" "${TMP_DIR}/${ASSET}"

ACTUAL_HASH="$(compute_sha256 "${TMP_DIR}/${ASSET}" | tr '[:upper:]' '[:lower:]')"
if [ "$ACTUAL_HASH" != "$EXPECTED_HASH" ]; then
    say_err "SHA-256 の検証に失敗しました（期待: ${EXPECTED_HASH} / 実際: ${ACTUAL_HASH}）。"
    exit 1
fi
say_info "🔒 SHA-256 検証に成功しました。"

# 💡 配置先を作成し、同一ディレクトリ上で原子的に差し替える
if [ ! -d "$TARGET_DIR" ]; then
    mkdir -p "$TARGET_DIR" 2>/dev/null || {
        say_err "配置先ディレクトリを作成できません: $TARGET_DIR"
        say_err "--install-dir で書込み可能な場所を指定するか、権限を付けて再実行してください。"
        exit 1
    }
fi

if [ ! -w "$TARGET_DIR" ]; then
    say_err "配置先に書き込めません: $TARGET_DIR"
    say_err "--install-dir \"\$HOME/.local/bin\" を指定するか、sudo 付きで再実行してください。"
    exit 1
fi

STAGED_PATH="${TARGET_DIR}/.${BIN_NAME}.tmp.$$"
cp "${TMP_DIR}/${ASSET}" "$STAGED_PATH"
chmod 755 "$STAGED_PATH"
mv -f "$STAGED_PATH" "$TARGET_PATH"
STAGED_PATH=""

INSTALLED_VERSION="$("$TARGET_PATH" --version 2>/dev/null || printf '%s' 'asl')"
say_info "✅ インストール完了: ${INSTALLED_VERSION} -> ${TARGET_PATH}"

# 💡 PATH 未登録なら追記方法を案内する
case ":${PATH:-}:" in
    *":${TARGET_DIR}:"*) ;;
    *)
        say_info "💡 ${TARGET_DIR} が PATH に含まれていません。次をシェル設定（~/.bashrc や ~/.zshrc）へ追記してください:"
        say_info "   export PATH=\"${TARGET_DIR}:\$PATH\""
        ;;
esac
