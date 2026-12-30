# AGENTS.md

Laravel for Rust 向けソーシャルログインプロバイダーを1つのcrateにまとめたパッケージです。公式が提供する Google・GitHub・Microsoft 以外のプロバイダーを追加します。

## まず読むもの

- スキル: [.agents/skills/developing-laravel-rust-packages/SKILL.md](.agents/skills/developing-laravel-rust-packages/SKILL.md)。フレームワークAPIを使う前に必ず読み、案内に従って同梱ドキュメント（依存バージョンと一致する公式ガイド一式）を探すこと。依存パッケージのソースコードを直接読むのは、ドキュメントで確認できない場合の最後の手段とする。
- 主に読むガイド: 同梱ドキュメントの `social-login.md`（あわせて `packages.md`、`http-client.md`、`configuration.md`、`testing.md`）。ドライバーの仕組み、ルート、資格情報の読み方、動的なクライアント資格情報はここが正。日本語版は https://kawax.biz/jp/rust/social-login 。食い違ったら同梱版が正。
- 既存コード: `src/lib.rs`（登録）と `src/gitlab.rs` / `src/discord.rs` / `src/line.rs` / `src/amazon.rs`（ドライバー）。GitLab・Discord・LINE は実機でログイン確認済みなので、構成の参考にしてよいです。Amazon は実装済みですが実機確認は未実施です。
- 追加するプロバイダー側の仕様は、そのプロバイダーの公式ドキュメントで最新情報を確認してください。参照実装として渡される古いPHP版は、現在も動作するか不明な場合があります（issueに明記がある場合はそちらに従う）。

## 進め方（Rust先行）

- 新しいプロバイダーはRust版が先行し、公式ドキュメントで最新仕様を確認して、仕様上の判断（エンドポイント、スコープ、プロフィール項目の対応、環境変数名、ホスト／ドメインの扱い）と根拠にした公式ドキュメントのURLをPR本文に残す。Go版（invokable/laravel-go-social）はその判断に追随する。

## 構成

- ドライバーは `src/{provider}.rs` に1ファイル。`laravel::auth::social::Driver` を実装し、プロフィールへの変換はテスト可能な関数に分ける（既存ドライバーの形に合わせる）。
- プロバイダーごとに Cargo feature を切り、`default` に含める。`src/lib.rs` で `#[cfg(feature = "...")]` 付きでモジュール・再エクスポート・`SocialServiceProvider::register` の `app.social().extend("{provider}", ...)` 登録を行う。
- 追加の依存が必要な場合は feature に紐付けて optional にする（例: `discord = ["dep:serde_json"]`）。

## 環境変数

- 資格情報は `{PROVIDER}_CLIENT_ID` / `{PROVIDER}_CLIENT_SECRET`（大文字、例: `DISCORD_CLIENT_ID`）。
- 任意設定も同じ接頭辞（例: セルフホスト用の `GITLAB_URL`）。
- README の表にプロバイダー名・資格情報・備考を追加する。

## テスト

Rust stable で、CIと同じコマンドを通すこと:

```shell
cargo fmt --check
cargo clippy --all-features --all-targets -- -D warnings
cargo test --all-features
cargo check --no-default-features
```

プロフィール変換のモックテストをドライバーファイル内の `#[cfg(test)]` に書く。実機でのログイン確認はメンテナーが行うので、PR本文にアプリ登録手順（コールバックURL、必要な権限・スコープ）を書くこと。

## ルール

- 変更はこのリポジトリ内のみ。
- バージョン（`Cargo.toml` の `version`）を上げない。リリースは別途確認してから行う。
- 既存ドライバーの挙動を変えない。必要な場合は理由をPR本文に書く。
