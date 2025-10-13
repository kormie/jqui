use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::Text,
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::{app::App, json::highlight::JsonHighlight};

use super::theme::Theme;

/// Input panel displaying the JSON input
pub struct InputPanel;

impl InputPanel {
    /// Draw the input panel
    pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
        let is_focused = app.focus() == 0;

        // Highlight JSON
        let lines = JsonHighlight::highlight(app.input_json());
        let text = Text::from(lines);

        let border_style = if is_focused {
            Style::default().fg(Theme::focus())
        } else {
            Style::default().fg(Theme::border())
        };

        let block = Block::default()
            .title(" Input JSON [1] ")
            .borders(Borders::ALL)
            .border_style(border_style);

        let paragraph = Paragraph::new(text)
            .block(block)
            .wrap(Wrap { trim: false })
            .scroll((0, 0));

        frame.render_widget(paragraph, area);

        // Show scroll indicator if content is larger than area
        if app.input_json().lines().count() > (area.height as usize - 2) {
            Self::draw_scroll_indicator(frame, area);
        }
    }

    /// Draw a scroll indicator
    fn draw_scroll_indicator(frame: &mut Frame, area: Rect) {
        let indicator = Paragraph::new("↓")
            .style(
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            );

        let indicator_area = Rect {
            x: area.x + area.width - 3,
            y: area.y + area.height - 2,
            width: 1,
            height: 1,
        };

        frame.render_widget(indicator, indicator_area);
    }
}
