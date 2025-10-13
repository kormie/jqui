use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

use super::theme::Theme;

/// Help overlay
pub struct HelpOverlay;

impl HelpOverlay {
    /// Draw the help overlay
    pub fn draw(frame: &mut Frame, area: Rect) {
        // Calculate the centered rectangle
        let popup_area = Self::centered_rect(80, 80, area);

        // Clear the area
        frame.render_widget(Clear, popup_area);

        // Create the help content
        let content = Self::build_help_content();

        let block = Block::default()
            .title(" Help - Press any key to close ")
            .title_alignment(Alignment::Center)
            .borders(Borders::ALL)
            .border_style(
                Style::default()
                    .fg(Theme::focus())
                    .add_modifier(Modifier::BOLD),
            )
            .style(Style::default().bg(Color::Black));

        let paragraph = Paragraph::new(content)
            .block(block)
            .alignment(Alignment::Left);

        frame.render_widget(paragraph, popup_area);
    }

    /// Build the help content
    fn build_help_content() -> Vec<Line<'static>> {
        vec![
            Line::from(""),
            Line::from(vec![Span::styled(
                "jqui - Interactive jq Query Builder",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Keyboard Shortcuts:",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(""),
            Self::shortcut_line("a", "Add new filter/operation to query"),
            Self::shortcut_line("e", "Edit current query step"),
            Self::shortcut_line("d", "Delete last query step"),
            Self::shortcut_line("u", "Undo last change"),
            Self::shortcut_line("r", "Redo last undone change"),
            Self::shortcut_line("Alt+c", "Copy query to clipboard"),
            Self::shortcut_line("s", "Save query to file"),
            Self::shortcut_line("Tab", "Cycle focus between panels"),
            Self::shortcut_line("↑/↓", "Navigate query steps"),
            Self::shortcut_line("Enter", "Apply/confirm"),
            Self::shortcut_line("Esc", "Cancel current operation"),
            Self::shortcut_line("?", "Show/hide this help"),
            Self::shortcut_line("q", "Quit application"),
            Self::shortcut_line("Ctrl+C", "Force quit"),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Workflow:",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from("  1. Load JSON data (via file or stdin)"),
            Line::from("  2. Press 'a' to add operations/filters"),
            Line::from("  3. See live results in the output panel"),
            Line::from("  4. Refine with 'd' to delete or 'u' to undo"),
            Line::from("  5. Copy final query with Alt+c"),
            Line::from(""),
            Line::from(vec![Span::styled(
                "Tips:",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            )]),
            Line::from(""),
            Line::from("  • Use Tab to navigate between panels"),
            Line::from("  • Build queries incrementally for best results"),
            Line::from("  • Check the output panel for errors"),
            Line::from("  • Query history is saved for undo/redo"),
            Line::from(""),
            Line::from(vec![Span::styled(
                "For more info, visit: https://github.com/kormie/jqui",
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::ITALIC),
            )]),
        ]
    }

    /// Create a shortcut line
    fn shortcut_line(key: &str, description: &str) -> Line<'static> {
        Line::from(vec![
            Span::raw("  "),
            Span::styled(
                format!("{:12}", key),
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" - "),
            Span::styled(description.to_string(), Style::default().fg(Color::White)),
        ])
    }

    /// Create a centered rectangle
    fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
        let popup_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ])
            .split(r);

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ])
            .split(popup_layout[1])[1]
    }
}
