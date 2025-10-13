use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

use super::theme::Theme;

/// Input dialog for collecting user input
#[derive(Debug, Clone)]
pub struct InputDialog {
    /// The prompt/question to display
    prompt: String,
    /// Current input value
    input: String,
    /// Cursor position
    cursor_pos: usize,
}

impl InputDialog {
    /// Create a new input dialog with a prompt
    pub fn new(prompt: String) -> Self {
        Self {
            prompt,
            input: String::new(),
            cursor_pos: 0,
        }
    }

    /// Get the current input value
    pub fn input(&self) -> &str {
        &self.input
    }

    /// Add a character at cursor position
    pub fn add_char(&mut self, c: char) {
        self.input.insert(self.cursor_pos, c);
        self.cursor_pos += 1;
    }

    /// Remove character before cursor (backspace)
    pub fn backspace(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            self.input.remove(self.cursor_pos);
        }
    }

    /// Remove character at cursor (delete)
    pub fn delete(&mut self) {
        if self.cursor_pos < self.input.len() {
            self.input.remove(self.cursor_pos);
        }
    }

    /// Move cursor left
    pub fn move_cursor_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    /// Move cursor right
    pub fn move_cursor_right(&mut self) {
        if self.cursor_pos < self.input.len() {
            self.cursor_pos += 1;
        }
    }

    /// Move cursor to start
    pub fn move_cursor_start(&mut self) {
        self.cursor_pos = 0;
    }

    /// Move cursor to end
    pub fn move_cursor_end(&mut self) {
        self.cursor_pos = self.input.len();
    }

    /// Clear all input
    pub fn clear(&mut self) {
        self.input.clear();
        self.cursor_pos = 0;
    }

    /// Draw the input dialog as a centered modal
    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        // Create centered modal (60% width, 30% height)
        let modal_area = Self::centered_rect(60, 30, area);

        // Clear background
        let block = Block::default()
            .title(" Input Required ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Theme::focus()))
            .style(Style::default().bg(Color::Black));

        frame.render_widget(block, modal_area);

        // Split into prompt, input, and help sections
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(2)
            .constraints([
                Constraint::Length(3),  // Prompt
                Constraint::Length(4),  // Input field (increased from 3 to 4)
                Constraint::Length(3),  // Help text (increased from 2 to 3)
            ])
            .split(modal_area);

        // Draw prompt
        self.draw_prompt(frame, chunks[0]);

        // Draw input field
        self.draw_input_field(frame, chunks[1]);

        // Draw help text
        self.draw_help(frame, chunks[2]);
    }

    /// Draw the prompt text
    fn draw_prompt(&self, frame: &mut Frame, area: Rect) {
        let lines = vec![
            Line::from(vec![
                Span::styled(&self.prompt, Style::default().fg(Color::White)),
            ]),
        ];

        let paragraph = Paragraph::new(lines)
            .alignment(Alignment::Left)
            .style(Style::default());

        frame.render_widget(paragraph, area);
    }

    /// Draw the input field with cursor
    fn draw_input_field(&self, frame: &mut Frame, area: Rect) {
        // Build the input text with cursor
        let before_cursor = &self.input[..self.cursor_pos];
        let cursor_char = if self.cursor_pos < self.input.len() {
            self.input.chars().nth(self.cursor_pos).unwrap()
        } else {
            ' '
        };
        let after_cursor = if self.cursor_pos < self.input.len() {
            &self.input[self.cursor_pos + 1..]
        } else {
            ""
        };

        let input_line = Line::from(vec![
            Span::styled(before_cursor, Style::default().fg(Color::Cyan)),
            Span::styled(
                cursor_char.to_string(),
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(after_cursor, Style::default().fg(Color::Cyan)),
        ]);

        let paragraph = Paragraph::new(vec![input_line])
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(Color::Cyan))
                    .title(" Enter Value ")
                    .padding(ratatui::widgets::Padding::horizontal(1)),
            )
            .alignment(Alignment::Left);

        frame.render_widget(paragraph, area);
    }

    /// Draw help text
    fn draw_help(&self, frame: &mut Frame, area: Rect) {
        let help_line = Line::from(vec![
            Span::styled(
                "[Enter]",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" Submit  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                "[Esc]",
                Style::default()
                    .fg(Color::Red)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" Cancel  ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                "[Ctrl+U]",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" Clear", Style::default().fg(Color::DarkGray)),
        ]);

        let paragraph = Paragraph::new(vec![help_line])
            .alignment(Alignment::Center)
            .block(Block::default().padding(ratatui::widgets::Padding::top(1)));

        frame.render_widget(paragraph, area);
    }

    /// Helper function to create a centered rectangle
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_dialog() {
        let dialog = InputDialog::new("Enter field name:".to_string());
        assert_eq!(dialog.input(), "");
        assert_eq!(dialog.cursor_pos, 0);
    }

    #[test]
    fn test_add_char() {
        let mut dialog = InputDialog::new("Test".to_string());
        dialog.add_char('h');
        dialog.add_char('i');
        assert_eq!(dialog.input(), "hi");
        assert_eq!(dialog.cursor_pos, 2);
    }

    #[test]
    fn test_backspace() {
        let mut dialog = InputDialog::new("Test".to_string());
        dialog.add_char('a');
        dialog.add_char('b');
        dialog.add_char('c');
        dialog.backspace();
        assert_eq!(dialog.input(), "ab");
        assert_eq!(dialog.cursor_pos, 2);
    }

    #[test]
    fn test_cursor_movement() {
        let mut dialog = InputDialog::new("Test".to_string());
        dialog.add_char('a');
        dialog.add_char('b');
        dialog.add_char('c');

        dialog.move_cursor_left();
        assert_eq!(dialog.cursor_pos, 2);

        dialog.move_cursor_right();
        assert_eq!(dialog.cursor_pos, 3);

        dialog.move_cursor_start();
        assert_eq!(dialog.cursor_pos, 0);

        dialog.move_cursor_end();
        assert_eq!(dialog.cursor_pos, 3);
    }

    #[test]
    fn test_insert_at_cursor() {
        let mut dialog = InputDialog::new("Test".to_string());
        dialog.add_char('a');
        dialog.add_char('c');
        dialog.move_cursor_left();
        dialog.add_char('b');
        assert_eq!(dialog.input(), "abc");
    }

    #[test]
    fn test_delete() {
        let mut dialog = InputDialog::new("Test".to_string());
        dialog.add_char('a');
        dialog.add_char('b');
        dialog.add_char('c');
        dialog.move_cursor_start();
        dialog.delete();
        assert_eq!(dialog.input(), "bc");
    }

    #[test]
    fn test_clear() {
        let mut dialog = InputDialog::new("Test".to_string());
        dialog.add_char('t');
        dialog.add_char('e');
        dialog.add_char('s');
        dialog.add_char('t');
        dialog.clear();
        assert_eq!(dialog.input(), "");
        assert_eq!(dialog.cursor_pos, 0);
    }
}
