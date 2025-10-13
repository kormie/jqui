# Operation Selector Feature

## Overview

The operation selector is an interactive modal that allows users to browse and select jq operations to add to their query pipeline. It provides an intuitive, categorized interface for discovering and using jq's extensive functionality.

## Features

### 1. Categorized Operations

Operations are organized into 7 categories:
- **Access** - Basic field access and identity operations
- **Array** - Array manipulation (iterate, index, slice)
- **Filter** - Filtering operations (select, has, contains, etc.)
- **Transform** - Data transformation (map, sort, group, unique, etc.)
- **Extract** - Extracting information (keys, values, length, type, etc.)
- **Aggregate** - Aggregation functions (sum, min, max)
- **String** - String operations (split, join, flatten)

### 2. Interactive Navigation

**Keyboard Controls:**
- `a` - Open operation selector modal
- `↑/↓` - Navigate through operations in current category
- `←/→` - Switch between categories
- `Enter` - Select and add operation to query
- `Esc` - Cancel and close selector

### 3. Visual Feedback

- Selected category is highlighted with a colored background
- Current operation is highlighted in the list
- Operations requiring additional input are marked with `*`
- Detailed description shown for selected operation

### 4. Operation Templates

Each operation includes:
- **Name** - Human-readable operation name
- **Description** - Detailed explanation of what the operation does
- **Requires Input** - Whether the operation needs additional parameters

## Usage Example

1. Start jqui with sample data:
   ```bash
   cargo run -- examples/sample.json
   ```

2. Press `a` to open the operation selector

3. Use arrow keys to browse:
   - `←/→` to switch between categories (Access, Array, Filter, etc.)
   - `↑/↓` to select an operation within the category

4. Press `Enter` to add the selected operation to your query

5. The operation is immediately added to the query pipeline and executed

## Implementation Details

### Architecture

**Components:**
- `src/ui/operation_selector.rs` - UI component and state management
- `src/query/operations.rs` - Operation definitions and categories
- `src/app.rs` - Event handling and integration

**Key Structures:**
- `OperationSelector` - Manages selection state and UI rendering
- `OperationTemplate` - Template for operations with metadata
- `OperationCategory` - Categorization of operations

### Adding New Operations

To add a new operation:

1. Add the variant to `Operation` enum in `src/query/operations.rs`
2. Implement `Display` for the new operation
3. Add to appropriate category in `OperationSelector::build_operation_templates()`

Example:
```rust
OperationTemplate {
    operation: Operation::NewOperation(String::new()),
    name: "New Operation",
    description: "Description of what this does",
    requires_input: true,
}
```

## Testing

The operation selector includes comprehensive tests:

```bash
# Run all tests
cargo test

# Run only operation selector tests
cargo test operation_selector
```

**Test Coverage:**
- Basic initialization
- Navigation (up/down/left/right)
- Category switching
- Boundary conditions (first/last items)
- Operation selection

## Future Enhancements

Potential improvements for the operation selector:

1. **Input Dialog** - Prompt for parameters when selecting operations that require input
2. **Search/Filter** - Add ability to search operations by name or description
3. **Favorites** - Allow users to mark frequently used operations
4. **Context-Aware Suggestions** - Suggest operations based on current JSON structure
5. **Custom Operations** - Allow users to define and save custom operation templates
6. **Keyboard Shortcuts** - Add number keys for quick selection (1-9)
7. **Preview** - Show operation result preview before adding to query

## Code Statistics

**Files Modified/Created:**
- `src/ui/operation_selector.rs` (560 lines, new file)
- `src/app.rs` (modified: added selector state and event handling)
- `src/ui/layout.rs` (modified: render operation selector modal)
- `src/ui/mod.rs` (modified: register new module)

**Tests Added:** 5 unit tests covering navigation, selection, and boundary conditions

**All Tests Passing:** ✅ 39 unit tests + 3 integration tests
