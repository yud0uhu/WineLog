use worker::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct WineInput {
    wine_name: String,
    memo: String,
    shop_name: String,
    wine_type: String,
    country: String,
    rating: i32,
    consumed_at: String,
    image_data: Option<String>, 
}

#[event(fetch)]
pub async fn fetch(mut req: Request, env: Env, _: Context) -> Result<Response> {
    // NOTE: CORS対応
    if req.method() == Method::Options {
        let mut headers = Headers::new();
        headers.set("Access-Control-Allow-Origin", "*")?;
        headers.set("Access-Control-Allow-Methods", "POST, OPTIONS")?;
        headers.set("Access-Control-Allow-Headers", "Content-Type")?;
        return Response::empty().map(|r| r.with_headers(headers));
    }

    if req.method() != Method::Post {
        return Response::error("Method Not Allowed", 405);
    }

    let input: WineInput = req.json().await?;

    let notion_token = env.var("NOTION_TOKEN")?.to_string();
    let db_id = env.var("NOTION_DATABASE_ID")?.to_string();

    let image_url_opt = match &input.image_data {
        Some(base64_data) if !base64_data.is_empty() => {
            match upload_image_to_r2(&env, base64_data, &input.wine_name).await {
                Ok(url) => Some(url),
                Err(e) => {
                    console_log!("Image upload failed: {:?}", e);
                    None
                }
            }
        },
        _ => None,
    };

    let children = if let Some(url) = &image_url_opt {
        serde_json::json!([
            {
                "object": "block",
                "type": "image",
                "image": {
                    "type": "external",
                    "external": { "url": url }
                }
            }
        ])
    } else {
        serde_json::json!([])
    };

    let body = serde_json::json!({
        "parent": { "database_id": db_id },
        "properties": {
            "wine_name": { "rich_text": [{ "text": { "content": input.wine_name } }] },
            "memo": { "rich_text": [{ "text": { "content": input.memo } }] },
            "shop_name": { "rich_text": [{ "text": { "content": input.shop_name } }] },
            "wine_type": { "rich_text": [{ "text": { "content": input.wine_type } }] },
            "country": { "rich_text": [{ "text": { "content": input.country } }] },
            "rating": { "number": input.rating },
            "consumed_at": { "date": { "start": input.consumed_at } }
        },
        "children": children
    });

    let mut headers = Headers::new();
    headers.set("Authorization", &format!("Bearer {}", notion_token))?;
    headers.set("Notion-Version", "2022-06-28")?;
    headers.set("Content-Type", "application/json")?;

    let init = RequestInit {
        method: Method::Post,
        headers,
        body: Some(body.to_string().into()),
        ..Default::default()
    };

    let notion_req = Request::new_with_init(
        "https://api.notion.com/v1/pages",
        &init,
    )?;

    console_log!("Sending payload: {}", body.to_string());

    let mut resp = Fetch::Request(notion_req).send().await?;
    let text = resp.text().await?;
    console_log!("Notion response: {}", text);

    let mut headers = Headers::new();
    headers.set("Access-Control-Allow-Origin", "*")?;
    Ok(Response::ok(text)?.with_headers(headers))
}

async fn upload_image_to_r2(env: &Env, base64_data: &str, wine_name: &str) -> Result<String> {
    let data = if let Some(idx) = base64_data.find(',') {
        &base64_data[idx + 1..]
    } else {
        base64_data
    };

    let bytes = match base64_decode(data) {
        Ok(b) => b,
        Err(_) => return Err(Error::RustError("Failed to decode base64".to_string())),
    };

    let bucket = env.bucket("WINE_IMAGES")?;

    let timestamp = Date::now().as_millis();
    let safe_name = wine_name.replace(" ", "_").replace("/", "_");
    let key = format!("{}-{}.jpg", timestamp, safe_name);

    bucket.put(&key, bytes).execute().await?;

    let r2_public_url = env.var("R2_PUBLIC_URL")?.to_string();
    Ok(format!("{}/{}", r2_public_url, key))
}

fn base64_decode(input: &str) -> std::result::Result<Vec<u8>, String> {
    const BASE64_CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    
    let input = input.trim();
    let mut result = Vec::new();
    let mut buffer = 0u32;
    let mut bits = 0;

    for c in input.bytes() {
        if c == b'=' {
            break;
        }
        
        let value = match BASE64_CHARS.iter().position(|&x| x == c) {
            Some(v) => v as u32,
            None if c.is_ascii_whitespace() => continue,
            None => return Err(format!("Invalid base64 character: {}", c as char)),
        };

        buffer = (buffer << 6) | value;
        bits += 6;

        if bits >= 8 {
            bits -= 8;
            result.push((buffer >> bits) as u8);
            buffer &= (1 << bits) - 1;
        }
    }

    Ok(result)
}
