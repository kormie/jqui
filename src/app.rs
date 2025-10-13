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
    query::{builder::QueryBuilder, history::QueryHistory},
    ui::layout::Layout,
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
    /// Whether the app should exit
    should_quit: bool,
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
            should_quit: false,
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
    async fn event_loop(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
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
            (KeyCode::Char('c'), KeyModifiers::CONTROL) | (KeyCode::Char('q'), KeyModifiers::NONE) => {
                self.should_quit = true;
                return Ok(());
            }
            (KeyCode::Char('?'), KeyModifiers::NONE) => {
                self.show_help = !self.show_help;
                return Ok(());
            }
            (KeyCode::Tab, _) => {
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
        // TODO: Show operation selector
        self.execute_query()
    }

    /// Edit the current query step
    fn edit_current_step(&mut self) -> Result<()> {
        // TODO: Open editor for current step
        Ok(())
    }

    /// Delete the current query step
    fn delete_current_step(&mut self) -> Result<()> {
        self.query_builder.remove_last_operation();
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
        // TODO: Implement panel-specific navigation
        Ok(())
    }

    /// Navigate down in current panel
    fn navigate_down(&mut self) -> Result<()> {
        // TODO: Implement panel-specific navigation
        Ok(())
    }

    /// Cancel current operation
    fn cancel(&mut self) -> Result<()> {
        // TODO: Implement cancellation logic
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
}
