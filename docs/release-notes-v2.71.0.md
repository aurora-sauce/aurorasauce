### Note

- 単体バイナリ（`asl-go` / `asl-rust`）が第一の入手先になりました。Python版は従来どおりPyPI（`aurora-sauce-language`）から入手できます
- `asl-rust` の `check` で examples 全179件を一括確認するケースはPython版の約3.9倍かかります（起動・実行系はPython版の約0.02〜0.29倍、既知の差異として残置）
- ドキュメントは日本語正本へ統一し、英語版は `.en.md` へ移しました（旧 `README.ja.md` 等は廃止）

### General

- Enhance: 依存関係とCIを最新化（coverage 7.18.1、setup-go v7、Go 1.26、DependabotにGoモジュール追加）
- Enhance: ドキュメントを日本語正本へ統一（README・CONTRIBUTING・SECURITY、英語版は `.en.md`）し、説明画像・流れ図・バナー画像を追加
- Enhance: Markdown相対リンク切れ検査とCIのドキュメントジョブを追加
- Enhance: 巨大ファイル `evaluator.py` を担当ごとのミックスインモジュール23ファイルへ分割（公開API・import互換は不変）
- Fix: リリース時に単体バイナリが消えて添付に失敗する問題を修正

### Language

- Enhance: Python不要の単体実行系 `asl-go`（Go、標準ライブラリのみ、静的リンク）を完全移行。CLI全サブコマンド・`import`・組み込み全1,979種に対応
- Enhance: Python不要の単体実行系 `asl-rust`（Rust、外部クレートなし）を追加。CLI全サブコマンド・`import`・組み込み全種に対応

### CLI

- Enhance: READMEの導入案内を単体バイナリ第一へ切り替え、PyPI公開とVS Codeマーケットプレイス公開（`i-mabu.aurorasauce` 0.1.1）の実態へ更新

### Verification

- examples全179件で `asl-go` / `asl-rust` ともPython版と出力（stdout・stderr・終了コード・生成ファイル）が完全一致
- `asl-rust` はCLIケース62件でもPython版と完全一致
- CI（Python一括検証・Go・Rust・ドキュメントリンク検査）の成功を確認してから公開

### Assets

- `aurora_sauce_language-2.71.0-py3-none-any.whl` / `aurora_sauce_language-2.71.0.tar.gz`
- `asl-go-linux-amd64` / `asl-go-linux-arm64` / `asl-go-windows-amd64.exe` / `asl-go-darwin-arm64`
- `asl-rust-linux-amd64` / `asl-rust-linux-arm64` / `asl-rust-windows-amd64.exe` / `asl-rust-darwin-arm64`
- `SHA256SUMS`
