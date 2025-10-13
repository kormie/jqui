# Contributing to jqui

First off, thanks for taking the time to contribute! 🎉

## How to Contribute

### Reporting Bugs

If you find a bug, please create an issue with:
- A clear, descriptive title
- Steps to reproduce the bug
- Expected behavior
- Actual behavior
- Your environment (OS, jq version, jqui version)
- Sample JSON if relevant

### Suggesting Features

We love feature suggestions! Please create an issue with:
- A clear description of the feature
- Why you think it would be useful
- Examples of how it would work
- Any relevant mockups or diagrams

### Pull Requests

1. **Fork the repo** and create your branch from `main`
2. **Make your changes**:
   - Follow the existing code style
   - Add tests for new functionality
   - Update documentation as needed
3. **Test your changes**:
   ```bash
   cargo test
   cargo clippy
   cargo fmt
   ```
4. **Commit your changes**:
   - Use clear, descriptive commit messages
   - Reference any related issues
5. **Push to your fork** and submit a pull request

### Development Setup

```bash
# Clone your fork
git clone https://github.com/YOUR_USERNAME/jqui.git
cd jqui

# Install dependencies (requires Rust 1.70+)
cargo build

# Run tests
cargo test

# Run the app
cargo run -- examples/sample.json

# Check for issues
cargo clippy
cargo fmt --check
```

## Code Style

- Use `cargo fmt` for formatting
- Run `cargo clippy` and address warnings
- Write tests for new functionality
- Keep functions focused and well-documented
- Use meaningful variable names

## Project Structure

```
jqui/
├── src/
│   ├── main.rs          # Entry point
│   ├── app.rs           # Main app logic
│   ├── ui/              # TUI components
│   ├── jq/              # jq integration
│   ├── json/            # JSON handling
│   ├── query/           # Query building
│   └── config/          # Configuration
├── examples/            # Example JSON files
└── tests/               # Integration tests
```

## Testing

- Write unit tests for new functions
- Add integration tests for major features
- Test with various JSON structures
- Verify error handling

## Documentation

- Update README.md for user-facing changes
- Add doc comments for public APIs
- Include examples in documentation
- Update CHANGELOG.md

## Questions?

Feel free to open an issue for any questions about contributing!

## Code of Conduct

Be respectful, inclusive, and considerate. We're all here to build something great together.
