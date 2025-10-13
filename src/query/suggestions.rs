use super::operations::Operation;
use serde_json::Value;

/// Provides context-aware suggestions for query building
pub struct QuerySuggestions;

impl QuerySuggestions {
    /// Get suggestions based on current JSON value and context
    pub fn suggest_operations(json_value: &Value) -> Vec<Operation> {
        let mut suggestions = Vec::new();

        match json_value {
            Value::Object(obj) => {
                // Suggest field access for each key
                for key in obj.keys() {
                    suggestions.push(Operation::Field(key.clone()));
                }

                // Common object operations
                suggestions.push(Operation::Keys);
                suggestions.push(Operation::Values);
                suggestions.push(Operation::ToEntries);
            }
            Value::Array(arr) => {
                // Array operations
                suggestions.push(Operation::ArrayIterator);
                suggestions.push(Operation::Length);
                suggestions.push(Operation::First);
                suggestions.push(Operation::Last);
                suggestions.push(Operation::Sort);
                suggestions.push(Operation::Reverse);
                suggestions.push(Operation::Unique);
                suggestions.push(Operation::Flatten);
                suggestions.push(Operation::Add);
                suggestions.push(Operation::Min);
                suggestions.push(Operation::Max);

                // If array has objects, suggest field-based operations
                if let Some(Value::Object(first_obj)) = arr.first() {
                    for key in first_obj.keys() {
                        suggestions.push(Operation::SortBy(format!(".{}", key)));
                        suggestions.push(Operation::GroupBy(format!(".{}", key)));
                        suggestions.push(Operation::UniqueBy(format!(".{}", key)));
                    }
                }
            }
            Value::String(_) => {
                // String operations
                suggestions.push(Operation::Length);
                suggestions.push(Operation::Type);
                suggestions.push(Operation::Split(" ".to_string()));
            }
            Value::Number(_) | Value::Bool(_) | Value::Null => {
                // Basic operations for primitives
                suggestions.push(Operation::Type);
            }
        }

        suggestions
    }

    /// Get field suggestions from a JSON object
    pub fn suggest_fields(json_value: &Value) -> Vec<String> {
        let mut fields = Vec::new();
        Self::extract_fields_recursive(json_value, &mut fields, String::new());
        fields.sort();
        fields.dedup();
        fields
    }

    /// Extract fields recursively with dot notation
    fn extract_fields_recursive(value: &Value, fields: &mut Vec<String>, prefix: String) {
        if let Value::Object(obj) = value {
            for (key, val) in obj {
                let field_path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{}.{}", prefix, key)
                };

                fields.push(field_path.clone());

                // Recurse for nested objects (but limit depth)
                if prefix.chars().filter(|&c| c == '.').count() < 3 {
                    Self::extract_fields_recursive(val, fields, field_path);
                }
            }
        }
    }

    /// Suggest filter conditions based on value type
    pub fn suggest_filters(json_value: &Value) -> Vec<String> {
        let mut filters = Vec::new();

        match json_value {
            Value::Object(obj) => {
                for key in obj.keys() {
                    // Suggest common filter patterns
                    filters.push(format!(".{} != null", key));
                    filters.push(format!("has(\"{}\")", key));

                    if let Some(val) = obj.get(key) {
                        match val {
                            Value::Bool(_) => {
                                filters.push(format!(".{}", key));
                                filters.push(format!("not .{}", key));
                            }
                            Value::Number(_) => {
                                filters.push(format!(".{} > 0", key));
                                filters.push(format!(".{} < 100", key));
                            }
                            Value::String(_) => {
                                filters.push(format!(".{} | length > 0", key));
                            }
                            Value::Array(_) => {
                                filters.push(format!(".{} | length > 0", key));
                            }
                            _ => {}
                        }
                    }
                }
            }
            _ => {}
        }

        filters
    }

    /// Get all available operations (for operation picker)
    pub fn all_operations() -> Vec<(String, String, Operation)> {
        vec![
            // Access
            (
                "Access".to_string(),
                "Field access".to_string(),
                Operation::Field("field".to_string()),
            ),
            (
                "Access".to_string(),
                "Array elements".to_string(),
                Operation::ArrayIterator,
            ),
            (
                "Access".to_string(),
                "Array index".to_string(),
                Operation::ArrayIndex(0),
            ),
            // Filter
            (
                "Filter".to_string(),
                "Select condition".to_string(),
                Operation::Select(".condition".to_string()),
            ),
            (
                "Filter".to_string(),
                "Has key".to_string(),
                Operation::Has("key".to_string()),
            ),
            // Transform
            (
                "Transform".to_string(),
                "Map".to_string(),
                Operation::Map(".expr".to_string()),
            ),
            ("Transform".to_string(), "Sort".to_string(), Operation::Sort),
            (
                "Transform".to_string(),
                "Sort by field".to_string(),
                Operation::SortBy(".field".to_string()),
            ),
            (
                "Transform".to_string(),
                "Group by".to_string(),
                Operation::GroupBy(".field".to_string()),
            ),
            (
                "Transform".to_string(),
                "Unique".to_string(),
                Operation::Unique,
            ),
            (
                "Transform".to_string(),
                "Reverse".to_string(),
                Operation::Reverse,
            ),
            // Extract
            ("Extract".to_string(), "Keys".to_string(), Operation::Keys),
            (
                "Extract".to_string(),
                "Values".to_string(),
                Operation::Values,
            ),
            (
                "Extract".to_string(),
                "Length".to_string(),
                Operation::Length,
            ),
            ("Extract".to_string(), "Type".to_string(), Operation::Type),
            ("Extract".to_string(), "First".to_string(), Operation::First),
            ("Extract".to_string(), "Last".to_string(), Operation::Last),
            // Aggregate
            (
                "Aggregate".to_string(),
                "Add/Sum".to_string(),
                Operation::Add,
            ),
            (
                "Aggregate".to_string(),
                "Minimum".to_string(),
                Operation::Min,
            ),
            (
                "Aggregate".to_string(),
                "Maximum".to_string(),
                Operation::Max,
            ),
            // String
            (
                "String".to_string(),
                "Split".to_string(),
                Operation::Split(" ".to_string()),
            ),
            (
                "String".to_string(),
                "Join".to_string(),
                Operation::Join(" ".to_string()),
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_suggest_operations_object() {
        let value = json!({"name": "Alice", "age": 30});
        let suggestions = QuerySuggestions::suggest_operations(&value);

        assert!(suggestions
            .iter()
            .any(|op| matches!(op, Operation::Field(f) if f == "name")));
        assert!(suggestions.iter().any(|op| matches!(op, Operation::Keys)));
    }

    #[test]
    fn test_suggest_operations_array() {
        let value = json!([1, 2, 3]);
        let suggestions = QuerySuggestions::suggest_operations(&value);

        assert!(suggestions
            .iter()
            .any(|op| matches!(op, Operation::ArrayIterator)));
        assert!(suggestions.iter().any(|op| matches!(op, Operation::Length)));
        assert!(suggestions.iter().any(|op| matches!(op, Operation::Sort)));
    }

    #[test]
    fn test_suggest_fields() {
        let value = json!({
            "user": {
                "name": "Alice",
                "address": {
                    "city": "NYC"
                }
            }
        });
        let fields = QuerySuggestions::suggest_fields(&value);

        assert!(fields.contains(&"user".to_string()));
        assert!(fields.contains(&"user.name".to_string()));
        assert!(fields.contains(&"user.address".to_string()));
    }
}
