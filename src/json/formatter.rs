use serde_json::Value;

/// JSON formatter with various options
pub struct JsonFormatter;

impl JsonFormatter {
    /// Format JSON with default settings (2-space indent)
    pub fn format(value: &Value) -> String {
        Self::format_with_indent(value, 2)
    }

    /// Format JSON with custom indentation
    pub fn format_with_indent(value: &Value, indent: usize) -> String {
        let json_str = serde_json::to_string_pretty(value).unwrap_or_else(|_| value.to_string());

        if indent == 2 {
            return json_str;
        }

        // Adjust indentation if not 2 spaces
        json_str
            .lines()
            .map(|line| {
                let leading_spaces = line.len() - line.trim_start().len();
                let adjusted_spaces = (leading_spaces / 2) * indent;
                format!("{}{}", " ".repeat(adjusted_spaces), line.trim_start())
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Format JSON compactly (no whitespace)
    pub fn format_compact(value: &Value) -> String {
        serde_json::to_string(value).unwrap_or_else(|_| value.to_string())
    }

    /// Truncate long JSON for preview (useful for large files)
    pub fn format_preview(value: &Value, max_lines: usize) -> String {
        let formatted = Self::format(value);
        let lines: Vec<&str> = formatted.lines().collect();

        if lines.len() <= max_lines {
            formatted
        } else {
            let preview = lines[..max_lines].join("\n");
            format!(
                "{}
... ({} more lines)",
                preview,
                lines.len() - max_lines
            )
        }
    }

    /// Format with line numbers
    pub fn format_with_line_numbers(value: &Value) -> String {
        Self::format(value)
            .lines()
            .enumerate()
            .map(|(i, line)| format!("{:4} | {}", i + 1, line))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_format() {
        let value = json!({"name": "test", "age": 30});
        let formatted = JsonFormatter::format(&value);
        assert!(formatted.contains("name"));
        assert!(formatted.contains("test"));
    }

    #[test]
    fn test_format_compact() {
        let value = json!({"name": "test", "age": 30});
        let compact = JsonFormatter::format_compact(&value);
        assert!(!compact.contains('\n'));
    }

    #[test]
    fn test_format_preview() {
        let value = json!({
            "line1": 1,
            "line2": 2,
            "line3": 3,
            "line4": 4,
            "line5": 5,
        });
        let preview = JsonFormatter::format_preview(&value, 3);
        assert!(preview.contains("..."));
    }
}
