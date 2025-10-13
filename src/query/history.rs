/// Query history for undo/redo functionality
#[derive(Debug, Clone)]
pub struct QueryHistory {
    /// Stack of previous queries
    undo_stack: Vec<String>,
    /// Stack of undone queries (for redo)
    redo_stack: Vec<String>,
    /// Maximum history size
    max_size: usize,
}

impl QueryHistory {
    /// Create a new QueryHistory with default max size
    pub fn new() -> Self {
        Self::with_capacity(100)
    }

    /// Create a new QueryHistory with custom max size
    pub fn with_capacity(max_size: usize) -> Self {
        Self {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_size,
        }
    }

    /// Push a new query to the history
    pub fn push(&mut self, query: String) {
        // Don't add duplicates
        if let Some(last) = self.undo_stack.last() {
            if last == &query {
                return;
            }
        }

        self.undo_stack.push(query);
        
        // Clear redo stack when new action is performed
        self.redo_stack.clear();

        // Maintain max size
        if self.undo_stack.len() > self.max_size {
            self.undo_stack.remove(0);
        }
    }

    /// Undo the last change
    pub fn undo(&mut self) -> Option<String> {
        if self.undo_stack.len() > 1 {
            let current = self.undo_stack.pop()?;
            self.redo_stack.push(current);
            self.undo_stack.last().cloned()
        } else {
            None
        }
    }

    /// Redo the last undone change
    pub fn redo(&mut self) -> Option<String> {
        if let Some(query) = self.redo_stack.pop() {
            self.undo_stack.push(query.clone());
            Some(query)
        } else {
            None
        }
    }

    /// Get the current query (last in undo stack)
    pub fn current(&self) -> Option<&String> {
        self.undo_stack.last()
    }

    /// Check if undo is available
    pub fn can_undo(&self) -> bool {
        self.undo_stack.len() > 1
    }

    /// Check if redo is available
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Clear all history
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    /// Get the size of undo stack
    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    /// Get the size of redo stack
    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    /// Get all queries in history (for display)
    pub fn all_queries(&self) -> &[String] {
        &self.undo_stack
    }
}

impl Default for QueryHistory {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_push_and_current() {
        let mut history = QueryHistory::new();
        history.push(".".to_string());
        assert_eq!(history.current(), Some(&".".to_string()));
        
        history.push(".name".to_string());
        assert_eq!(history.current(), Some(&".name".to_string()));
    }

    #[test]
    fn test_undo() {
        let mut history = QueryHistory::new();
        history.push(".".to_string());
        history.push(".name".to_string());
        history.push(".age".to_string());
        
        assert_eq!(history.undo(), Some(".name".to_string()));
        assert_eq!(history.undo(), Some(".".to_string()));
        assert_eq!(history.undo(), None); // Can't undo beyond first
    }

    #[test]
    fn test_redo() {
        let mut history = QueryHistory::new();
        history.push(".".to_string());
        history.push(".name".to_string());
        
        history.undo();
        assert_eq!(history.redo(), Some(".name".to_string()));
        assert_eq!(history.redo(), None); // Nothing to redo
    }

    #[test]
    fn test_redo_cleared_after_push() {
        let mut history = QueryHistory::new();
        history.push(".".to_string());
        history.push(".name".to_string());
        
        history.undo();
        assert!(history.can_redo());
        
        history.push(".age".to_string());
        assert!(!history.can_redo());
    }

    #[test]
    fn test_max_size() {
        let mut history = QueryHistory::with_capacity(3);
        history.push("1".to_string());
        history.push("2".to_string());
        history.push("3".to_string());
        history.push("4".to_string());
        
        assert_eq!(history.undo_len(), 3);
        assert_eq!(history.current(), Some(&"4".to_string()));
    }
}
