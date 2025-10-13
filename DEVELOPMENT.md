# Development Guide

This guide will help you get started with developing jqui.

## Prerequisites

### Required
- **Rust** 1.70 or higher
  - Install via [rustup](https://rustup.rs/)
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

- **jq** - The JSON processor
  - macOS: `brew install jq`
  - Ubuntu/Debian: `sudo apt-get install jq`
  - Windows: `choco install jq` or download from [jq releases](https://stedolan.github.io/jq/download/)

### Recommended
- **rust-analyzer** - LSP for Rust (IDE support)
- **cargo-watch** - Auto-rebuild on file changes
  ```bash
  cargo install cargo-watch
  ```

## Project Setup

```bash
# Clone the repository
git clone https://github.com/kormie/jqui.git
cd jqui

# Build the project
cargo build

# Run tests
cargo test

# Run with example data
cargo run -- examples/sample.json
```

## CI/CD Status

### Expected Lint Failures During Development

The lint job in our CI pipeline is currently **expected to fail** and is configured as **non-blocking** (`continue-on-error: true`). This is intentional during active development.

#### Why Lint Failures Are Expected

The project contains several features and modules that are not yet fully integrated:

- **Dead Code**: Many structs, functions, and modules are defined but not yet used in the main application flow (e.g., `Settings`, `JsonFormatter`, `JqValidator`, theme system)
- **Unreachable Patterns**: Some match patterns are unreachable due to early matching in the codebase
- **Unused Imports**: Some imports are not yet utilized

These are **planned features** that will be integrated as development progresses. The code is intentionally kept in place to:
1. Define the intended architecture
2. Provide a roadmap for future implementation
3. Allow incremental development without removing/re-adding code

#### Common Clippy Warnings

```bash
# Dead code warnings (expected)
- Settings::load, Settings::save - Configuration system not yet integrated
- JsonFormatter methods - Will be used for JSON display options
- JqValidator - Will be used for query validation UI
- Theme system (DarkTheme, LightTheme) - Not yet hooked up to UI

# Pattern warnings
- Unreachable KeyCode::Char patterns - Needs refactoring of input handling
- Single match suggestions - Can be refactored later for clarity

# Style warnings
- Redundant closures - Minor style improvements
- Length comparisons - Can use !is_empty() instead
```

#### When to Remove `continue-on-error`

Remove the `continue-on-error: true` flag from `.github/workflows/ci.yml` when:
1. All planned features are integrated, or
2. Unused code is removed or marked with `#[allow(dead_code)]` appropriately, or
3. The project is ready for production release

## Development Workflow

### Running in Development Mode

```bash
# Basic run
cargo run

# With logging
RUST_LOG=debug cargo run -- examples/sample.json

# With auto-reload on changes
cargo watch -x 'run -- examples/sample.json'

# Run specific example
cargo run -- examples/orders.json
```

### Testing

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run tests with coverage (requires tarpaulin)
cargo install cargo-tarpaulin
cargo tarpaulin --out Html
```

### Code Quality

```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run linter
cargo clippy

# Fix clippy warnings automatically
cargo clippy --fix

# Check for common issues
cargo check
```

### Performance

```bash
# Build with optimizations
cargo build --release

# Run benchmarks (if added)
cargo bench

# Profile with perf (Linux)
cargo build --release
perf record ./target/release/jqui examples/sample.json
perf report
```

## Architecture Overview

### Core Components

#### 1. **App (`src/app.rs`)**
- Main application state
- Event loop
- Coordinates between components

#### 2. **UI (`src/ui/`)**
- `layout.rs` - Overall layout management
- `input_panel.rs` - JSON input display
- `query_panel.rs` - Query builder interface
- `output_panel.rs` - Result display
- `help.rs` - Help overlay
- `theme.rs` - Color schemes

#### 3. **jq Integration (`src/jq/`)**
- `executor.rs` - Executes jq commands
- `validator.rs` - Validates query syntax
- `syntax.rs` - Syntax highlighting for jq

#### 4. **JSON Handling (`src/json/`)**
- `parser.rs` - Parse and validate JSON
- `formatter.rs` - Pretty-print JSON
- `highlight.rs` - Syntax highlighting for JSON

#### 5. **Query Builder (`src/query/`)**
- `builder.rs` - Constructs jq queries
- `operations.rs` - Available operations
- `history.rs` - Undo/redo functionality
- `suggestions.rs` - Context-aware suggestions

#### 6. **Configuration (`src/config/`)**
- `settings.rs` - User preferences

### Data Flow

```
User Input → App Event Handler
     ↓
Query Builder (builds jq query)
     ↓
jq Executor (runs query)
     ↓
UI Update (displays results)
```

## Adding New Features

### Adding a New jq Operation

1. Add the operation to `src/query/operations.rs`:
```rust
pub enum Operation {
    // ... existing operations
    NewOperation(String),
}
```

2. Implement `Display` for the operation:
```rust
impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // ... existing matches
            Operation::NewOperation(expr) => write!(f, "new_op({})", expr),
        }
    }
}
```

3. Add it to suggestions in `src/query/suggestions.rs`

4. Add tests

### Adding a New UI Panel

1. Create `src/ui/new_panel.rs`
2. Implement the `draw` function
3. Add to `src/ui/mod.rs`
4. Update `src/ui/layout.rs` to include the panel

### Adding a New Theme

1. Create a new struct in `src/ui/theme.rs`
2. Implement color methods
3. Add theme selection logic
4. Update settings to support the new theme

## Debugging

### Common Issues

**TUI not displaying correctly:**
- Check terminal size: `echo $COLUMNS x $LINES`
- Try a different terminal emulator
- Ensure UTF-8 encoding

**jq errors:**
- Verify jq is installed: `jq --version`
- Test query manually: `echo '{}' | jq '.test'`
- Check PATH includes jq

**Build errors:**
- Clean build: `cargo clean && cargo build`
- Update dependencies: `cargo update`
- Check Rust version: `rustc --version`

### Debug Logging

```bash
# Enable debug logs
RUST_LOG=debug cargo run

# Enable trace logs
RUST_LOG=trace cargo run

# Log specific modules
RUST_LOG=jqui::query=debug cargo run
```

## Performance Considerations

- **Large JSON files**: Consider streaming or pagination
- **Complex queries**: Show progress indicators
- **UI updates**: Minimize redraws, use dirty flags
- **Memory**: Profile with valgrind or heaptrack

## Release Process

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Run full test suite
4. Build release binary: `cargo build --release`
5. Test release binary
6. Create git tag: `git tag v0.1.0`
7. Push tag: `git push --tags`
8. Create GitHub release

## Resources

- [Ratatui Book](https://ratatui.rs/book/)
- [jq Manual](https://stedolan.github.io/jq/manual/)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Crossterm Documentation](https://docs.rs/crossterm/)

## Getting Help

- Open an issue on GitHub
- Check existing issues and discussions
- Reach out to maintainers

## License

MIT - See LICENSE file for details
