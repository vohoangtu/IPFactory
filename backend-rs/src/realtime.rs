//! Quy tắc kênh Centrifugo, cùng `CentrifugoBroadcaster::auth` phía PHP.
//!
//! Proxy subscribe sẽ gọi `channel_allowed` trước khi trả `{"result":{}}`.
//! `client.insecure` vẫn để `true` cho đến khi proxy này được kiểm trên stack đang chạy.

use serde_json::{json, Value};

pub fn channel_allowed(channel: &str, universe_is_open: impl Fn(u64) -> bool) -> bool {
    if channel.starts_with("public:") || channel == "global_universe" {
        return true;
    }
    if let Some(rest) = channel.strip_prefix("universes:") {
        let id = rest.split(':').next().unwrap_or("");
        let Ok(id) = id.parse::<u64>() else {
            return false;
        };
        let lens = rest.split(':').nth(1);
        if let Some(lens) = lens {
            if !matches!(lens, "narrative" | "anomaly" | "autopoiesis") || rest.matches(':').count() != 1 {
                return false;
            }
        }
        return universe_is_open(id);
    }
    if let Some(rest) = channel.strip_prefix("loom:") {
        return !rest.is_empty()
            && rest.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == ':' || ch == '_' || ch == '-');
    }
    if let Some(rest) = channel.strip_prefix("narrative:") {
        let mut parts = rest.split(':');
        let world = parts.next().unwrap_or("");
        let task = parts.next().unwrap_or("");
        return parts.next().is_none()
            && !world.is_empty()
            && world.chars().all(|ch| ch.is_ascii_digit())
            && !task.is_empty()
            && task.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-');
    }
    false
}

pub fn subscribe_response(allowed: bool) -> Value {
    if allowed {
        json!({ "result": {} })
    } else {
        json!({ "error": { "code": 403, "message": "permission denied" } })
    }
}

pub fn publish_frame(channel: &str, data: &Value) -> String {
    let frame = json!({
        "method": "publish",
        "params": { "channel": channel, "data": data }
    });
    format!("{frame}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_the_same_channels_as_php() {
        let open = |id| id == 7;
        assert!(channel_allowed("public:feed", open));
        assert!(channel_allowed("global_universe", open));
        assert!(channel_allowed("universes:7", open));
        assert!(channel_allowed("universes:7:narrative", open));
        assert!(!channel_allowed("universes:8", open));
        assert!(!channel_allowed("universes:7:secret", open));
        assert!(channel_allowed("narrative:3:task_1", open));
        assert!(channel_allowed("loom:system:status", open));
        assert!(channel_allowed("public:universes", open));
        assert!(!channel_allowed("narrative:x:task", open));
        assert!(!channel_allowed("admin", open));
    }

    #[test]
    fn subscribe_and_publish_shapes() {
        assert_eq!(subscribe_response(true)["result"], serde_json::json!({}));
        assert_eq!(subscribe_response(false)["error"]["code"], 403);
        let frame = publish_frame("universes:7", &serde_json::json!({"tick": 1}));
        assert!(frame.ends_with('\n'));
        assert!(frame.contains("\"method\":\"publish\""));
    }
}
