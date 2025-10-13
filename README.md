# jqui - Interactive jq Query Builder

<div align="center">

**A beautiful, blazingly fast TUI for building jq queries interactively** 🚀

[![Rust](https://img.shields.io/badge/rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

</div>

## ✨ Features

- 🎯 **Interactive Query Building** - Build complex jq queries through an intuitive TUI
- ⚡ **Real-time Results** - See query results update as you build your filter
- 🎨 **Beautiful Interface** - Modern, colorful TUI with syntax highlighting
- 📋 **Multiple Input Sources** - Read from stdin, files, or paste directly
- 🔄 **Live Preview** - See intermediate results at each query stage
- 📝 **Query History** - Navigate through previous queries with undo/redo
- 🎯 **Smart Suggestions** - Context-aware suggestions for keys, filters, and functions
- 💾 **Export & Save** - Copy queries to clipboard or save for later
- ⌨️ **Keyboard-First** - Optimized keyboard shortcuts for power users
- 🎨 **Syntax Highlighting** - Color-coded JSON and jq syntax
- 🚫 **Error Handling** - Clear, helpful error messages with suggestions

## 🚀 Quick Start

```bash
# Read from stdin
cat data.json | jqui

# Read from file
jqui data.json

# Read from file with initial query
jqui data.json -q '.items[] | select(.active)'

# Interactive mode (paste JSON directly)
jqui
```

## 📦 Installation

### From Source

```bash
git clone https://github.com/kormie/jqui
cd jqui
cargo build --release
cargo install --path .
```

### Prerequisites

- Rust 1.70 or higher
- `jq` installed and available in PATH

## 🎮 Usage

### Interface Layout

```
┌─────────────────────────────────────────────────────────────┐
│ jqui - Interactive jq Query Builder                    [?]  │
├─────────────────────────────────────────────────────────────┤
│ Input JSON                                              [1] │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ {                                                       │ │
│ │   "users": [                                            │ │
│ │     {"name": "Alice", "age": 30, "active": true}        │ │
│ │   ]                                                     │ │
│ │ }                                                       │ │
│ └─────────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│ Query Builder                                           [2] │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ . → .users → [] → select(.active) → .name              │ │
│ │                                                         │ │
│ │ Current: .users[] | select(.active) | .name            │ │
│ └─────────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│ Output Preview                                          [3] │
│ ┌─────────────────────────────────────────────────────────┐ │
│ │ "Alice"                                                 │ │
│ │                                                         │ │
│ │ 1 result(s)                                             │ │
│ └─────────────────────────────────────────────────────────┘ │
├─────────────────────────────────────────────────────────────┤
│ [a]dd filter [e]dit [d]elete [u]ndo [r]edo [c]opy [q]uit  │
└─────────────────────────────────────────────────────────────┘
```

### Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `a` | Add new filter/operation |
| `e` | Edit current query step |
| `d` | Delete current step |
| `u` | Undo last change |
| `r` | Redo |
| `c` | Copy query to clipboard |
| `s` | Save query to file |
| `Tab` | Cycle focus between panels |
| `↑/↓` | Navigate query steps |
| `Enter` | Apply/confirm |
| `Esc` | Cancel/back |
| `?` | Show help |
| `q` | Quit |

### Query Building Workflow

1. **Load JSON** - Paste or load JSON data
2. **Add Operations** - Press `a` to add filters, maps, selects, etc.
3. **See Results** - View live results as you build
4. **Refine** - Edit or delete steps as needed
5. **Export** - Copy final query with `c`

### Common Operations

- **Filter Arrays**: `.array[]` or `.array[] | select(.condition)`
- **Map Objects**: `.array[] | {key: .value}`
- **Filter Keys**: `.object | keys | .[]`
- **Conditional**: `if .condition then .true else .false end`
- **Group By**: `group_by(.field)`
- **Sort**: `sort_by(.field)`
- **Unique**: `unique` or `unique_by(.field)`

## 🏗️ Architecture

```
jqui/
├── src/
│   ├── main.rs              # Entry point, CLI args, app initialization
│   ├── app.rs               # Main application state and logic
│   ├── ui/                  # TUI components
│   │   ├── mod.rs           # UI module coordinator
│   │   ├── layout.rs        # Layout management
│   │   ├── input_panel.rs   # JSON input display
│   │   ├── query_panel.rs   # Query builder interface
│   │   ├── output_panel.rs  # Results display
│   │   ├── help.rs          # Help overlay
│   │   └── theme.rs         # Color schemes and styling
│   ├── jq/                  # jq integration
│   │   ├── mod.rs           # jq module coordinator
│   │   ├── executor.rs      # Execute jq commands
│   │   ├── validator.rs     # Validate jq syntax
│   │   └── syntax.rs        # jq syntax highlighting
│   ├── json/                # JSON handling
│   │   ├── mod.rs           # JSON module coordinator
│   │   ├── parser.rs        # JSON parsing and validation
│   │   ├── formatter.rs     # Pretty printing
│   │   └── highlight.rs     # JSON syntax highlighting
│   ├── query/               # Query builder
│   │   ├── mod.rs           # Query module coordinator
│   │   ├── builder.rs       # Query construction logic
│   │   ├── operations.rs    # Available jq operations
│   │   ├── suggestions.rs   # Context-aware suggestions
│   │   └── history.rs       # Undo/redo stack
│   ├── config/              # Configuration
│   │   ├── mod.rs           # Config module coordinator
│   │   └── settings.rs      # User settings and preferences
│   └── error.rs             # Error types and handling
├── tests/                   # Integration tests
├── examples/                # Example JSON files and queries
├── Cargo.toml
└── README.md
```

## 🎯 Design Goals

- **Performance**: Handle large JSON files (100MB+) smoothly
- **Usability**: Intuitive for beginners, powerful for experts
- **Maintainability**: Clean architecture, well-tested, documented
- **Extensibility**: Easy to add new operations and features
- **Reliability**: Robust error handling, never crash

## 🛠️ Development

```bash
# Run in development mode
cargo run

# Run with test data
cargo run -- examples/sample.json

# Run tests
cargo test

# Run with logging
RUST_LOG=debug cargo run

# Lint
cargo clippy

# Format
cargo fmt
```

## 📚 Dependencies

- `ratatui` - TUI framework
- `crossterm` - Terminal manipulation
- `serde_json` - JSON parsing
- `clap` - CLI argument parsing
- `tokio` - Async runtime
- `syntect` - Syntax highlighting
- `clipboard` - Clipboard integration

## 🗺️ Roadmap

- [ ] v0.1: Basic interactive query building
- [ ] v0.2: Syntax highlighting and error messages
- [ ] v0.3: Query history and suggestions
- [ ] v0.4: Templates and saved queries
- [ ] v0.5: Advanced features (regex, custom functions)
- [ ] v1.0: Stable release with full feature set

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📝 License

MIT License - see LICENSE file for details

## 🙏 Acknowledgments

- [jq](https://stedolan.github.io/jq/) - The amazing JSON processor
- [ratatui](https://github.com/ratatui-org/ratatui) - Excellent TUI framework
- Inspired by other interactive CLI tools like `lazygit`, `k9s`, etc.

---

Made with ❤️ by [Kormie](https://kormie.link)
