use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

/// Syntax highlighter for JSON
pub struct JsonHighlight;

impl JsonHighlight {
    /// Highlight a JSON string
    pub fn highlight(json_str: &str) -> Vec<Line<'static>> {
        json_str
            .lines()
            .map(|line| Line::from(Self::highlight_line(line)))
            .collect()
    }

    /// Highlight a single line of JSON
    fn highlight_line(line: &str) -> Vec<Span<'static>> {
        let mut spans = Vec::new();
        let mut current = String::new();
        let mut in_string = false;
        let mut escape_next = false;

        for ch in line.chars() {
            if escape_next {
                current.push(ch);
                escape_next = false;
                continue;
            }

            match ch {
                '"' if !in_string => {
                    if !current.is_empty() {
                        spans.push(Self::style_token(&current));
                        current.clear();
                    }
                    in_string = true;
                    current.push(ch);
                }
                '"' if in_string => {
                    current.push(ch);
                    spans.push(Span::styled(
                        current.clone(),
                        Style::default().fg(Color::Green),
                    ));
                    current.clear();
                    in_string = false;
                }
                '\\' if in_string => {
                    escape_next = true;
                    current.push(ch);
                }
                ':' | ',' | '{' | '}' | '[' | ']' if !in_string => {
                    if !current.is_empty() {
                        spans.push(Self::style_token(&current));
                        current.clear();
                    }
                    spans.push(Span::styled(
                        ch.to_string(),
                        Style::default().fg(Color::White),
                    ));
                }
                ' ' if !in_string => {
                    if !current.is_empty() {
                        spans.push(Self::style_token(&current));
                        current.clear();
                    }
                    spans.push(Span::raw(" ".to_string()));
                }
                _ => {
                    current.push(ch);
                }
            }
        }

        if !current.is_empty() {
            if in_string {
                spans.push(Span::styled(current, Style::default().fg(Color::Green)));
            } else {
                spans.push(Self::style_token(&current));
            }
        }

        spans
    }

    /// Style a token based on its content
    fn style_token(token: &str) -> Span<'static> {
        let trimmed = token.trim();
        let style = if trimmed == "null" {
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::ITALIC)
        } else if trimmed == "true" || trimmed == "false" {
            Style::default().fg(Color::Yellow)
        } else if trimmed.parse::<f64>().is_ok() {
            Style::default().fg(Color::Cyan)
        } else {
            Style::default()
        };

        Span::styled(token.to_string(), style)
    }

    /// Highlight JSON with dimmed line numbers
    pub fn highlight_with_line_numbers(json_str: &str) -> Vec<Line<'static>> {
        json_str
            .lines()
            .enumerate()
            .map(|(i, line)| {
                let mut spans = vec![Span::styled(
                    format!("{:4} │ ", i + 1),
                    Style::default().fg(Color::DarkGray),
                )];
                spans.extend(Self::highlight_line(line));
                Line::from(spans)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_highlight_simple() {
        let json = r#"{"name": "test"}"#;
        let lines = JsonHighlight::highlight(json);
        assert_eq!(lines.len(), 1);
    }

    #[test]
    fn test_highlight_multiline() {
        let json = r#"{
  "name": "test",
  "age": 30
}"#;
        let lines = JsonHighlight::highlight(json);
        assert_eq!(lines.len(), 4);
    }
}
