.PHONY: help build run test clean fmt lint check install dev watch release

# Default target
help:
	@echo "jqui - Development Commands"
	@echo ""
	@echo "Usage: make [target]"
	@echo ""
	@echo "Targets:"
	@echo "  build     - Build the project in debug mode"
	@echo "  run       - Run the application with sample data"
	@echo "  test      - Run all tests"
	@echo "  clean     - Clean build artifacts"
	@echo "  fmt       - Format code"
	@echo "  lint      - Run clippy linter"
	@echo "  check     - Check code without building"
	@echo "  install   - Install the binary"
	@echo "  dev       - Run with hot reload"
	@echo "  watch     - Watch and rebuild on changes"
	@echo "  release   - Build optimized release binary"
	@echo "  check-jq  - Verify jq is installed"

# Build in debug mode
build:
	cargo build

# Run with sample data
run:
	cargo run -- examples/sample.json

# Run with orders example
run-orders:
	cargo run -- examples/orders.json

# Run all tests
test:
	cargo test

# Clean build artifacts
clean:
	cargo clean

# Format code
fmt:
	cargo fmt

# Check formatting
fmt-check:
	cargo fmt -- --check

# Run clippy
lint:
	cargo clippy -- -D warnings

# Check code
check:
	cargo check

# Install binary
install:
	cargo install --path .

# Development mode with logging
dev:
	RUST_LOG=debug cargo run -- examples/sample.json

# Watch for changes and rebuild
watch:
	cargo watch -x 'run -- examples/sample.json'

# Build release binary
release:
	cargo build --release

# Strip release binary (Linux/macOS)
strip:
	strip target/release/jqui

# Check if jq is installed
check-jq:
	@which jq > /dev/null && echo "✓ jq is installed" || (echo "✗ jq not found. Please install jq first." && exit 1)

# Run all checks before commit
pre-commit: fmt-check lint test
	@echo "✓ All pre-commit checks passed!"

# Full CI check
ci: check test lint fmt-check
	@echo "✓ CI checks complete!"

# Create release build and run
run-release: release
	./target/release/jqui examples/sample.json

# Open documentation
docs:
	cargo doc --open

# Quick dev setup
setup: check-jq
	@echo "Installing development dependencies..."
	cargo install cargo-watch
	@echo "✓ Setup complete! Run 'make help' to see available commands"
