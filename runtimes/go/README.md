# 🍅 Aurora Sauce Language Go実行系（単体バイナリ）

Pythonを入れなくても `.asl` を実行できる単体実行系です。
Go標準ライブラリのみで実装し、静的リンクしたバイナリ1つで動きます。
挙動の正はPython版（`src/asl`）で、言語コアから段階的に移植しています。

## 💡 使い方

```bash
# GitHub Releaseから asl-go-<os>-<arch> を入手して実行
./asl-go-linux-amd64 run examples/hello.asl
./asl-go-linux-amd64 --version

# ソースからビルドする場合（Go 1.24+）
cd runtimes/go
CGO_ENABLED=0 go build -trimpath -ldflags='-s -w' -o asl-go .
./asl-go run ../../examples/hello.asl
```

## ✅ 対応範囲（第一段階）

- 文: `say` / `add` / 代入 / 添字代入 / `if`・`else` / `repeat` /
  `while` / `break` / `continue` / `recipe`・`serve`（再帰可）/
  `try`・`rescue`（名前付き含む）/ 呼び出し文
- 式: 数値・文字列・真偽値・リスト・辞書リテラル、添字参照、
  四則演算・剰余・比較・単項マイナス、`ask`
- 組み込み: `count` / `push` / `pop` / `number` / `text` /
  `contains` / `replace` / `slice` / `trim` / `upper` / `lower` /
  `split` / `join` / `keys` / `values` / `has` / `remove` / `sort`
- 表示形式はPython版に一致（`AURORA: ` 接頭辞、リスト・辞書の表示、
  整数と小数の区別）
- 検証: `examples/` の hello / ingredients / tasting / stirring /
  pancake / basket / pantry / seasoning でPython版と出力一致を確認

## 🚧 未対応範囲

- `import`、ファイル・日付・乱数・統計・パターン・符号化などの
  拡張組み込み（Python版の全組み込みは未移植）
- `asl check` / `asl format` / `asl repl` / `asl lsp` 相当
- エラー文言の「もしかして」候補など、Python版の細部

未対応の組み込みを呼ぶと、日本語エラーで明示して止まります
（黙って別の挙動にはなりません）。

## 🧪 テスト

```bash
cd runtimes/go && go test ./...
```
