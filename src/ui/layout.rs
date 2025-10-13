use ratatui::{
    layout::{Constraint, Direction, Layout as RatatuiLayout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use crate::app::App;

use super::{
    help::HelpOverlay, input_panel::InputPanel, output_panel::OutputPanel, query_panel::QueryPanel,
    theme::Theme,
};

/// Main layout manager
pub struct Layout;

impl Layout {
    /// Draw the entire UI
    pub fn draw(frame: &mut Frame, app: &App) {
        let size = frame.size();

        // Create main layout: header + body + footer
        let chunks = RatatuiLayout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // Header
                Constraint::Min(10),   // Body
                Constraint::Length(2), // Footer
            ])
            .split(size);

        // Draw header
        Self::draw_header(frame, chunks[0]);

        // Draw body (3 panels)
        Self::draw_body(frame, chunks[1], app);

        // Draw footer
        Self::draw_footer(frame, chunks[2], app);

        // Draw help overlay if needed
        if app.show_help() {
            HelpOverlay::draw(frame, size);
        }

        // Draw operation selector if active
        if let Some(selector) = app.operation_selector() {
            selector.draw(frame, size);
        }

        // Draw input dialog if active (on top of everything)
        if let Some(dialog) = app.input_dialog() {
            dialog.draw(frame, size);
        }
    }

    /// Draw the header
    fn draw_header(frame: &mut Frame, area: Rect) {
        let title = Paragraph::new("jqui - Interactive jq Query Builder")
            .style(
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Theme::border())),
            );
        frame.render_widget(title, area);
    }

    /// Draw the main body (3 panels)
    fn draw_body(frame: &mut Frame, area: Rect, app: &App) {
        let chunks = RatatuiLayout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage(30), // Input panel
                Constraint::Percentage(30), // Query panel
                Constraint::Percentage(40), // Output panel
            ])
            .split(area);

        // Draw each panel
        InputPanel::draw(frame, chunks[0], app);
        QueryPanel::draw(frame, chunks[1], app);
        OutputPanel::draw(frame, chunks[2], app);
    }

    /// Draw the footer with keyboard shortcuts
    fn draw_footer(frame: &mut Frame, area: Rect, app: &App) {
        let shortcuts = if app.show_help() {
            "Press any key to close help"
        } else {
            "[a]dd [e]dit [d]elete [u]ndo [r]edo [c]opy [?]help [q]uit"
        };

        let footer = Paragraph::new(shortcuts)
            .style(Style::default().fg(Color::DarkGray))
            .block(
                Block::default()
                    .borders(Borders::TOP)
                    .border_style(Style::default().fg(Theme::border())),
            );
        frame.render_widget(footer, area);
    }
}
