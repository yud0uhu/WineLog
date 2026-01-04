# 🍷 Wine Log

<img src="https://github.com/yud0uhu/WineLog/blob/main/dist/assets/logo.png?raw=true" alt="Wine Log Logo" width="250">
自分が飲んだワインの記録をブラウザから Notion DB へ保存する Web ブラウザアプリケーション

---

## 技術構成

| 担当層           | 使用技術                              |
| ---------------- | ------------------------------------- |
| フロントエンド   | Fable 4.28 (F# → TypeScript) + Vite   |
| API 層 / Workers | Rust (`workers-rs`)                   |
| データストレージ | Notion Database, Cloudflare R2 Bucket |
| デプロイ         | Cloudflare Workers                    |

---

## 機能

- 👦 → ワインの情報（名前・メモ・産地・評価など）を入力
- 🤖 → 画像は R2 へのアップロードを経由し、URL を Notion の children ブロックに保存
- 🤖 → ブラウザから画像を含めたワインの情報（名前・メモ・産地・評価など）を Worker 経由で Notion DB に登録

---

## セットアップ

### 1. Notion の準備

- [Notion Integration](https://www.notion.so/my-integrations) を作成して API トークンを取得
- データベースを作成し、以下のプロパティを設定
  - `wine_name` (Text)
  - `created_at` (Created time)
  - `memo` (Text)
  - `shop_name` (Text)
  - `wine_type` (Text)
  - `country` (Text)
  - `rating` (Number)
  - `consumed_at` (Date)
- Notion データベースと API インテグレーションを連携

### 2. 環境変数の設定

```bash
cd worker
wrangler secret put NOTION_TOKEN
wrangler secret put NOTION_DATABASE_ID
```

### 3. ビルド & デプロイ

```bash
# Worker をデプロイ
cd worker
wrangler deploy

# フロントエンドをビルド
cd ..
dotnet fable WineLog.fsproj --lang typescript --run npx vite build
```

### 4. 開発サーバー

```bash
dotnet fable watch --lang typescript --run npx vite
```

---

## プロジェクト構成

```
├── src/App.fs              # F# フロントエンド (Fable から TypeScriptコード に変換)
├── index.html              # エントリーポイント
├── worker/src/lib.rs       # Rust Worker
└── worker/wrangler.toml    # Worker の設定
└── worker/dev.vars    # Worker で使用する環境変数の置き場
```

---

## デプロイ手順

### 前提

- Cloudflare アカウント作成済み
- Cloudefrare R2 有効化済み
- [Wrangler CLI](https://developers.cloudflare.com/workers/get-started/guide/) 導入済み (`npm install -g wrangler`)
- [Fable セットアップ](https://fable.io/docs/getting-started/setup.html) 済み
  - .NET 7.0 SDK
- Node.js / npm 導入済み

### 手順

```bash
# 1. R2 バケットを作成
cd worker
wrangler r2 bucket create wine-images

# 2. Notion の環境変数を設定
wrangler secret put NOTION_TOKEN
wrangler secret put NOTION_DATABASE_ID

# 3. Worker をデプロイ
wrangler deploy

# 4. フロントエンドをビルド
cd ..
dotnet fable WineLog.fsproj --lang typescript --run npx vite build

# 5. dist/ を Cloudflare Pages にデプロイ
npx wrangler pages deploy dist --project-name wine-log
```
