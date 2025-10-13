use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

/// Syntax highlighter for jq queries
pub struct JqSyntax;

impl JqSyntax {
    /// Highlight a jq query string
    pub fn highlight(query: &str) -> Vec<Span<'static>> {
        let mut spans = Vec::new();
        let mut current = String::new();
        let mut in_string = false;
        let mut escape_next = false;

        for ch in query.chars() {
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
                ' ' | '|' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ';' if !in_string => {
                    if !current.is_empty() {
                        spans.push(Self::style_token(&current));
                        current.clear();
                    }
                    spans.push(Self::style_operator(ch));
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

    /// Style a token based on its type
    fn style_token(token: &str) -> Span<'static> {
        let style = if Self::is_keyword(token) {
            Style::default()
                .fg(Color::Magenta)
                .add_modifier(Modifier::BOLD)
        } else if Self::is_function(token) {
            Style::default().fg(Color::Cyan)
        } else if token.starts_with('.') {
            Style::default().fg(Color::Yellow)
        } else if token.parse::<f64>().is_ok() {
            Style::default().fg(Color::Blue)
        } else {
            Style::default()
        };

        Span::styled(token.to_string(), style)
    }

    /// Style an operator
    fn style_operator(op: char) -> Span<'static> {
        let style = Style::default().fg(Color::White);
        Span::styled(op.to_string(), style)
    }

    /// Check if a token is a keyword
    fn is_keyword(token: &str) -> bool {
        matches!(
            token,
            "if" | "then"
                | "else"
                | "elif"
                | "end"
                | "and"
                | "or"
                | "not"
                | "try"
                | "catch"
                | "as"
                | "def"
        )
    }

    /// Check if a token is a function
    fn is_function(token: &str) -> bool {
        matches!(
            token,
            "select"
                | "map"
                | "sort"
                | "sort_by"
                | "group_by"
                | "unique"
                | "unique_by"
                | "reverse"
                | "keys"
                | "values"
                | "length"
                | "add"
                | "min"
                | "max"
                | "has"
                | "in"
                | "contains"
                | "startswith"
                | "endswith"
                | "split"
                | "join"
                | "type"
                | "empty"
                | "error"
                | "range"
                | "floor"
                | "ceil"
                | "round"
                | "sqrt"
        )
    }

    /// Convert highlighted spans to a Line
    pub fn to_line(query: &str) -> Line<'static> {
        Line::from(Self::highlight(query))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_highlight_simple() {
        let spans = JqSyntax::highlight(".");
        assert_eq!(spans.len(), 1);
    }

    #[test]
    fn test_highlight_with_pipe() {
        let spans = JqSyntax::highlight(".items | select(.active)");
        assert!(spans.len() > 1);
    }

    #[test]
    fn test_highlight_with_string() {
        let spans = JqSyntax::highlight(r#".name == "Alice""#);
        assert!(spans.len() >= 3);
    }
}
