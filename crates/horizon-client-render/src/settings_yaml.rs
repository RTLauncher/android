//! Lightweight zero-dependency YAML codec for `config/settings.yml`.
//!
//! Writes clean, human-readable 2-space block YAML with top-level sections
//! (`options`, `graphics`, `extras`, `mods`, `touch`, `preferences`).
//! Reads block YAML written by this module as well as legacy JSON documents.
use serde_json::{Map, Number, Value};

/// Serializes a JSON object into readable block-style YAML.
pub fn to_yaml(root: &Value) -> String {
    let mut out = String::new();
    let Some(obj) = root.as_object() else {
        return format!("{}\n", format_scalar(root));
    };
    let mut keys: Vec<&String> = obj.keys().collect();
    keys.sort_by_key(|k| match k.as_str() {
        "options" => (0, k.as_str()),
        "graphics" => (1, k.as_str()),
        "extras" => (2, k.as_str()),
        "mods" => (3, k.as_str()),
        "touch" => (4, k.as_str()),
        "preferences" => (5, k.as_str()),
        _ => (6, k.as_str()),
    });
    for (idx, key) in keys.into_iter().enumerate() {
        if idx > 0 {
            out.push('\n');
        }
        let val = &obj[key];
        let k_out = format_key(key);
        match val {
            Value::Object(map) => {
                if map.is_empty() {
                    out.push_str(&format!("{k_out}: {{}}\n"));
                } else {
                    out.push_str(&format!("{k_out}:\n"));
                    write_map(&mut out, map, 2);
                }
            }
            _ => out.push_str(&format!("{k_out}: {}\n", format_scalar(val))),
        }
    }
    out
}

fn write_map(out: &mut String, map: &Map<String, Value>, indent: usize) {
    let pad = " ".repeat(indent);
    for (key, val) in map {
        let k_out = format_key(key);
        match val {
            Value::Object(child) => {
                if child.is_empty() {
                    out.push_str(&format!("{pad}{k_out}: {{}}\n"));
                } else {
                    out.push_str(&format!("{pad}{k_out}:\n"));
                    write_map(out, child, indent + 2);
                }
            }
            _ => out.push_str(&format!("{pad}{k_out}: {}\n", format_scalar(val))),
        }
    }
}

fn format_key(key: &str) -> String {
    let safe = !key.is_empty()
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.');
    if safe {
        key.to_owned()
    } else {
        serde_json::to_string(key).unwrap_or_else(|_| format!("\"{key}\""))
    }
}

fn format_scalar(val: &Value) -> String {
    match val {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => {
            if s.is_empty() || needs_yaml_quotes(s) {
                serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
            } else {
                s.clone()
            }
        }
        // JSON arrays/objects are valid YAML 1.2 flow collections.
        Value::Array(_) | Value::Object(_) => {
            serde_json::to_string(val).unwrap_or_else(|_| "[]".into())
        }
    }
}

fn needs_yaml_quotes(s: &str) -> bool {
    if s.trim() != s
        || matches!(
            s,
            "true" | "false" | "null" | "~" | "yes" | "no" | "on" | "off"
                | "True" | "False" | "Null" | "YES" | "NO" | "ON" | "OFF"
        )
        || s.parse::<f64>().is_ok()
    {
        return true;
    }
    let first = s.chars().next().unwrap_or(' ');
    if matches!(
        first,
        '[' | ']' | '{' | '}' | '"' | '\'' | '&' | '*' | '!' | '|' | '>' | '%' | '@' | '`' | '?' | '-'
    ) {
        return true;
    }
    s.contains(": ") || s.ends_with(':') || s.contains('#') || s.contains('\n') || s.contains('\r')
}

/// Parses block-style YAML produced by [`to_yaml`] or JSON fallback.
pub fn parse_yaml(text: &str) -> Value {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Value::Object(Map::new());
    }
    if trimmed.starts_with('{') {
        if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
            return v;
        }
    }
    let lines: Vec<&str> = text.lines().collect();
    let (map, _) = parse_block(&lines, 0, 0);
    Value::Object(map)
}

fn parse_block(lines: &[&str], mut idx: usize, base_indent: usize) -> (Map<String, Value>, usize) {
    let mut map = Map::new();
    while idx < lines.len() {
        let raw = lines[idx].trim_end_matches('\r');
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            idx += 1;
            continue;
        }
        let indent = raw.bytes().take_while(|b| *b == b' ').count();
        if indent < base_indent {
            break;
        }
        if indent > base_indent {
            // Unexpected deeper indent; skip defensively without panicking.
            idx += 1;
            continue;
        }
        let Some((raw_key, raw_val)) = split_key_value(trimmed) else {
            idx += 1;
            continue;
        };
        let key = unquote(raw_key.trim());
        let val_str = raw_val.trim();
        idx += 1;
        if val_str.is_empty() {
            // Peek next non-empty, non-comment line for nested block indentation.
            let mut next = idx;
            while next < lines.len() {
                let nt = lines[next].trim();
                if !nt.is_empty() && !nt.starts_with('#') {
                    break;
                }
                next += 1;
            }
            if next < lines.len() {
                let next_indent = lines[next].bytes().take_while(|b| *b == b' ').count();
                if next_indent > indent {
                    let (child, after) = parse_block(lines, next, next_indent);
                    map.insert(key, Value::Object(child));
                    idx = after;
                    continue;
                }
            }
            map.insert(key, Value::Object(Map::new()));
        } else {
            map.insert(key, parse_scalar(val_str));
        }
    }
    (map, idx)
}

fn split_key_value(s: &str) -> Option<(&str, &str)> {
    let mut in_single = false;
    let mut in_double = false;
    let mut escaped = false;
    for (i, ch) in s.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if in_double {
            if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_single = false;
                in_double = false;
            }
            continue;
        }
        if in_single {
            if ch == '\'' {
                in_single = false;
            }
            continue;
        }
        match ch {
            '"' => in_double = true,
            '\'' => in_single = true,
            ':' => {
                let after = &s[i + 1..];
                if after.is_empty() || after.starts_with(' ') || after.starts_with('\t') {
                    return Some((&s[..i], after));
                }
            }
            _ => {}
        }
    }
    None
}

fn unquote(s: &str) -> String {
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        serde_json::from_str::<String>(s).unwrap_or_else(|_| s[1..s.len() - 1].to_owned())
    } else if s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2 {
        s[1..s.len() - 1].replace("''", "'")
    } else {
        s.to_owned()
    }
}

fn parse_scalar(raw: &str) -> Value {
    match raw {
        "null" | "~" => Value::Null,
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        "{}" => Value::Object(Map::new()),
        "[]" => Value::Array(Vec::new()),
        _ => {
            if (raw.starts_with('[') && raw.ends_with(']'))
                || (raw.starts_with('{') && raw.ends_with('}'))
                || (raw.starts_with('"') && raw.ends_with('"') && raw.len() >= 2)
            {
                if let Ok(v) = serde_json::from_str::<Value>(raw) {
                    return v;
                }
            }
            if raw.starts_with('\'') && raw.ends_with('\'') && raw.len() >= 2 {
                return Value::String(raw[1..raw.len() - 1].replace("''", "'"));
            }
            if let Ok(i) = raw.parse::<i64>() {
                return Value::Number(Number::from(i));
            }
            if let Ok(f) = raw.parse::<f64>()
                && let Some(n) = Number::from_f64(f)
            {
                return Value::Number(n);
            }
            Value::String(raw.to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_nested_settings_bundle() {
        let doc = serde_json::json!({
            "options": {
                "fov": 0.5,
                "enableVsync": true,
                "lang": "en_us",
                "resourcePacks": ["vanilla", "file/pack.zip"],
                "key_key.attack": "key.mouse.left"
            },
            "graphics": {
                "graphicsApi": "vulkan",
                "resolutionScale": 80
            },
            "touch": {
                "quick_keys_pos": [0.02, 0.04],
                "virtual_mouse_pos": [0.5, 0.5],
                "virtual_mouse_icon": ""
            },
            "preferences": {}
        });
        let yaml = to_yaml(&doc);
        assert!(yaml.starts_with("options:\n"));
        assert!(yaml.contains("graphics:\n"));
        assert!(yaml.contains("  graphicsApi: vulkan\n"));
        assert!(yaml.contains("  quick_keys_pos: [0.02,0.04]\n"));
        let parsed = parse_yaml(&yaml);
        assert_eq!(parsed, doc);
    }

    #[test]
    fn parses_legacy_json_fallback() {
        let parsed = parse_yaml(r#"{"options":{"fov":1},"graphics":{"graphicsApi":"opengl"}}"#);
        assert_eq!(parsed["graphics"]["graphicsApi"], "opengl");
    }
}
