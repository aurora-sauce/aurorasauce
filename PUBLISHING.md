# 🚀 公開手順（PyPI / VS Code マーケットプレイス）

本体と VS Code 拡張は公開済みです。この文書は公開状態の正本と、
次回以降の公開手順をまとめます。秘密値（トークン等）はチャットや
リポジトリに書かず、各サービスの画面と Secure Vault 等で扱って
ください。リリース全体の手順は [RELEASE.md](RELEASE.md) です。

## 📦 PyPI（`aurora-sauce-language`）

- 状態: 公開済み（2026-12-31 に `2.71.0` を公開（前版 `2.70.1` は 2026-12-30））。
  `python -m pip install aurora-sauce-language` で入ります。
- 公開経路: 版タグ `v*` の push で
  `.github/workflows/publish.yml` が Trusted Publisher（OIDC、
  Environment `pypi`）で自動公開します。トークンは不要です。
- 次回公開時は、タグと `pyproject.toml` の版が一致していることを
  ワークフローが検査してから公開します。公開済みの版は
  上書きできないため、問題があれば次のパッチ版で直します。
- README は日本語正本（`README.md`）が PyPI の説明文として
  表示されます。英語版は `README.en.md` です。

## 🧩 VS Code マーケットプレイス（`i-mabu.aurorasauce`）

- 状態: 公開済み（2026-12-30 に `0.1.1` を公開し、検索表示を
  確認済み）。拡張の正本は分離先リポジトリ
  `aurora-sauce/vscode-aurorasauce` です。
- 公開経路: Trusted Publishing（OIDC）方式です。PAT・Azure
  DevOps 組織・`VSCE_PAT` Secret は不要です。拡張リポジトリの
  Actions →「Publish VS Code extension」→ Run workflow で、
  テスト → VSIX 作成 → `npx @vscode/vsce publish --oidc` の順に
  実行します。
- VSIX は拡張リポジトリの GitHub Release でも配布します
  （「拡張機能: VSIX からインストール...」で導入可能）。

## 🔍 公開後の確認

- PyPI: まっさらな環境へ入れて `asl --version` が新しい版を
  出すこと、説明文（日本語 README）が崩れていないこと。
- マーケットプレイス: 公開ページと検索で拡張が見つかること、
  README の版表記が新しい版になっていること。
- 公式サイト（`aurora-sauce/aurorasauce-site`）の版表記と
  導入案内が新しい版に追随していること。
