# Quick Start Guide

Get up and running with jqui in under 5 minutes!

## Prerequisites

1. **Install Rust** (if you haven't already):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

2. **Install jq**:
   ```bash
   # macOS
   brew install jq
   
   # Ubuntu/Debian
   sudo apt-get install jq
   
   # Windows (with Chocolatey)
   choco install jq
   ```

## Installation

```bash
# Clone the repository
git clone https://github.com/kormie/jqui.git
cd jqui

# Build and run
cargo run -- examples/sample.json
```

That's it! You should now see the jqui interface.

## First Steps

### 1. Navigation
- Press `Tab` to cycle between panels
- Use `↑` and `↓` to navigate

### 2. Building Your First Query

Let's filter active users from the sample data:

1. Press `a` to add an operation
2. Select "Access Field" and enter `users`
3. Press `a` again, select "Array Iterator"
4. Press `a` again, select "Select" and enter `.active`
5. Press `a` once more, select "Field" and enter `name`

Your query should now be: `.users[] | select(.active) | .name`

You'll see the output panel showing: `"Alice Johnson"` and `"Bob Smith"`

### 3. Essential Keyboard Shortcuts

| Key | Action |
|-----|--------|
| `a` | Add operation |
| `d` | Delete last step |
| `u` | Undo |
| `c` | Copy query |
| `?` | Help |
| `q` | Quit |

### 4. Try These Examples

**Get all user emails:**
```
.users[] | .email
```

**Filter by age > 25:**
```
.users[] | select(.age > 25)
```

**Sort users by name:**
```
.users | sort_by(.name)
```

**Get unique tags:**
```
.users[].tags[] | unique
```

## Using with Your Own Data

### From a file:
```bash
cargo run -- path/to/your/data.json
```

### From stdin:
```bash
cat your-data.json | cargo run
curl https://api.example.com/data | cargo run
```

### With an initial query:
```bash
cargo run -- data.json -q '.items[] | select(.active)'
```

## Common Use Cases

### 1. API Response Exploration
```bash
curl https://api.github.com/users/kormie | cargo run
```

### 2. Log File Analysis
```bash
cat app.log | jq -s '.' | cargo run
```

### 3. Data Transformation
Build complex transformations interactively, then copy the final query:
1. Build your query in jqui
2. Press `Alt+c` to copy
3. Use in scripts: `cat data.json | jq 'YOUR_QUERY'`

## Tips for Beginners

1. **Start Simple**: Begin with `.` (identity), then add operations one at a time
2. **Use Tab**: Switch between panels to see input/output while building
3. **Check Errors**: Red errors in the output panel show what went wrong
4. **Experiment**: Press `u` to undo - don't be afraid to try things!
5. **Get Help**: Press `?` anytime to see all keyboard shortcuts

## What's Next?

- Read the full [README.md](README.md) for detailed features
- Check out [DEVELOPMENT.md](DEVELOPMENT.md) to understand the architecture
- Try the [orders.json](examples/orders.json) example for e-commerce data
- Visit [jq manual](https://stedolan.github.io/jq/manual/) for advanced jq features

## Troubleshooting

**"jq not found" error:**
- Make sure jq is installed: `jq --version`
- Check it's in your PATH: `which jq`

**TUI looks broken:**
- Try a different terminal
- Ensure your terminal supports UTF-8
- Check terminal size (minimum 80x24)

**Can't parse my JSON:**
- Validate it: `cat file.json | jq .`
- Check for proper encoding (UTF-8)

## Getting Help

- Press `?` for in-app help
- Open an issue on GitHub
- Check existing issues for solutions

---

**Happy querying!** 🎉

For more details, see the full [README.md](README.md)
