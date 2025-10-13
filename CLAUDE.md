# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

**jqui** is an interactive TUI (Terminal User Interface) for building jq queries. It's written in Rust and provides real-time feedback as users construct complex JSON queries through an intuitive interface.

**Key dependency**: Requires `jq` to be installed and available in PATH.

## Common Development Commands

### Building and Running

```bash
# Build in debug mode
cargo build

# Run with example data
cargo run -- examples/sample.json
cargo run -- examples/orders.json

# Run with debug logging
RUST_LOG=debug cargo run -- examples/sample.json

# Build optimized release binary
cargo build --release

# Install locally
cargo install --path .

# Verify jq is installed
make check-jq
```

### Testing

```bash
# Run all tests
cargo test

# Run tests with output visible
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

### Code Quality

```bash
# Format code (always run before committing)
cargo fmt

# Check formatting without modifying
cargo fmt -- --check

# Run linter (must pass with -D warnings)
cargo clippy -- -D warnings

# Quick validation
cargo check

# Run all pre-commit checks
make pre-commit
```

### Development Workflow

```bash
# Auto-rebuild on file changes (requires cargo-watch)
cargo watch -x 'run -- examples/sample.json'

# Quick setup for new developers
make setup
```

## Architecture

### Module Structure

The codebase uses a modular architecture with clear separation of concerns:

- **`src/main.rs`** - Entry point: CLI parsing (clap), input reading (file/stdin), logging setup
- **`src/app.rs`** - Core application: event loop, state management, keyboard handling, panel focus coordination
- **`src/error.rs`** - Centralized error types using `thiserror`

### Component Modules

**`src/ui/`** - TUI rendering (ratatui + crossterm)
- `layout.rs` - 3-panel layout orchestration (input, query, output)
- `input_panel.rs` - JSON input display with syntax highlighting
- `query_panel.rs` - Interactive query builder interface
- `output_panel.rs` - Results display with error rendering
- `help.rs` - Modal help overlay
- `theme.rs` - Color schemes and styling

**`src/jq/`** - jq integration layer
- `executor.rs` - Shell execution of jq commands, handles stdin/stdout
- `validator.rs` - Pre-validates jq syntax before execution
- `syntax.rs` - Syntax highlighting for jq queries

**`src/json/`** - JSON processing
- `parser.rs` - Parsing and validation using serde_json
- `formatter.rs` - Pretty-printing with configurable options
- `highlight.rs` - JSON syntax highlighting for TUI

**`src/query/`** - Query construction system
- `builder.rs` - Constructs jq query strings from operations
- `operations.rs` - Enum of available jq operations (filter, map, select, etc.)
- `history.rs` - Undo/redo stack implementation
- `suggestions.rs` - Context-aware operation suggestions based on JSON structure

**`src/config/`** - Configuration management
- `settings.rs` - User preferences, saved queries, theme settings

### Data Flow

1. User input → `App::handle_key_event()` in app.rs:115
2. Update state → `QueryBuilder` constructs jq query string
3. Execute → `JqExecutor::execute()` runs jq subprocess
4. Result → UI panels update via `Layout::draw()` in ui/layout.rs

### Key Design Patterns

- **Event-driven architecture**: Main event loop at app.rs:92 polls for keyboard events
- **State machine**: App focus cycles through panels (input=0, query=1, output=2)
- **Command pattern**: Operations enum represents jq transformations
- **Observer pattern**: Query changes trigger immediate jq execution and UI updates

## Critical Implementation Details

### jq Integration

The app shells out to the `jq` binary rather than using a Rust jq implementation. This means:
- `JqExecutor::new()` validates jq is in PATH at startup (app.rs:52)
- All queries execute via `std::process::Command` (jq/executor.rs)
- Input/output handled via stdin/stdout pipes
- Errors parsed from jq stderr

### Terminal Handling

The app uses crossterm for terminal control:
- Raw mode enabled at app.rs:71 (disables line buffering)
- Alternate screen buffer for clean UI (app.rs:73)
- **CRITICAL**: Must cleanup terminal state on exit/panic (app.rs:84-86)
- Terminal must support UTF-8 for rendering

### Async Runtime

Uses tokio for async operations:
- Main function is `#[tokio::main]` (main.rs:41)
- File I/O is async (main.rs:72-97)
- Event loop is sync but could be extended for async jq execution

## Testing Strategy

Tests are co-located with implementation (using `#[cfg(test)] mod tests`):
- Unit tests in each module verify individual components
- Integration tests in `tests/integration_test.rs` verify end-to-end flows
- Example JSON files in `examples/` used for manual testing

When writing tests:
- Use `pretty_assertions` for readable JSON diffs
- Use `tempfile` for file I/O tests
- Mock jq executor for UI tests to avoid dependency

## Common Pitfalls

1. **Terminal state corruption**: If the app panics, terminal raw mode may not be restored. Always test error paths.
2. **jq not in PATH**: The app will fail at startup if jq is not installed. Check with `make check-jq`.
3. **Large JSON files**: No streaming implementation yet; large files (>100MB) may cause performance issues.
4. **Query validation**: Validator (jq/validator.rs) may not catch all jq syntax errors; executor is source of truth.

## Development Dependencies

Required:
- Rust 1.70+ (edition 2021)
- `jq` command-line tool

Recommended:
- `cargo-watch` for auto-rebuild
- `rust-analyzer` for IDE support

## Release Profile

The release build uses aggressive optimizations (Cargo.toml:53):
- LTO enabled for smaller binary
- Single codegen unit for maximum optimization
- Symbols stripped for distribution
- opt-level = 3 for maximum performance

## Key Files to Understand

When making changes, start by reading these files in order:
1. `src/main.rs` - Application entry and CLI
2. `src/app.rs` - Core state and event handling
3. `src/ui/layout.rs` - UI structure
4. `src/query/builder.rs` - Query construction logic
5. `src/jq/executor.rs` - jq integration
