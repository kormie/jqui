use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, Paragraph},
    Frame,
};

use crate::query::operations::{Operation, OperationCategory};

use super::theme::Theme;

/// State for the operation selector
#[derive(Debug, Clone)]
pub struct OperationSelector {
    /// Currently selected category index
    category_index: usize,
    /// Currently selected operation index within category
    operation_index: usize,
    /// All available operations grouped by category
    operations_by_category: Vec<(OperationCategory, Vec<OperationTemplate>)>,
}

/// Template for creating an operation (without parameters)
#[derive(Debug, Clone)]
pub struct OperationTemplate {
    /// The operation (may contain placeholder values)
    pub operation: Operation,
    /// Human-readable name
    pub name: &'static str,
    /// Detailed description
    pub description: &'static str,
    /// Whether this operation requires user input
    pub requires_input: bool,
}

impl OperationSelector {
    /// Create a new operation selector
    pub fn new() -> Self {
        let operations_by_category = Self::build_operation_templates();

        Self {
            category_index: 0,
            operation_index: 0,
            operations_by_category,
        }
    }

    /// Build all available operation templates grouped by category
    fn build_operation_templates() -> Vec<(OperationCategory, Vec<OperationTemplate>)> {
        vec![
            (
                OperationCategory::Access,
                vec![
                    OperationTemplate {
                        operation: Operation::Identity,
                        name: "Identity (.)",
                        description: "Return the entire input unchanged",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::Field(String::new()),
                        name: "Field Access",
                        description: "Access a field by name (e.g., .name)",
                        requires_input: true,
                    },
                ],
            ),
            (
                OperationCategory::Array,
                vec![
                    OperationTemplate {
                        operation: Operation::ArrayIterator,
                        name: "Array Iterator (.[])",
                        description: "Iterate over array elements",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::ArrayIndex(0),
                        name: "Array Index",
                        description: "Access element at index (e.g., .[0])",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::ArraySlice(None, None),
                        name: "Array Slice",
                        description: "Slice array (e.g., .[2:5])",
                        requires_input: true,
                    },
                ],
            ),
            (
                OperationCategory::Filter,
                vec![
                    OperationTemplate {
                        operation: Operation::Select(String::new()),
                        name: "Select",
                        description: "Filter elements by condition (e.g., select(.active))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::Has(String::new()),
                        name: "Has Key",
                        description: "Check if object has a key (e.g., has(\"name\"))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::Contains(String::new()),
                        name: "Contains",
                        description: "Check if contains value (e.g., contains(\"text\"))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::StartsWith(String::new()),
                        name: "Starts With",
                        description: "Check if string starts with prefix",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::EndsWith(String::new()),
                        name: "Ends With",
                        description: "Check if string ends with suffix",
                        requires_input: true,
                    },
                ],
            ),
            (
                OperationCategory::Transform,
                vec![
                    OperationTemplate {
                        operation: Operation::Map(String::new()),
                        name: "Map",
                        description: "Transform each element (e.g., map(.name))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::Sort,
                        name: "Sort",
                        description: "Sort array elements",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::SortBy(String::new()),
                        name: "Sort By",
                        description: "Sort array by field (e.g., sort_by(.age))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::GroupBy(String::new()),
                        name: "Group By",
                        description: "Group array by field (e.g., group_by(.type))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::Unique,
                        name: "Unique",
                        description: "Get unique values from array",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::UniqueBy(String::new()),
                        name: "Unique By",
                        description: "Get unique values by field (e.g., unique_by(.id))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::Reverse,
                        name: "Reverse",
                        description: "Reverse array order",
                        requires_input: false,
                    },
                ],
            ),
            (
                OperationCategory::Extract,
                vec![
                    OperationTemplate {
                        operation: Operation::Keys,
                        name: "Keys",
                        description: "Get object keys as array",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::Values,
                        name: "Values",
                        description: "Get object values as array",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::Length,
                        name: "Length",
                        description: "Get length of array or object",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::Type,
                        name: "Type",
                        description: "Get type of value (string, number, array, etc.)",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::First,
                        name: "First",
                        description: "Get first element of array",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::Last,
                        name: "Last",
                        description: "Get last element of array",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::ToEntries,
                        name: "To Entries",
                        description: "Convert object to key-value entries",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::FromEntries,
                        name: "From Entries",
                        description: "Convert key-value entries to object",
                        requires_input: false,
                    },
                ],
            ),
            (
                OperationCategory::Aggregate,
                vec![
                    OperationTemplate {
                        operation: Operation::Add,
                        name: "Add/Sum",
                        description: "Sum all array elements",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::Min,
                        name: "Min",
                        description: "Get minimum value from array",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::Max,
                        name: "Max",
                        description: "Get maximum value from array",
                        requires_input: false,
                    },
                ],
            ),
            (
                OperationCategory::String,
                vec![
                    OperationTemplate {
                        operation: Operation::Split(String::new()),
                        name: "Split",
                        description: "Split string by delimiter (e.g., split(\",\"))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::Join(String::new()),
                        name: "Join",
                        description: "Join array elements (e.g., join(\", \"))",
                        requires_input: true,
                    },
                    OperationTemplate {
                        operation: Operation::Flatten,
                        name: "Flatten",
                        description: "Flatten nested arrays",
                        requires_input: false,
                    },
                    OperationTemplate {
                        operation: Operation::FlattenDepth(1),
                        name: "Flatten Depth",
                        description: "Flatten arrays to specific depth (e.g., flatten(2))",
                        requires_input: true,
                    },
                ],
            ),
        ]
    }

    /// Get current category
    pub fn current_category(&self) -> OperationCategory {
        self.operations_by_category[self.category_index].0
    }

    /// Get operations in current category
    fn current_operations(&self) -> &[OperationTemplate] {
        &self.operations_by_category[self.category_index].1
    }

    /// Get currently selected operation
    pub fn selected_operation(&self) -> &OperationTemplate {
        &self.current_operations()[self.operation_index]
    }

    /// Move selection up
    pub fn move_up(&mut self) {
        if self.operation_index > 0 {
            self.operation_index -= 1;
        }
    }

    /// Move selection down
    pub fn move_down(&mut self) {
        let max_idx = self.current_operations().len().saturating_sub(1);
        if self.operation_index < max_idx {
            self.operation_index += 1;
        }
    }

    /// Move to previous category
    pub fn prev_category(&mut self) {
        if self.category_index > 0 {
            self.category_index -= 1;
            self.operation_index = 0;
        }
    }

    /// Move to next category
    pub fn next_category(&mut self) {
        let max_idx = self.operations_by_category.len().saturating_sub(1);
        if self.category_index < max_idx {
            self.category_index += 1;
            self.operation_index = 0;
        }
    }

    /// Draw the operation selector modal
    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        // Create centered modal (70% width, 80% height)
        let modal_area = Self::centered_rect(70, 80, area);

        // Clear background
        let block = Block::default()
            .title(" Select Operation ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Theme::focus()))
            .style(Style::default().bg(Color::Black));

        frame.render_widget(block, modal_area);

        // Split into three sections: categories, operations list, description
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(1)
            .constraints([
                Constraint::Length(3),      // Category tabs
                Constraint::Min(10),        // Operations list
                Constraint::Length(5),      // Description
            ])
            .split(modal_area);

        // Draw category tabs
        self.draw_categories(frame, chunks[0]);

        // Draw operations list
        self.draw_operations_list(frame, chunks[1]);

        // Draw description
        self.draw_description(frame, chunks[2]);
    }

    /// Draw category tabs
    fn draw_categories(&self, frame: &mut Frame, area: Rect) {
        let mut spans = Vec::new();

        for (idx, (category, _)) in self.operations_by_category.iter().enumerate() {
            let is_selected = idx == self.category_index;

            let style = if is_selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(Theme::focus())
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            spans.push(Span::styled(format!(" {} ", category), style));
            spans.push(Span::raw(" "));
        }

        let line = Line::from(spans);
        let paragraph = Paragraph::new(vec![Line::from(""), line])
            .alignment(Alignment::Center);

        frame.render_widget(paragraph, area);
    }

    /// Draw operations list
    fn draw_operations_list(&self, frame: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .current_operations()
            .iter()
            .enumerate()
            .map(|(idx, template)| {
                let is_selected = idx == self.operation_index;

                let style = if is_selected {
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                let indicator = if template.requires_input { " *" } else { "" };
                let content = format!("  {}{}", template.name, indicator);

                ListItem::new(content).style(style)
            })
            .collect();

        let list = List::new(items).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Operations "),
        );

        frame.render_widget(list, area);
    }

    /// Draw operation description
    fn draw_description(&self, frame: &mut Frame, area: Rect) {
        let template = self.selected_operation();

        let mut lines = vec![
            Line::from(vec![
                Span::styled("Description: ", Style::default().fg(Color::DarkGray)),
                Span::styled(template.description, Style::default().fg(Color::White)),
            ]),
        ];

        if template.requires_input {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![
                Span::styled(
                    "* Requires additional input",
                    Style::default()
                        .fg(Color::Yellow)
                        .add_modifier(Modifier::ITALIC),
                ),
            ]));
        }

        let paragraph = Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(" Help "),
        );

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

impl Default for OperationSelector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_selector() {
        let selector = OperationSelector::new();
        assert_eq!(selector.current_category(), OperationCategory::Access);
    }

    #[test]
    fn test_navigation() {
        let mut selector = OperationSelector::new();

        // Test moving down in operations
        let first_op = selector.selected_operation().name;
        selector.move_down();
        let second_op = selector.selected_operation().name;
        assert_ne!(first_op, second_op);

        // Test moving up
        selector.move_up();
        assert_eq!(selector.selected_operation().name, first_op);
    }

    #[test]
    fn test_category_navigation() {
        let mut selector = OperationSelector::new();

        let first_category = selector.current_category();
        selector.next_category();
        let second_category = selector.current_category();
        assert_ne!(first_category, second_category);

        selector.prev_category();
        assert_eq!(selector.current_category(), first_category);
    }

    #[test]
    fn test_selected_operation() {
        let selector = OperationSelector::new();
        let template = selector.selected_operation();

        // Should have a valid name and description
        assert!(!template.name.is_empty());
        assert!(!template.description.is_empty());
    }

    #[test]
    fn test_boundary_conditions() {
        let mut selector = OperationSelector::new();

        // Try moving up when at first position - should stay at first
        let first_op = selector.selected_operation().name;
        selector.move_up();
        assert_eq!(selector.selected_operation().name, first_op);

        // Move to last operation and try moving down - should stay at last
        for _ in 0..20 {
            selector.move_down();
        }
        let last_op = selector.selected_operation().name;
        selector.move_down();
        assert_eq!(selector.selected_operation().name, last_op);

        // Try moving to previous category when at first - should stay
        let mut selector = OperationSelector::new();
        let first_cat = selector.current_category();
        selector.prev_category();
        assert_eq!(selector.current_category(), first_cat);
    }
}
