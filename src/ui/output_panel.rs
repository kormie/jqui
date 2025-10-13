use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::{app::App, json::highlight::JsonHighlight};

use super::theme::Theme;

/// Output panel displaying query results
pub struct OutputPanel;

impl OutputPanel {
    /// Draw the output panel
    pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
        let is_focused = app.focus() == 2;

        let border_style = if is_focused {
            Style::default().fg(Theme::focus())
        } else {
            Style::default().fg(Theme::border())
        };

        let block = Block::default()
            .title(" Output Preview [3] ")
            .borders(Borders::ALL)
            .border_style(border_style);

        // Build content based on whether we have output or error
        let content = if let Some(error) = app.error() {
            Self::build_error_content(error)
        } else if let Some(output) = app.output() {
            Self::build_output_content(output)
        } else {
            Self::build_empty_content()
        };

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((0, 0));

        frame.render_widget(paragraph, area);
    }

    /// Build content for successful output
    fn build_output_content(output: &str) -> Text<'static> {
        // Try to parse as JSON for highlighting
        if let Ok(json_value) = serde_json::from_str::<serde_json::Value>(output) {
            let formatted = serde_json::to_string_pretty(&json_value)
                .unwrap_or_else(|_| output.to_string());
            
            let lines = JsonHighlight::highlight(&formatted);
            
            // Add result count at the bottom
            let mut all_lines = lines;
            all_lines.push(Line::from(""));
            all_lines.push(Line::from(vec![
                Span::styled(
                    Self::format_result_info(&json_value),
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]));
            
            Text::from(all_lines)
        } else {
            // Not JSON, just display as-is
            let mut lines: Vec<Line> = output
                .lines()
                .map(|line| Line::from(line.to_string()))
                .collect();
            
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{} line(s)", output.lines().count()),
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]));
            
            Text::from(lines)
        }
    }

    /// Build content for errors
    fn build_error_content(error: &str) -> Text<'static> {
        let lines = vec![
            Line::from(vec![
                Span::styled("Error: ", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(error.to_string(), Style::default().fg(Color::Red)),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "Check your query syntax and try again",
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]),
        ];
        Text::from(lines)
    }

    /// Build content when there's no output yet
    fn build_empty_content() -> Text<'static> {
        let lines = vec![
            Line::from(vec![
                Span::styled(
                    "No output yet",
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]),
            Line::from(""),
            Line::from(vec![
                Span::styled(
                    "Build a query to see results here",
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]),
        ];
        Text::from(lines)
    }

    /// Format result information
    fn format_result_info(value: &serde_json::Value) -> String {
        match value {
            serde_json::Value::Array(arr) => {
                format!("{} item(s) in array", arr.len())
            }
            serde_json::Value::Object(obj) => {
                format!("{} key(s) in object", obj.len())
            }
            serde_json::Value::String(s) => {
                format!("String ({} chars)", s.len())
            }
            serde_json::Value::Number(n) => {
                format!("Number: {}", n)
            }
            serde_json::Value::Bool(b) => {
                format!("Boolean: {}", b)
            }
            serde_json::Value::Null => {
                "Null value".to_string()
            }
        }
    }
}
