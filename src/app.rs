use anyhow::Result;
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;

use crate::{
    jq::executor::JqExecutor,
    json::parser::JsonParser,
    query::{builder::QueryBuilder, history::QueryHistory, operations::Operation},
    ui::{input_dialog::InputDialog, layout::Layout, operation_selector::OperationSelector},
};

/// Main application state
pub struct App {
    /// Original input JSON
    input_json: String,
    /// Parsed JSON value
    json_value: serde_json::Value,
    /// Query builder
    query_builder: QueryBuilder,
    /// Query history for undo/redo
    history: QueryHistory,
    /// jq executor
    jq_executor: JqExecutor,
    /// Current output from jq
    output: Option<String>,
    /// Error message if any
    error: Option<String>,
    /// Current focus (0=input, 1=query, 2=output)
    focus: usize,
    /// Whether to show help overlay
    show_help: bool,
    /// Operation selector (when adding operations)
    operation_selector: Option<OperationSelector>,
    /// Input dialog (when operation needs parameters)
    input_dialog: Option<InputDialog>,
    /// Pending operation waiting for input
    pending_operation: Option<Operation>,
    /// Whether the app should exit
    should_quit: bool,
    /// Scroll offset for input panel
    input_scroll: u16,
    /// Scroll offset for output panel
    output_scroll: u16,
    /// Selected operation index in query panel
    selected_operation: usize,
}

impl App {
    /// Create a new App instance
    pub fn new(input_json: String, initial_query: Option<String>) -> Result<Self> {
        let json_value = JsonParser::parse(&input_json)?;
        let mut query_builder = QueryBuilder::new();

        // Apply initial query if provided
        if let Some(query) = initial_query {
            query_builder.set_raw_query(query);
        }

        let jq_executor = JqExecutor::new()?;

        Ok(Self {
            input_json,
            json_value,
            query_builder,
            history: QueryHistory::new(),
            jq_executor,
            output: None,
            error: None,
            focus: 1, // Start with focus on query builder
            show_help: false,
            operation_selector: None,
            input_dialog: None,
            pending_operation: None,
            should_quit: false,
            input_scroll: 0,
            output_scroll: 0,
            selected_operation: 0,
        })
    }

    /// Run the application
    pub async fn run(&mut self) -> Result<()> {
        // Setup terminal
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen)?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;

        // Run initial query
        self.execute_query()?;

        // Main event loop
        let result = self.event_loop(&mut terminal).await;

        // Cleanup
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;

        result
    }

    /// Main event loop
    async fn event_loop(
        &mut self,
        terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    ) -> Result<()> {
        loop {
            // Draw UI
            terminal.draw(|f| {
                Layout::draw(f, self);
            })?;

            // Handle events
            if event::poll(std::time::Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    self.handle_key_event(key)?;
                }
            }

            if self.should_quit {
                break;
            }
        }

        Ok(())
    }

    /// Handle keyboard events
    fn handle_key_event(&mut self, key: event::KeyEvent) -> Result<()> {
        // Global shortcuts
        match (key.code, key.modifiers) {
            (KeyCode::Char('c'), KeyModifiers::CONTROL)
            | (KeyCode::Char('q'), KeyModifiers::NONE) => {
                self.should_quit = true;
                return Ok(());
            }
            (KeyCode::Char('?'), KeyModifiers::NONE) => {
                self.show_help = !self.show_help;
                return Ok(());
            }
            (KeyCode::Tab, _) if self.operation_selector.is_none() => {
                self.cycle_focus();
                return Ok(());
            }
            _ => {}
        }

        // If help is showing, any key closes it
        if self.show_help {
            self.show_help = false;
            return Ok(());
        }

        // If input dialog is active, handle its events
        if self.input_dialog.is_some() {
            return self.handle_input_dialog_event(key);
        }

        // If operation selector is active, handle its events
        if self.operation_selector.is_some() {
            return self.handle_operation_selector_event(key);
        }

        // Focus-specific shortcuts
        match key.code {
            KeyCode::Char('a') => self.add_operation()?,
            KeyCode::Char('e') => self.edit_current_step()?,
            KeyCode::Char('d') => self.delete_current_step()?,
            KeyCode::Char('u') => self.undo()?,
            KeyCode::Char('r') => self.redo()?,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::ALT) => self.copy_query()?,
            KeyCode::Char('s') => self.save_query()?,
            KeyCode::Up => self.navigate_up()?,
            KeyCode::Down => self.navigate_down()?,
            KeyCode::Enter => self.execute_query()?,
            KeyCode::Esc => self.cancel()?,
            _ => {}
        }

        Ok(())
    }

    /// Execute the current jq query
    fn execute_query(&mut self) -> Result<()> {
        let query = self.query_builder.build_query();

        match self.jq_executor.execute(&self.input_json, &query) {
            Ok(result) => {
                self.output = Some(result);
                self.error = None;
            }
            Err(e) => {
                self.error = Some(format!("Error: {}", e));
                self.output = None;
            }
        }

        Ok(())
    }

    /// Add a new operation to the query
    fn add_operation(&mut self) -> Result<()> {
        // Show the operation selector modal
        self.operation_selector = Some(OperationSelector::new());
        Ok(())
    }

    /// Handle keyboard events when operation selector is active
    fn handle_operation_selector_event(&mut self, key: event::KeyEvent) -> Result<()> {
        match key.code {
            KeyCode::Esc => {
                // Cancel and close selector
                self.operation_selector = None;
            }
            KeyCode::Up => {
                // Navigate up in operation list
                if let Some(selector) = &mut self.operation_selector {
                    selector.move_up();
                }
            }
            KeyCode::Down => {
                // Navigate down in operation list
                if let Some(selector) = &mut self.operation_selector {
                    selector.move_down();
                }
            }
            KeyCode::Left => {
                // Move to previous category
                if let Some(selector) = &mut self.operation_selector {
                    selector.prev_category();
                }
            }
            KeyCode::Right => {
                // Move to next category
                if let Some(selector) = &mut self.operation_selector {
                    selector.next_category();
                }
            }
            KeyCode::Enter => {
                // Select current operation and add to query
                if let Some(selector) = &self.operation_selector {
                    let template = selector.selected_operation();

                    if template.requires_input {
                        // Store the operation and show input dialog
                        self.pending_operation = Some(template.operation.clone());

                        // Create appropriate prompt based on operation type
                        let prompt = self.get_input_prompt(&template.operation);
                        self.input_dialog = Some(InputDialog::new(prompt));
                        self.operation_selector = None;
                    } else {
                        // Add operation directly
                        self.query_builder.add_operation(template.operation.clone());
                        self.operation_selector = None;
                        self.execute_query()?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Handle keyboard events when input dialog is active
    fn handle_input_dialog_event(&mut self, key: event::KeyEvent) -> Result<()> {
        use crossterm::event::KeyModifiers;

        match key.code {
            KeyCode::Esc => {
                // Cancel input
                self.input_dialog = None;
                self.pending_operation = None;
            }
            KeyCode::Enter => {
                // Submit input and create operation
                if let (Some(dialog), Some(operation)) =
                    (&self.input_dialog, &self.pending_operation)
                {
                    let input_value = dialog.input().to_string();

                    if !input_value.is_empty() {
                        // Create the operation with the user's input
                        let final_operation =
                            self.create_operation_with_input(operation, &input_value);
                        self.query_builder.add_operation(final_operation);
                        self.execute_query()?;
                    }

                    self.input_dialog = None;
                    self.pending_operation = None;
                }
            }
            KeyCode::Char(c) => {
                // Add character to input
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.add_char(c);
                }
            }
            KeyCode::Backspace => {
                // Remove character
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.backspace();
                }
            }
            KeyCode::Delete => {
                // Delete character at cursor
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.delete();
                }
            }
            KeyCode::Left => {
                // Move cursor left
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.move_cursor_left();
                }
            }
            KeyCode::Right => {
                // Move cursor right
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.move_cursor_right();
                }
            }
            KeyCode::Home => {
                // Move to start
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.move_cursor_start();
                }
            }
            KeyCode::End => {
                // Move to end
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.move_cursor_end();
                }
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                // Clear input (Ctrl+U)
                if let Some(dialog) = &mut self.input_dialog {
                    dialog.clear();
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Get appropriate prompt for an operation
    fn get_input_prompt(&self, operation: &Operation) -> String {
        match operation {
            Operation::Field(_) => "Enter field name (e.g., name, user.email):".to_string(),
            Operation::ArrayIndex(_) => "Enter array index (e.g., 0, 5):".to_string(),
            Operation::ArraySlice(_, _) => "Enter slice range (e.g., 2:5, :10, 5:):".to_string(),
            Operation::Select(_) => {
                "Enter select condition (e.g., .active, .age > 18):".to_string()
            }
            Operation::Map(_) => "Enter map expression (e.g., .name, .price * 1.1):".to_string(),
            Operation::SortBy(_) => "Enter sort field (e.g., .name, .created_at):".to_string(),
            Operation::GroupBy(_) => "Enter group field (e.g., .category, .status):".to_string(),
            Operation::UniqueBy(_) => "Enter unique field (e.g., .id, .email):".to_string(),
            Operation::Has(_) => "Enter key name to check:".to_string(),
            Operation::Contains(_) => "Enter value to search for:".to_string(),
            Operation::StartsWith(_) => "Enter prefix to match:".to_string(),
            Operation::EndsWith(_) => "Enter suffix to match:".to_string(),
            Operation::Split(_) => "Enter delimiter (e.g., ,  or |):".to_string(),
            Operation::Join(_) => "Enter separator (e.g., ,  or  | ):".to_string(),
            Operation::FlattenDepth(_) => "Enter flatten depth (e.g., 1, 2):".to_string(),
            _ => "Enter value:".to_string(),
        }
    }

    /// Create an operation with user-provided input
    fn create_operation_with_input(&self, operation: &Operation, input: &str) -> Operation {
        match operation {
            Operation::Field(_) => Operation::Field(input.to_string()),
            Operation::ArrayIndex(_) => {
                let index = input.parse::<usize>().unwrap_or(0);
                Operation::ArrayIndex(index)
            }
            Operation::ArraySlice(_, _) => {
                // Parse slice notation (e.g., "2:5", ":10", "5:")
                let parts: Vec<&str> = input.split(':').collect();
                let start = if parts.len() > 0 && !parts[0].is_empty() {
                    parts[0].parse::<usize>().ok()
                } else {
                    None
                };
                let end = if parts.len() > 1 && !parts[1].is_empty() {
                    parts[1].parse::<usize>().ok()
                } else {
                    None
                };
                Operation::ArraySlice(start, end)
            }
            Operation::Select(_) => Operation::Select(input.to_string()),
            Operation::Map(_) => Operation::Map(input.to_string()),
            Operation::SortBy(_) => Operation::SortBy(input.to_string()),
            Operation::GroupBy(_) => Operation::GroupBy(input.to_string()),
            Operation::UniqueBy(_) => Operation::UniqueBy(input.to_string()),
            Operation::Has(_) => Operation::Has(input.to_string()),
            Operation::Contains(_) => Operation::Contains(input.to_string()),
            Operation::StartsWith(_) => Operation::StartsWith(input.to_string()),
            Operation::EndsWith(_) => Operation::EndsWith(input.to_string()),
            Operation::Split(_) => Operation::Split(input.to_string()),
            Operation::Join(_) => Operation::Join(input.to_string()),
            Operation::FlattenDepth(_) => {
                let depth = input.parse::<usize>().unwrap_or(1);
                Operation::FlattenDepth(depth)
            }
            _ => operation.clone(),
        }
    }

    /// Edit the current query step
    fn edit_current_step(&mut self) -> Result<()> {
        // TODO: Open editor for current step
        Ok(())
    }

    /// Delete the current query step
    fn delete_current_step(&mut self) -> Result<()> {
        // Delete the selected operation if in query panel
        if self.focus == 1 {
            self.query_builder.remove_operation(self.selected_operation);
            // Adjust selection if needed
            let max_index = self.query_builder.len().saturating_sub(1);
            if self.selected_operation > max_index {
                self.selected_operation = max_index;
            }
        } else {
            // Otherwise delete last operation
            self.query_builder.remove_last_operation();
        }
        self.execute_query()
    }

    /// Undo last change
    fn undo(&mut self) -> Result<()> {
        if let Some(query) = self.history.undo() {
            self.query_builder.set_raw_query(query);
            self.execute_query()?;
        }
        Ok(())
    }

    /// Redo last undone change
    fn redo(&mut self) -> Result<()> {
        if let Some(query) = self.history.redo() {
            self.query_builder.set_raw_query(query);
            self.execute_query()?;
        }
        Ok(())
    }

    /// Copy query to clipboard
    fn copy_query(&mut self) -> Result<()> {
        use arboard::Clipboard;
        let mut clipboard = Clipboard::new()?;
        clipboard.set_text(self.query_builder.build_query())?;
        Ok(())
    }

    /// Save query to file
    fn save_query(&mut self) -> Result<()> {
        // TODO: Implement query saving
        Ok(())
    }

    /// Navigate up in current panel
    fn navigate_up(&mut self) -> Result<()> {
        match self.focus {
            0 => {
                // Input panel - scroll up
                self.input_scroll = self.input_scroll.saturating_sub(1);
            }
            1 => {
                // Query panel - select previous operation
                if self.selected_operation > 0 {
                    self.selected_operation -= 1;
                }
            }
            2 => {
                // Output panel - scroll up
                self.output_scroll = self.output_scroll.saturating_sub(1);
            }
            _ => {}
        }
        Ok(())
    }

    /// Navigate down in current panel
    fn navigate_down(&mut self) -> Result<()> {
        match self.focus {
            0 => {
                // Input panel - scroll down
                let max_scroll = self.input_json.lines().count().saturating_sub(1) as u16;
                self.input_scroll = self.input_scroll.saturating_add(1).min(max_scroll);
            }
            1 => {
                // Query panel - select next operation
                let max_index = self.query_builder.len().saturating_sub(1);
                if self.selected_operation < max_index {
                    self.selected_operation += 1;
                }
            }
            2 => {
                // Output panel - scroll down
                if let Some(output) = &self.output {
                    let max_scroll = output.lines().count().saturating_sub(1) as u16;
                    self.output_scroll = self.output_scroll.saturating_add(1).min(max_scroll);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Cancel current operation
    fn cancel(&mut self) -> Result<()> {
        // Close any open dialogs/selectors
        if self.operation_selector.is_some() {
            self.operation_selector = None;
            self.pending_operation = None;
        } else if self.input_dialog.is_some() {
            self.input_dialog = None;
            self.pending_operation = None;
        }
        Ok(())
    }

    /// Cycle focus between panels
    fn cycle_focus(&mut self) {
        self.focus = (self.focus + 1) % 3;
    }

    // Getters for UI
    pub fn input_json(&self) -> &str {
        &self.input_json
    }

    pub fn query(&self) -> String {
        self.query_builder.build_query()
    }

    pub fn output(&self) -> Option<&str> {
        self.output.as_deref()
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn focus(&self) -> usize {
        self.focus
    }

    pub fn show_help(&self) -> bool {
        self.show_help
    }

    pub fn operation_selector(&self) -> Option<&OperationSelector> {
        self.operation_selector.as_ref()
    }

    pub fn input_dialog(&self) -> Option<&InputDialog> {
        self.input_dialog.as_ref()
    }

    pub fn input_scroll(&self) -> u16 {
        self.input_scroll
    }

    pub fn output_scroll(&self) -> u16 {
        self.output_scroll
    }

    pub fn selected_operation(&self) -> usize {
        self.selected_operation
    }

    pub fn query_builder(&self) -> &QueryBuilder {
        &self.query_builder
    }
}
