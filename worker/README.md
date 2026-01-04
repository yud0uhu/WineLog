# Wine Log Worker

ブラウザからワインの写真とメモを送信し、Cloudflare R2 に画像を保存、Notion データベースに記録する Worker

```
[ブラウザ]
   │  POST (画像 + メモ)
   ▼
[Cloudflare Workers]
   │
   ├─ 画像 → Cloudflare R2
   ├─ メタ情報 → Notion API
   └─ レスポンス返却
```

---

## 環境変数の設定

1. `worker/.dev.vars` を作成し、TOKEN と DATABASE ID を記載する

```
NOTION_TOKEN=
NOTION_DATABASE_ID=
```

2. Wrangler で Worker 開発環境に設定する

```bash
cd worker
wrangler secret put NOTION_TOKEN
wrangler secret put NOTION_DATABASE_ID
```

---

## 開発 / 実行手順

1. Rust Workers のルートディレクトリに移動

```bash
cd worker
```

2. 開発用サーバーを起動

```bash
wrangler dev
```

3. curl で POST する

```bash
curl -X POST http://127.0.0.1:8787 \
  -H "Content-Type: application/json" \
  -d '{
    "wine_name": "シャルドネ",
    "memo": "フルーティで酸が強い",
    "created_at": "2026-01-03",
    "shop_name": "Wine Bar Tokyo",
    "wine_type": "白",
    "country": "フランス",
    "rating": 4,
    "consumed_at": "2026-01-02",
    "image_url":"https://m.media-amazon.com/images/I/51de1i4KEvL._AC_SL1204_.jpg"
  }'
```
