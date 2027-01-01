# 🍅 Aurora Sauce Language Rust実行系（単体バイナリ）

Pythonを入れなくても `.asl` を実行できる単体実行系です。
外部クレートを使わず、Rust標準ライブラリのみで実装した
バイナリ1つで動きます。挙動の正はPython版（`src/asl`）で、
Go版（`runtimes/go/`）と並ぶもう1つの単体実行系です。

## 💡 使い方

| 方法 | コマンド |
|---|---|
| ワンライン導入（既定・Rust 版） | `curl -fsSL https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.sh \| sh` |
| Windows PowerShell（既定・Rust 版） | `irm https://raw.githubusercontent.com/aurora-sauce/aurorasauce/main/install.ps1 \| iex` |
| 自己更新（確認のみ） | `asl self-update --check` |
| 自己更新（本体差し替え） | `asl self-update` |

```bash
# GitHub Releaseから asl-rust-<os>-<arch> を入手して実行
# （linux/amd64・linux/arm64・windows/amd64・darwin/arm64）
./asl-rust-linux-amd64 run examples/hello.asl
./asl-rust-linux-amd64 --version   # asl 2.71.2（Python版と同一表記）

# ソースからビルドする場合（Rust stable）
cd runtimes/rust
cargo build --release --locked
./target/release/asl-rust run ../../examples/hello.asl
```

コマンド名（`asl`）とバージョン表記はPython版に合わせています。
ファイル名は配布の都合で `asl-rust-<os>-<arch>` ですが、中身は
Python版 `asl` と同じCLIです。Go版 `asl-go-<os>-<arch>` と
どちらを使っても同じ `.asl` が実行できます。

## ✅ 対応範囲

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
- 組み込み全種（文字列・リスト・辞書・統計・ファイル・
  日付・パターン・符号化・乱数・コレクション・JSON / CSV /
  TOML等のデータ形式・ハッシュ・環境変数など）
- エラーメッセージ・表示形式はPython版と同一
  （「もしかして」候補、argparse形式のヘルプ・エラー含む）
- Unicode判定・正規化（NFC / NFD / NFKC / NFKD）・大小変換は
  Pythonの `unicodedata`（Unicode 15.0）準拠の生成表で再現
- 正規表現は自前のバックトラッキングエンジンで、先読み・
  後読み・後方参照も含めて直接解釈する
  （ユーザー向けパターンの重い形の拒否はPython版と同じ）

検証: `examples/` 全179件でPython版と出力
（stdout・stderr・終了コード・生成ファイル）が完全一致し、
CLIケース62件（ヘルプ・run・check・format・repl・lsp・import）
でもPython版と完全一致することを確認済みです。
実測（同一条件・中央値、高負荷環境のため対Python比率で記載）では
起動・実行系はPython版の約0.02〜0.29倍、RSSは約14.7MiB
（Python版約24.2MiB）でした。`check` でexamples全179件を
一括確認するケースだけはPython版の約3.9倍かかります。
バイナリサイズはlinux/amd64で約17.0MiBです。

```bash
# examples差分検証（Python版とasl-rustを別々に実行して比較）
cargo build --release --locked --manifest-path runtimes/rust/Cargo.toml
python3 runtimes/rust/check_examples.py \
  --rust runtimes/rust/target/release/asl-rust
```

## 🛠️ 仕組み（生成方式）

手作業で組み込みを移植する代わりに、挙動の正である
Python版ソース（`src/asl/*.py`）を `gen.py` でRustコード
（`src/gen_*.rs`）へ機械変換し、標準ライブラリのみの
Python互換ランタイム（`src/*.rs`）の上で実行します。
実行時にPythonは不要です。

- `src/gen_*.rs` と `src/unicode_data.rs` は生成物です。
  手編集せず、Python版を直したら再生成してください
  （CIでも鮮度を確認します）

```bash
python3 runtimes/rust/gen.py
python3 runtimes/rust/gen_unicode.py > runtimes/rust/src/unicode_data.rs
cargo fmt --manifest-path runtimes/rust/Cargo.toml
```

## 🚧 既知の差異（Python版との違い）

黙って別挙動にはせず、違いはここに明記します。

- 未捕捉例外の表示は、Python版のトレースバックのうち
  見出しと最終行（`例外名: メッセージ`）のみで、
  フレーム行（ファイル・行・ソース）は出ない
- `sys.version` は固定文字列（`3.12.0`）。
  `sys.path` / `sys.modules` 等のPython環境固有の属性はない
- 正規表現の名前付き文字参照、bytesパターン、`re.DEBUG` 出力は
  未対応。後読みは固定幅でなくても受理する（Python版より広い）
- `random` の分布関数（`gauss` 等）と `Random` クラス、
  `getstate` / `setstate` は未対応
  （種固定の並びはCPython互換Mersenne Twisterで一致する）
- zlib圧縮は固定ハフマンのため、C版zlibとバイト単位では
  一致しない（展開互換は維持）。`compressobj` 等は未対応
- `surrogateescape` とShift_JIS等の日本語符号化、
  `unicodedata.name` は未対応
- Windowsの `stat` の所有者（uid/gid）はPython版Windowsと
  同様に0。Windows実機での表示確認は未実施

## 🧪 テスト

```bash
cd runtimes/rust && cargo test --release --locked
```
