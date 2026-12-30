# 🚀 リリース手順

Aurora Sauce Language 本体のリリースは、タグ push で自動化して
います。手作業は版上げと確認だけです。

## 📌 手順

1. `CHANGELOG.md` の `[Unreleased]` を新しい版の節
   （例: `## v2.70.1（2026-12-30）`）へ確定し、先頭に空の
   `[Unreleased]` を足します。
2. 版表記をそろえます。
   - `pyproject.toml` の `version`
   - `src/asl/__init__.py` の `__version__`
   - 版を固定しているテスト（`tests/test_cli.py`、
     `tests/test_cli_e2e.py`、`tests/test_init.py`）
   - 公式サイト（`aurora-sauce/aurorasauce-site`）の現在の版表記
3. 作業ブランチから PR を出し、CI 成功後に main へマージします。
4. main に GPG 署名付きタグを打って push します。

   ```bash
   git tag -s v2.70.1 -m "v2.70.1"
   git push origin v2.70.1
   ```

5. タグ push で次のワークフローが走ります。
   - `Release`: 版とタグの一致検査 → 一括検証
     （`scripts/verify.py`）→ wheel / sdist 作成 →
     `SHA256SUMS` 作成 → GitHub Release 作成（資産添付）
   - `Publish to PyPI`: 版とタグの一致検査 → wheel / sdist 作成 →
     Trusted Publisher で PyPI へ公開
     （⚠️ PyPI 側の登録が済むまではタグを打たないでください。
     手順は [PUBLISHING.md](PUBLISHING.md)）
6. リリース後に確認します。
   - GitHub Release に wheel / sdist / `SHA256SUMS` がそろっている
   - wheel をまっさらな環境へ入れて `asl --version` が新しい版を出す
   - 公式サイトの版表記が新しい版になっている

## 🧩 VS Code 拡張のリリース

拡張は専用リポジトリ `aurora-sauce/vscode-aurorasauce` で
別にリリースします（タグ push で VSIX と `SHA256SUMS` を
GitHub Release へ添付）。本体の Release には VSIX を含めません。

## ↩️ 失敗したとき

- ワークフローが版とタグの不一致で止まったら、版表記を直して
  タグを打ち直します（公開済みの版は上書きしません）。
- PyPI へ公開済みの版は削除・上書きが実質できないため、
  問題があれば次のパッチ版で直します。
