<!--
  📝 次回リリースノート下書き（未公開）
  - 想定バージョン: v2.71.0（asl-go 追加のためマイナー更新を提案。
    版の確定はリリース判断時に行う）
  - リリース時はこのコメントを外し、docs/release-notes-v2.71.0.md
    へ名前を変える（ワークフローが Release 本文に使う）
  - Verification の件数はリリース直前の検証結果へ差し替える
-->

### Note

- 単体実行系 `asl-go` は言語コア対応の第一段階で、全組み込みは
  Python版が正本。未対応の組み込みは日本語エラーで明示して止まる
- ドキュメントは日本語正本へ統一し、英語版は `.en.md` へ移した
  （旧 `README.ja.md` 等へのリンクは張り替えが必要）

### General

- Enhance: ドキュメントを日本語正本へ統一（README・CONTRIBUTING・SECURITY、英語版は `.en.md`）
- Enhance: 依存関係とCIを最新化（coverage 7.18.1、setup-go v7、Go 1.26、DependabotにGoモジュール追加）
- Enhance: Markdown相対リンク切れ検査とCIのドキュメント・Goジョブを追加
- Fix: リリース時に `asl-go` 単体バイナリが消えて添付に失敗する問題を修正

### Language

- Enhance: Python不要の単体実行系 `asl-go`（Go、静的リンク）を追加。言語コアと基本組み込みに対応し、examples代表8件でPython版と出力一致

### CLI

- Enhance: READMEの導入案内をPyPI公開とVS Codeマーケットプレイス公開（`i-mabu.aurorasauce` 0.1.1）の実態へ更新

### Verification

- テスト件数・CI結果はリリース直前に差し替え（下書き時点では未確定）

### Assets

- `aurora_sauce_language-<version>-py3-none-any.whl` / `aurora_sauce_language-<version>.tar.gz`
- `asl-go-linux-amd64` / `asl-go-linux-arm64` / `asl-go-windows-amd64.exe` / `asl-go-darwin-arm64`
- `SHA256SUMS`
