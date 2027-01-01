# 🍅 Aurora Sauce Language Go実行系（単体バイナリ）

Pythonを入れなくても `.asl` を実行できる単体実行系です。
Go標準ライブラリのみで実装し、静的リンクしたバイナリ1つで動きます。
挙動の正はPython版（`src/asl`）で、完全移行済みです。

## 💡 使い方

| 方法 | コマンド |
|---|---|
| ワンライン導入（Go 版） | `curl -fsSL https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.sh \| sh -s -- --runtime go` |
| Windows PowerShell（Go 版） | `& ([scriptblock]::Create((irm https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.ps1))) -Runtime go` |
| 自己更新（確認のみ） | `asl self-update --check` |
| 自己更新（本体差し替え） | `asl self-update` |

```bash
# GitHub Releaseから asl-go-<os>-<arch> を入手して実行
# （linux/amd64・linux/arm64・windows/amd64・darwin/arm64）
./asl-go-linux-amd64 run examples/hello.asl
./asl-go-linux-amd64 --version   # asl 2.71.2（Python版と同一表記）

# ソースからビルドする場合（Go 1.26+）
cd runtimes/go
CGO_ENABLED=0 go build -trimpath -ldflags='-s -w' -o asl-go .
./asl-go run ../../examples/hello.asl
```

コマンド名（`asl`）とバージョン表記はPython版に合わせています。
ファイル名は配布の都合で `asl-go-<os>-<arch>` ですが、中身は
Python版 `asl` と同じCLIです。

## ✅ 対応範囲（完全移行）

| サブコマンド | 概要 |
|---|---|
| `run` | `.asl` ファイルを実行（プログラム引数 `args()` 含む） |
| `repl` | 対話モード（`:quit`・`:help`・複数行・式文表示） |
| `check` | 実行せずに構文・字句確認 |
| `format` | 整形（`--check` / `--write` / 標準出力） |
| `lsp` | 言語サーバー（診断・補完・ホバー・整形・ドキュメントシンボル） |
| `self-update` | 最新版の確認・SHA-256 検証付き自己更新（`--check` / `--runtime go\|rust`） |

- 言語全体: 変数・算術・文字列・条件分岐・繰り返し・レシピ・
  リスト・辞書・`try` / `rescue`・`import`（拡張子補完・
  循環検出・二重取り込み防止・エラーへのファイル名付与）
- 組み込み全1,979種（文字列・リスト・辞書・統計・ファイル・
  日付・パターン・符号化・乱数・コレクション・JSON / CSV /
  TOML等のデータ形式・ハッシュ・環境変数など）
- エラーメッセージ・表示形式はPython版と同一
  （「もしかして」候補、argparse形式のヘルプ・エラー含む）
- 乱数は種固定でPython版と同じ並びを再現。数学関数は
  256ビット精度で計算して丸めるため、floatの末尾まで
  Python版（Cのlibm）と一致する
- Unicode判定・正規化（NFC / NFD / NFKC / NFKD）・大小変換は
  Pythonの `unicodedata`（Unicode 15.0）から生成した表で再現

検証: `examples/` 全179件でPython版と出力
（stdout・stderr・終了コード・生成ファイル）が完全一致。
CLI 44ケース（ヘルプ・エラー・repl・lsp・import等）も一致確認済み。

```bash
# examples差分検証（Python版とasl-goを別々に実行して比較）
python3 runtimes/go/check_examples.py --go ./asl-go
```

## 🛠️ 仕組み（生成方式）

手作業で1,979種の組み込みを移植する代わりに、挙動の正である
Python版ソース（`src/asl/*.py`）を `gen.py` でGoコード
（`gen_*.go`）へ機械変換し、標準ライブラリのみの
Python互換ランタイム（`py*.go`）の上で実行します。
実行時にPythonは不要です。

- `gen_*.go` と `unicode_data.go` は生成物です。手編集せず、
  Python版を直したら再生成してください（CIでも鮮度を確認します）

```bash
python3 runtimes/go/gen.py
python3 runtimes/go/gen_unicode.py > runtimes/go/unicode_data.go
gofmt -w runtimes/go/gen_*.go runtimes/go/unicode_data.go
```

## 🚧 既知の差異（Python版との違い）

黙って別挙動にはせず、違いはここに明記します。

- 未捕捉例外の表示は、Python版のトレースバックではなく
  最終行形式（`例外名: メッセージ`）のみ
- 正規表現はRE2へ変換して実行するため、末尾以外の先読み・
  後読み・後方参照などRE2で表せない構文はエラーになる
  （Python版の評価器もユーザー向けパターンでは先読み等を
  弾くため、通常の組み込み利用では影響しない。パターン末尾の
  先読みは対応済み）
- `sys.version` は固定文字列、`sys.platform` はGoのOS名
  （Windowsでは `windows`。Python版は `win32`）
- Windowsでは `stat` のデバイス・inodeが0になる
  （同一ファイル判定はパス比較に倒れる）
- バイナリサイズは約30MB（生成コードとUnicode表を含む）

## 🧪 テスト

```bash
cd runtimes/go && go test ./...
```
