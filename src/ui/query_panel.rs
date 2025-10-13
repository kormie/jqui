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
        let query = app.query();
        let content = Self::build_content(&query);

        let paragraph = Paragraph::new(content)
            .block(block)
            .wrap(Wrap { trim: false });

        frame.render_widget(paragraph, area);
    }

    /// Build the content for the query panel
    fn build_content(query: &str) -> Vec<Line<'static>> {
        let mut lines = Vec::new();

        // Show the current query with syntax highlighting
        lines.push(Line::from(vec![
            Span::styled("Current Query: ", Style::default().fg(Color::DarkGray)),
        ]));

        // Highlight the query
        let highlighted = JqSyntax::highlight(query);
        lines.push(Line::from(highlighted));

        lines.push(Line::from(""));

        // Show query steps (visual representation)
        lines.push(Line::from(vec![
            Span::styled("Query Steps:", Style::default().fg(Color::DarkGray)),
        ]));

        // Split query by pipes and show as steps
        for (i, step) in query.split(" | ").enumerate() {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("  {}. ", i + 1),
                    Style::default().fg(Color::Yellow),
                ),
                Span::styled(step.trim().to_string(), Style::default().fg(Color::Cyan)),
            ]));
        }

        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(
                "Press [a] to add operation, [d] to delete last step",
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::ITALIC),
            ),
        ]));

        lines
    }
}
