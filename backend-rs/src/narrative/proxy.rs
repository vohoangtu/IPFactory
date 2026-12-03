use laravel::http::Method;
use laravel::time::ToSpan;
use serde_json::{json, Value};

pub async fn forward(method: &Method, path: &str, body: Option<&Value>) -> laravel::Result<Result<(u16, Value), String>> {
    if path.contains("..") || path.contains("://") {
        return Ok(Err("Invalid loom path".into()));
    }
    let base = std::env::var("LOOM_URL").unwrap_or_else(|_| "http://narrative_loom:8001".into());
    let url = format!("{}/{}", base.trim_end_matches('/'), path.trim_start_matches('/'));
    let pending = if method == Method::GET {
        laravel::http::client::get(url)
    } else {
        laravel::http::client::post(url).json(body.cloned().unwrap_or_else(|| json!({})))
    };
    let sent = pending.timeout(20.seconds()).send().await;
    let Ok(response) = sent else {
        return Ok(Err("NarrativeLoom communication failed".into()));
    };
    let status = response.status().as_u16();
    let bytes = response.bytes().clone();
    let data = serde_json::from_slice::<Value>(&bytes).unwrap_or_else(|_| {
        let text = String::from_utf8_lossy(&bytes);
        if text.is_empty() {
            json!([])
        } else {
            json!({"raw_response": text})
        }
    });
    Ok(Ok((status, data)))
}
