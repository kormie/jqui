use crate::error::{JquiError, Result};
use serde_json::Value;

/// JSON parser and validator
pub struct JsonParser;

impl JsonParser {
    /// Parse JSON string into Value
    pub fn parse(json_str: &str) -> Result<Value> {
        serde_json::from_str(json_str).map_err(|e| JquiError::JsonParse(e))
    }

    /// Validate JSON string without parsing into Value
    pub fn validate(json_str: &str) -> Result<()> {
        Self::parse(json_str)?;
        Ok(())
    }

    /// Pretty print JSON with custom indentation
    pub fn pretty_print(value: &Value, indent: usize) -> String {
        serde_json::to_string_pretty(value)
            .unwrap_or_else(|_| value.to_string())
            .lines()
            .map(|line| {
                if line.trim().is_empty() {
                    line.to_string()
                } else {
                    format!("{:indent$}{}", "", line, indent = indent)
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Get the type of a JSON value as a string
    pub fn value_type(value: &Value) -> &'static str {
        match value {
            Value::Null => "null",
            Value::Bool(_) => "boolean",
            Value::Number(_) => "number",
            Value::String(_) => "string",
            Value::Array(_) => "array",
            Value::Object(_) => "object",
        }
    }

    /// Count items in a JSON value (array length or object keys)
    pub fn count_items(value: &Value) -> Option<usize> {
        match value {
            Value::Array(arr) => Some(arr.len()),
            Value::Object(obj) => Some(obj.len()),
            _ => None,
        }
    }

    /// Extract all keys from an object recursively
    pub fn extract_keys(value: &Value) -> Vec<String> {
        let mut keys = Vec::new();
        Self::extract_keys_recursive(value, &mut keys, "");
        keys
    }

    fn extract_keys_recursive(value: &Value, keys: &mut Vec<String>, prefix: &str) {
        match value {
            Value::Object(obj) => {
                for (key, val) in obj {
                    let full_key = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{}.{}", prefix, key)
                    };
                    keys.push(full_key.clone());
                    Self::extract_keys_recursive(val, keys, &full_key);
                }
            }
            Value::Array(arr) => {
                for (idx, val) in arr.iter().enumerate() {
                    let full_key = format!("{}[{}]", prefix, idx);
                    Self::extract_keys_recursive(val, keys, &full_key);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_json() {
        let json = r#"{"name": "test", "value": 42}"#;
        assert!(JsonParser::parse(json).is_ok());
    }

    #[test]
    fn test_parse_invalid_json() {
        let json = r#"{"name": "test"#;
        assert!(JsonParser::parse(json).is_err());
    }

    #[test]
    fn test_value_type() {
        let value = serde_json::json!({"test": "value"});
        assert_eq!(JsonParser::value_type(&value), "object");

        let value = serde_json::json!([1, 2, 3]);
        assert_eq!(JsonParser::value_type(&value), "array");
    }

    #[test]
    fn test_extract_keys() {
        let value = serde_json::json!({
            "user": {
                "name": "Alice",
                "age": 30
            }
        });
        let keys = JsonParser::extract_keys(&value);
        assert!(keys.contains(&"user".to_string()));
        assert!(keys.contains(&"user.name".to_string()));
        assert!(keys.contains(&"user.age".to_string()));
    }
}
