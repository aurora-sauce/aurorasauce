# 🚀 リリース手順

Aurora Sauce Language 本体のリリースは、タグ push で自動化して
います。手作業は版上げと確認だけです。

## 📌 手順

1. `CHANGELOG.md` の `[Unreleased]` を新しい版の節
   （例: `## v2.71.0（YYYY-MM-DD）`）へ確定し、先頭に空の
   `[Unreleased]` を足します。リリースノート下書き
   `docs/release-notes-next.md` を確定させ、
   `docs/release-notes-vX.Y.Z.md` へ名前を変えます
   （ワークフローがそのファイルを Release 本文に使います。
   無ければ自動生成に切り替わります）。
2. 版表記をそろえます。
   - `pyproject.toml` の `version`
   - `src/asl/__init__.py` の `__version__`
   - 版を固定しているテスト（`tests/test_cli.py`、
     `tests/test_cli_e2e.py`、`tests/test_init.py`）
   - 公式サイト（`aurora-sauce/aurorasauce-site`）の現在の版表記
3. 作業ブランチから PR を出し、CI 成功後に main へマージします。
4. main に GPG 署名付きタグを打って push します。

   ```bash
   git tag -s vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```

5. タグ push で次のワークフローが走ります。
   | ワークフロー | 主な処理 |
   |---|---|
   | `🚀 リリース（GitHub Release）` | 版とタグの一致検査 → `scripts/verify.py` → `asl-go` / `asl-rust` 単体バイナリ計 8 種と wheel / sdist 作成 → `SHA256SUMS` 作成 → `scripts/generate_manifests.py` で Homebrew / Scoop マニフェスト作成 → GitHub Release 作成（本文は `docs/release-notes-vX.Y.Z.md` があればそれを使用） |
   | `🚀 PyPIへ公開` | 版とタグの一致検査 → wheel / sdist 作成 → Trusted Publisher で PyPI へ公開（公開状態は [PUBLISHING.md](PUBLISHING.md)） |
6. リリース後に確認します。
   - GitHub Release に以下の成果物がすべてそろっている
   - wheel をまっさらな環境へ入れて `asl --version` が新しい版を出す
   - 公式サイトの版表記が新しい版になっている

## 📦 GitHub Release の添付成果物

| 種別 | ファイル名 | 個数 |
|---|---|---|
| Python パッケージ | `aurora_sauce_language-<ver>-py3-none-any.whl` / `.tar.gz` | 2 |
| Go 単体バイナリ | `asl-go-{linux-amd64,linux-arm64,darwin-arm64,windows-amd64.exe}` | 4 |
| Rust 単体バイナリ | `asl-rust-{linux-amd64,linux-arm64,darwin-arm64,windows-amd64.exe}` | 4 |
| チェックサム | `SHA256SUMS` | 1 |
| Homebrew Formula | `asl.rb` / `asl-rust.rb` | 2 |
| Scoop Manifest | `asl.json` / `asl-rust.json` | 2 |

リポジトリ内の `packaging/` を最新版に合わせたい場合は、リリース後の `SHA256SUMS` を渡して次を実行します。

```bash
python3 scripts/generate_manifests.py \
  --version X.Y.Z \
  --checksums SHA256SUMS \
  --out-dir packaging
```

## 🧩 VS Code 拡張のリリース

拡張は専用リポジトリ `aurora-sauce/vscode-aurorasauce` で
別にリリースします（タグ push で VSIX と `SHA256SUMS` を
GitHub Release へ添付）。本体の Release には VSIX を含めません。

## ↩️ 失敗したとき

- ワークフローが版とタグの不一致で止まったら、版表記を直して
  タグを打ち直します（公開済みの版は上書きしません）。
- PyPI へ公開済みの版は削除・上書きが実質できないため、
  問題があれば次のパッチ版で直します。
