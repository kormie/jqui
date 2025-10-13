# Project Structure

## Directory Tree

```
jqui/
├── .github/
│   └── workflows/
│       └── ci.yml              # GitHub Actions CI/CD
│
├── examples/
│   ├── sample.json             # Sample user data
│   └── orders.json             # Sample e-commerce data
│
├── src/
│   ├── main.rs                 # Entry point, CLI parsing
│   ├── app.rs                  # Main application state & event loop
│   ├── error.rs                # Custom error types
│   │
│   ├── ui/                     # TUI Components (ratatui)
│   │   ├── mod.rs              # Module coordinator
│   │   ├── layout.rs           # Main layout (3-panel design)
│   │   ├── input_panel.rs      # JSON input display
│   │   ├── query_panel.rs      # Query builder interface
│   │   ├── output_panel.rs     # Results/error display
│   │   ├── help.rs             # Help overlay
│   │   └── theme.rs            # Color schemes
│   │
│   ├── jq/                     # jq Integration
│   │   ├── mod.rs              # Module coordinator
│   │   ├── executor.rs         # Execute jq commands
│   │   ├── validator.rs        # Validate jq syntax
│   │   └── syntax.rs           # jq syntax highlighting
│   │
│   ├── json/                   # JSON Handling
│   │   ├── mod.rs              # Module coordinator
│   │   ├── parser.rs           # Parse & validate JSON
│   │   ├── formatter.rs        # Pretty-print JSON
│   │   └── highlight.rs        # JSON syntax highlighting
│   │
│   ├── query/                  # Query Builder
│   │   ├── mod.rs              # Module coordinator
│   │   ├── builder.rs          # Query construction
│   │   ├── operations.rs       # Available jq operations
│   │   ├── history.rs          # Undo/redo stack
│   │   └── suggestions.rs      # Context-aware suggestions
│   │
│   └── config/                 # Configuration
│       ├── mod.rs              # Module coordinator
│       └── settings.rs         # User settings
│
├── tests/
│   └── integration_test.rs     # Integration tests
│
├── Cargo.toml                  # Rust dependencies
├── Cargo.lock                  # Locked dependencies (generated)
├── Makefile                    # Development commands
├── .gitignore                  # Git ignore rules
├── LICENSE                     # MIT License
│
├── README.md                   # Main documentation
├── QUICKSTART.md               # Quick setup guide
├── DEVELOPMENT.md              # Developer guide
├── CONTRIBUTING.md             # Contribution guidelines
├── CHANGELOG.md                # Version history
└── PROJECT_STRUCTURE.md        # This file
```

## Component Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                         User Input                          │
│                       (Keyboard Events)                     │
└─────────────────┬───────────────────────────────────────────┘
                  │
                  ▼
┌─────────────────────────────────────────────────────────────┐
│                      App (app.rs)                           │
│  ┌─────────────────────────────────────────────────────┐   │
│  │ • Event handling                                    │   │
│  │ • State management                                  │   │
│  │ • Coordinate components                             │   │
│  └─────────────────────────────────────────────────────┘   │
└──┬─────────────┬────────────────┬─────────────┬────────────┘
   │             │                │             │
   ▼             ▼                ▼             ▼
┌──────┐   ┌──────────┐   ┌───────────┐   ┌─────────┐
│  UI  │   │   JSON   │   │   Query   │   │   jq    │
│      │   │ Handling │   │  Builder  │   │Executor │
└──┬───┘   └────┬─────┘   └─────┬─────┘   └────┬────┘
   │            │               │              │
   │            │               │              │
   ▼            ▼               ▼              ▼
┌──────────────────────────────────────────────────┐
│              Terminal Display                    │
└──────────────────────────────────────────────────┘
```

## Data Flow

```
┌──────────────┐
│ User Action  │
└──────┬───────┘
       │
       ▼
┌──────────────────────┐
│  Event Handler       │
│  (app.rs)            │
└──────┬───────────────┘
       │
       ├─────────────────────┐
       │                     │
       ▼                     ▼
┌──────────────┐      ┌─────────────┐
│ Query Builder│      │ UI Update   │
│ (query/)     │      │ (ui/)       │
└──────┬───────┘      └─────────────┘
       │
       ▼
┌──────────────┐
│ jq Executor  │
│ (jq/)        │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│ JSON Output  │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│ Display      │
│ (ui/)        │
└──────────────┘
```

## Module Responsibilities

### `main.rs`
- CLI argument parsing (clap)
- Input reading (file/stdin)
- App initialization
- Logging setup

### `app.rs`
- Application state
- Event loop
- Panel focus management
- Coordinate UI updates
- Query execution

### `ui/`
- **layout.rs**: 3-panel layout, header, footer
- **input_panel.rs**: JSON input with syntax highlighting
- **query_panel.rs**: Query builder with step display
- **output_panel.rs**: Results or error messages
- **help.rs**: Modal help overlay
- **theme.rs**: Color definitions

### `jq/`
- **executor.rs**: Shell out to jq, handle I/O
- **validator.rs**: Pre-validate query syntax
- **syntax.rs**: Highlight jq queries

### `json/`
- **parser.rs**: Parse, validate JSON
- **formatter.rs**: Pretty-print with options
- **highlight.rs**: Syntax highlighting

### `query/`
- **builder.rs**: Build jq query strings
- **operations.rs**: jq operation definitions
- **history.rs**: Undo/redo functionality
- **suggestions.rs**: Context-aware recommendations

### `config/`
- **settings.rs**: User preferences, saved queries

## Key Dependencies

```
ratatui (0.26)     → TUI framework
crossterm (0.27)   → Terminal manipulation
serde_json (1.0)   → JSON parsing
clap (4.5)         → CLI arguments
tokio (1.36)       → Async runtime
syntect (5.2)      → Syntax highlighting
arboard (3.3)      → Clipboard support
anyhow (1.0)       → Error handling
thiserror (1.0)    → Custom errors
```

## Build Process

```
cargo build
     │
     ├─→ Compile dependencies
     │
     ├─→ Compile jqui modules
     │   ├─→ error
     │   ├─→ config
     │   ├─→ json
     │   ├─→ jq
     │   ├─→ query
     │   ├─→ ui
     │   └─→ app
     │
     ├─→ Link binary
     │
     └─→ target/debug/jqui
```

## Testing Strategy

```
Unit Tests          → Individual functions (inline)
Integration Tests   → End-to-end flows (tests/)
UI Tests            → Mock terminal (future)
Performance Tests   → Large JSON files (future)
```

## Future Extensions

Potential areas for expansion:

1. **UI Enhancements**
   - Operation picker modal
   - Multi-panel view
   - Custom layouts
   - Themes

2. **Query Features**
   - Templates
   - Macros
   - Import/export
   - Sharing

3. **Performance**
   - Streaming large files
   - Progressive rendering
   - Caching

4. **Integration**
   - Remote data sources
   - Database queries
   - API exploration

## Getting Started

1. Read [QUICKSTART.md](QUICKSTART.md) for setup
2. Study [DEVELOPMENT.md](DEVELOPMENT.md) for architecture
3. Check [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines
4. Review code starting with `src/main.rs`
