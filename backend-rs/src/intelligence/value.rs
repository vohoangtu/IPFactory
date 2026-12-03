use serde_json::{Map, Value};

const SECRET_FIELDS: &[&str] = &["key", "api_key", "token", "secret", "password"];

pub fn decode(raw: Option<&str>) -> Value {
    let Some(raw) = raw else {
        return Value::Null;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Value::String(raw.to_string());
    }
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        if let Ok(parsed) = serde_json::from_str::<Value>(raw) {
            return parsed;
        }
    }
    if trimmed.eq_ignore_ascii_case("true") {
        return Value::Bool(true);
    }
    if trimmed.eq_ignore_ascii_case("false") {
        return Value::Bool(false);
    }
    if !trimmed.contains(' ') {
        if trimmed.contains('.') {
            if let Ok(number) = trimmed.parse::<f64>() {
                return serde_json::Number::from_f64(number)
                    .map(Value::Number)
                    .unwrap_or_else(|| Value::String(raw.to_string()));
            }
        } else if let Ok(number) = trimmed.parse::<i64>() {
            return Value::Number(number.into());
        }
    }
    Value::String(raw.to_string())
}

pub fn encode(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => Some(text.clone()),
        other => Some(other.to_string()),
    }
}

pub fn is_secret_field(key: &str) -> bool {
    SECRET_FIELDS
        .iter()
        .any(|field| field.eq_ignore_ascii_case(key))
}

pub fn mask(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut masked = Map::new();
            for (key, item) in map {
                let next = if is_secret_field(key) {
                    Value::String("********".into())
                } else {
                    mask(item)
                };
                masked.insert(key.clone(), next);
            }
            Value::Object(masked)
        }
        Value::Array(items) => Value::Array(items.iter().map(mask).collect()),
        _ => Value::String("********".into()),
    }
}

/// Giữ giá trị cũ khi client gửi lại đúng chuỗi mask của PHP.
pub fn restore(incoming: &Value, existing_raw: Option<&str>) -> Value {
    let existing = decode(existing_raw);
    match incoming {
        Value::String(text) if text == "********" => existing,
        Value::Object(_) | Value::Array(_) => restore_nested(incoming, &existing),
        other => other.clone(),
    }
}

fn restore_nested(incoming: &Value, existing: &Value) -> Value {
    match (incoming, existing) {
        (Value::Object(incoming_map), Value::Object(existing_map)) => {
            let mut merged = Map::new();
            for (key, value) in incoming_map {
                if value == &Value::String("********".into()) {
                    if let Some(kept) = existing_map.get(key) {
                        merged.insert(key.clone(), kept.clone());
                        continue;
                    }
                }
                let previous = existing_map.get(key).cloned().unwrap_or(Value::Null);
                merged.insert(key.clone(), restore_nested(value, &previous));
            }
            for (key, value) in existing_map {
                if !merged.contains_key(key) && is_secret_field(key) {
                    merged.insert(key.clone(), value.clone());
                }
            }
            Value::Object(merged)
        }
        (Value::Array(items), Value::Array(previous)) => Value::Array(
            items
                .iter()
                .enumerate()
                .map(|(index, item)| restore_nested(item, previous.get(index).unwrap_or(&Value::Null)))
                .collect(),
        ),
        (other, _) => other.clone(),
    }
}

pub fn infer_group(key: &str) -> &'static str {
    if key.starts_with("features.") {
        "feature"
    } else if key.starts_with("drivers.") {
        "provider"
    } else {
        "general"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn decodes_json_bools_and_numbers() {
        assert_eq!(decode(Some("true")), json!(true));
        assert_eq!(decode(Some("08")), json!(8));
        assert_eq!(decode(Some("1.5")), json!(1.5));
        assert_eq!(decode(Some(r#"{"tier":"free"}"#)), json!({"tier": "free"}));
        assert_eq!(decode(None), Value::Null);
        assert_eq!(decode(Some("")), json!(""));
    }

    #[test]
    fn masks_secret_fields_and_restores_the_placeholder() {
        let masked = mask(&json!({"api_key": "sk-live", "model": "glm"}));
        assert_eq!(masked, json!({"api_key": "********", "model": "********"}));
        let restored = restore(
            &json!({"api_key": "********", "model": "glm-new"}),
            Some(r#"{"api_key":"sk-live","model":"glm"}"#),
        );
        assert_eq!(restored["api_key"], json!("sk-live"));
        assert_eq!(restored["model"], json!("glm-new"));
    }
}
