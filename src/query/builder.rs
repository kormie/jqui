use super::operations::Operation;

/// Query builder that manages the construction of jq queries
#[derive(Debug, Clone)]
pub struct QueryBuilder {
    /// Stack of operations that make up the query
    operations: Vec<Operation>,
    /// Raw query string (if set directly)
    raw_query: Option<String>,
}

impl QueryBuilder {
    /// Create a new empty QueryBuilder
    pub fn new() -> Self {
        Self {
            operations: vec![Operation::Identity],
            raw_query: None,
        }
    }

    /// Add an operation to the query
    pub fn add_operation(&mut self, operation: Operation) {
        self.raw_query = None; // Clear raw query when modifying
        self.operations.push(operation);
    }

    /// Remove the last operation
    pub fn remove_last_operation(&mut self) {
        if self.operations.len() > 1 {
            self.raw_query = None;
            self.operations.pop();
        }
    }

    /// Remove operation at index
    pub fn remove_operation(&mut self, index: usize) {
        if index < self.operations.len() && self.operations.len() > 1 {
            self.raw_query = None;
            self.operations.remove(index);
        }
    }

    /// Clear all operations except identity
    pub fn clear(&mut self) {
        self.operations = vec![Operation::Identity];
        self.raw_query = None;
    }

    /// Set the query directly from a string
    pub fn set_raw_query(&mut self, query: String) {
        self.raw_query = Some(query);
    }

    /// Build the complete jq query string
    pub fn build_query(&self) -> String {
        // If raw query is set, use that
        if let Some(ref raw) = self.raw_query {
            return raw.clone();
        }

        // Otherwise, build from operations
        if self.operations.is_empty() {
            return ".".to_string();
        }

        self.operations
            .iter()
            .map(|op| op.to_string())
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// Get all operations
    pub fn operations(&self) -> &[Operation] {
        &self.operations
    }

    /// Get operation at index
    pub fn operation(&self, index: usize) -> Option<&Operation> {
        self.operations.get(index)
    }

    /// Replace operation at index
    pub fn replace_operation(&mut self, index: usize, operation: Operation) {
        if index < self.operations.len() {
            self.raw_query = None;
            self.operations[index] = operation;
        }
    }

    /// Get the number of operations
    pub fn len(&self) -> usize {
        self.operations.len()
    }

    /// Check if empty (only has identity)
    pub fn is_empty(&self) -> bool {
        self.operations.len() == 1 && matches!(self.operations[0], Operation::Identity)
    }

    /// Build query up to a specific index (for previewing intermediate results)
    pub fn build_partial_query(&self, up_to_index: usize) -> String {
        if up_to_index == 0 {
            return self.operations[0].to_string();
        }

        self.operations
            .iter()
            .take(up_to_index + 1)
            .map(|op| op.to_string())
            .collect::<Vec<_>>()
            .join(" | ")
    }
}

impl Default for QueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_builder() {
        let builder = QueryBuilder::new();
        assert_eq!(builder.build_query(), ".");
    }

    #[test]
    fn test_add_operation() {
        let mut builder = QueryBuilder::new();
        builder.add_operation(Operation::Field("name".to_string()));
        assert_eq!(builder.build_query(), ". | .name");
    }

    #[test]
    fn test_remove_operation() {
        let mut builder = QueryBuilder::new();
        builder.add_operation(Operation::Field("name".to_string()));
        builder.add_operation(Operation::Field("age".to_string()));
        builder.remove_last_operation();
        assert_eq!(builder.build_query(), ". | .name");
    }

    #[test]
    fn test_build_partial_query() {
        let mut builder = QueryBuilder::new();
        builder.add_operation(Operation::Field("items".to_string()));
        builder.add_operation(Operation::ArrayIterator);
        builder.add_operation(Operation::Field("name".to_string()));
        
        assert_eq!(builder.build_partial_query(0), ".");
        assert_eq!(builder.build_partial_query(1), ". | .items");
        assert_eq!(builder.build_partial_query(2), ". | .items | .[]");
    }
}
