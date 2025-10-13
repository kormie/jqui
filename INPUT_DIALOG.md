# Input Dialog Feature

## Overview

The input dialog is a modal that collects user input for jq operations that require parameters. It appears automatically when you select an operation that needs additional information (marked with `*` in the operation selector).

## How It Works

### Workflow

1. **Open Operation Selector** - Press `a` to open the operation selector
2. **Select Operation** - Navigate to an operation marked with `*` (requires input)
3. **Press Enter** - The operation selector closes and the input dialog opens
4. **Type Your Value** - Enter the required parameter (field name, index, condition, etc.)
5. **Submit** - Press `Enter` to add the operation with your input to the query

### Example Flow

```
1. Press 'a' → Operation Selector opens
2. Select "Field Access" → Marked with *
3. Press Enter → Input Dialog appears: "Enter field name (e.g., name, user.email):"
4. Type "name" → Input shows: name█
5. Press Enter → Operation ".name" added to query
```

## Keyboard Controls

### Text Input
- **Any character** - Add to input at cursor position
- **Backspace** - Delete character before cursor
- **Delete** - Delete character at cursor
- **Enter** - Submit input and create operation
- **Esc** - Cancel and return to main view

### Cursor Movement
- **←/→** - Move cursor left/right
- **Home** - Move to start of input
- **End** - Move to end of input

### Editing
- **Ctrl+U** - Clear entire input

## Supported Operations

The input dialog provides context-specific prompts for each operation type:

### Field Operations
- **Field Access** - `"Enter field name (e.g., name, user.email):"`
- **Sort By** - `"Enter sort field (e.g., .name, .created_at):"`
- **Group By** - `"Enter group field (e.g., .category, .status):"`
- **Unique By** - `"Enter unique field (e.g., .id, .email):"`

### Array Operations
- **Array Index** - `"Enter array index (e.g., 0, 5):"`
- **Array Slice** - `"Enter slice range (e.g., 2:5, :10, 5:):"`

### Filter Operations
- **Select** - `"Enter select condition (e.g., .active, .age > 18):"`
- **Has** - `"Enter key name to check:"`
- **Contains** - `"Enter value to search for:"`
- **Starts With** - `"Enter prefix to match:"`
- **Ends With** - `"Enter suffix to match:"`

### Transform Operations
- **Map** - `"Enter map expression (e.g., .name, .price * 1.1):"`

### String Operations
- **Split** - `"Enter delimiter (e.g., , or |):"`
- **Join** - `"Enter separator (e.g., , or | ):"`
- **Flatten Depth** - `"Enter flatten depth (e.g., 1, 2):"`

## Input Parsing

The dialog intelligently parses your input based on operation type:

### Numeric Input
```
Array Index: "5" → .[5]
Flatten Depth: "2" → flatten(2)
```

### String Input
```
Field: "name" → .name
Field: "user.email" → .user.email
Has: "active" → has("active")
```

### Range Input
```
Slice: "2:5" → .[2:5]
Slice: ":10" → .[:10]
Slice: "5:" → .[5:]
```

### Expression Input
```
Select: ".age > 18" → select(.age > 18)
Map: ".price * 1.1" → map(.price * 1.1)
```

## Visual Design

The input dialog features:
- **Centered modal** (60% width, 30% height)
- **Clear prompt** showing what to enter with examples
- **Input field** with visible cursor (█)
- **Color-coded borders** (cyan for active state)
- **Help text** at bottom with keyboard shortcuts

## Implementation Details

### Components
- **`src/ui/input_dialog.rs`** - Input dialog component (320 lines)
- **Cursor management** - Full text editing with cursor positioning
- **Input validation** - Automatic parsing based on operation type

### Integration Points
- **App state** - `input_dialog` and `pending_operation` fields
- **Event handling** - `handle_input_dialog_event()` in `src/app.rs`
- **Operation creation** - `create_operation_with_input()` method
- **Layout rendering** - Modal rendered on top of all other UI

### Testing
7 unit tests covering:
- ✅ Dialog initialization
- ✅ Character input
- ✅ Backspace/delete
- ✅ Cursor movement
- ✅ Insert at cursor position
- ✅ Clear functionality

## Error Handling

The dialog handles various edge cases:

1. **Empty Input** - Submit with empty input does nothing (operation not added)
2. **Invalid Numeric** - Falls back to `0` for array indices
3. **Invalid Range** - Parses what it can, uses `None` for missing parts
4. **Special Characters** - Properly handles quotes, dots, and jq syntax

## Future Enhancements

Potential improvements:

1. **Input Validation** - Real-time validation with error messages
2. **Autocomplete** - Suggest field names from JSON structure
3. **History** - Remember recent inputs per operation type
4. **Multi-line Input** - Support for complex expressions
5. **Syntax Highlighting** - Color jq syntax in input field
6. **Preview** - Show operation result before confirming

## Code Statistics

**New Files:**
- `src/ui/input_dialog.rs` (320 lines, 7 tests)

**Modified Files:**
- `src/app.rs` (added input dialog state and handling)
- `src/ui/layout.rs` (render input dialog modal)
- `src/ui/mod.rs` (register module)

**Tests:** ✅ 46 unit tests + 3 integration tests passing

---

**With this feature, you can now fully customize jq operations!** Simply select an operation and enter the required parameters through the intuitive input dialog.
