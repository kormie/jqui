use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::{app::App, jq::syntax::JqSyntax};

use super::theme::Theme;

/// Query panel displaying the query builder
pub struct QueryPanel;

impl QueryPanel {
    /// Draw the query panel
    pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
        let is_focused = app.focus() == 1;

        let border_style = if is_focused {
            Style::default().fg(Theme::focus())
        } else {
            Style::default().fg(Theme::border())
        };

        let block = Block::default()
            .title(" Query Builder [2] ")
            .borders(Borders::ALL)
            .border_style(border_style);

        // Build the query content
        let content = Self::build_content(app);

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: false });

        frame.render_widget(paragraph, area);
    }

    /// Build the content for the query panel
    fn build_content(app: &App) -> Vec<Line<'static>> {
        let mut lines = Vec::new();
        let query = app.query();
        let selected_idx = app.selected_operation();
        let operations = app.query_builder().operations();

        // Show the current query with syntax highlighting
        lines.push(Line::from(vec![Span::styled(
            "Current Query: ",
            Style::default().fg(Color::DarkGray),
        )]));

        // Highlight the query
        let highlighted = JqSyntax::highlight(&query);
        lines.push(Line::from(highlighted));

        lines.push(Line::from(""));

        // Show query steps (visual representation)
        lines.push(Line::from(vec![Span::styled(
            "Query Steps:",
            Style::default().fg(Color::DarkGray),
        )]));

        // Show each operation with selection indicator
        for (i, operation) in operations.iter().enumerate() {
            let is_selected = i == selected_idx;
            let prefix = if is_selected { "→ " } else { "  " };

            let style = if is_selected {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
                    .bg(Color::DarkGray)
            } else {
                Style::default().fg(Color::Cyan)
            };

            lines.push(Line::from(vec![
                Span::styled(
                    format!("{}{}", prefix, i + 1),
                    if is_selected {
                        Style::default()
                            .fg(Color::Yellow)
                            .add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(Color::Yellow)
                    },
                ),
                Span::styled(". ", Style::default().fg(Color::Yellow)),
                Span::styled(operation.to_string(), style),
            ]));
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![Span::styled(
            "Press [a] to add, [d] to delete, [↑/↓] to navigate",
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::ITALIC),
        )]));

        lines
    }
}
