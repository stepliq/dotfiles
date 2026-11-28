use serde_json::Value;

pub fn as_bool(v: &Value) -> Option<bool> {
    match v {
        Value::Bool(b) => Some(*b),
        Value::Number(n) => n.as_i64().map(|i| i != 0),
        Value::String(s) => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Some(true),
            "false" | "0" | "no" | "off" => Some(false),
            _ => None,
        },
        _ => None,
    }
}

pub fn as_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Number(n) => n.as_i64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

pub fn as_string(v: &Value) -> Option<String> {
    match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string().trim_matches('"').to_string()),
    }
}

pub fn yn(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => "yes",
        Some(false) => "no",
        None => "?",
    }
}

pub fn strip_prefix(s: &str, prefix: &str) -> String {
    s.strip_prefix(prefix).unwrap_or(s).to_string()
}

pub fn split_options(v: Option<&Value>, prefix: &str) -> Vec<String> {
    let Some(v) = v else {
        return Vec::new();
    };
    let items: Vec<String> = match v {
        Value::Array(arr) => arr.iter().filter_map(as_string).collect(),
        Value::String(s) => {
            if let Ok(arr) = serde_json::from_str::<Vec<String>>(s) {
                arr
            } else {
                s.split(',')
                    .map(|p| p.trim().to_string())
                    .filter(|p| !p.is_empty())
                    .collect()
            }
        }
        _ => return Vec::new(),
    };
    items
        .into_iter()
        .map(|s| strip_prefix(&s, prefix))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;
    use serde_json::json;

    #[test]
    fn bool_from_stringish() {
        assert_eq!(as_bool(&json!("true")), Some(true));
        assert_eq!(as_bool(&json!("false")), Some(false));
        assert_eq!(as_bool(&json!(true)), Some(true));
        assert_eq!(as_bool(&json!(0)), Some(false));
    }

    #[test]
    fn options_csv_and_array() {
        assert_eq!(
            split_options(Some(&json!("a,b, c")), ""),
            vec!["a", "b", "c"]
        );
        assert_eq!(
            split_options(
                Some(&json!(["equalizer_preset_default", "equalizer_preset_treble"])),
                "equalizer_preset_"
            ),
            vec!["default", "treble"]
        );
    }
}
