# Snako Development Guide

This guide will help you set up your development environment and contribute to Snako.

## Prerequisites

### 1. Install Rust

Snako is written in Rust. You'll need to install the Rust toolchain first.

#### macOS / Linux

Open your terminal and run:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the prompts (press Enter for default installation).

After installation, restart your terminal or run:

```bash
source $HOME/.cargo/env
```

#### Windows

Download and run the installer from [rustup.rs](https://rustup.rs/).

Alternatively, in PowerShell:

```powershell
winget install Rustlang.Rustup
```

### 2. Verify Installation

```bash
rustc --version
# Should output something like: rustc 1.75.0 (82e1608df 2023-12-21)

cargo --version
# Should output something like: cargo 1.75.0 (1d8b05cdd 2023-11-20)
```

### 3. (Optional) Install Additional Tools

For the best development experience:

```bash
# Install useful components
rustup component add clippy     # Linter
rustup component add rustfmt    # Code formatter

# Install cargo-watch for auto-rebuild during development
cargo install cargo-watch
```

## Getting the Source Code

### Clone the Repository

```bash
git clone https://github.com/ankitvashisht12/snako.git
cd snako
```

## Building the Project

### Development Build (Fast compilation, slower runtime)

```bash
cargo build
```

The binary will be at `target/debug/snako`.

### Release Build (Slower compilation, optimized runtime)

```bash
cargo build --release
```

The binary will be at `target/release/snako`.

## Running the Game

### Run Directly with Cargo

```bash
# Development build
cargo run

# Release build (recommended for actual gameplay)
cargo run --release
```

### Run the Binary

```bash
# Development
./target/debug/snako

# Release
./target/release/snako
```

## Development Workflow

### Auto-Rebuild on Changes

Using `cargo-watch`:

```bash
cargo watch -x run
```

This will automatically rebuild and run the game whenever you save a file.

### Running Tests

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_wall_collision
```

### Code Formatting

```bash
# Check formatting
cargo fmt -- --check

# Apply formatting
cargo fmt
```

### Linting

```bash
# Run clippy linter
cargo clippy

# Fail on warnings (CI mode)
cargo clippy -- -D warnings
```

### Full CI Check (Before Committing)

```bash
cargo fmt -- --check && cargo clippy -- -D warnings && cargo test
```

## Project Structure

```
snako/
├── Cargo.toml           # Project manifest and dependencies
├── Cargo.lock           # Locked dependency versions
├── src/
│   ├── main.rs          # Application entry point
│   ├── app.rs           # Main game loop and state management
│   ├── game/            # Game logic
│   │   ├── mod.rs       # Module exports
│   │   ├── state.rs     # GameState struct
│   │   ├── snake.rs     # Snake entity
│   │   ├── apple.rs     # Apple spawning
│   │   ├── dynamite.rs  # Dynamite hazards
│   │   ├── collision.rs # Collision detection
│   │   └── difficulty.rs# Speed scaling
│   ├── input/           # Input handling
│   │   ├── mod.rs
│   │   └── handler.rs   # Key event processing
│   ├── ui/              # User interface
│   │   ├── mod.rs
│   │   ├── renderer.rs  # Render orchestration
│   │   ├── game_screen.rs
│   │   ├── menu_screen.rs
│   │   └── gameover_screen.rs
│   └── storage/         # Persistence
│       ├── mod.rs
│       └── highscore.rs # High score save/load
├── docs/                # Documentation
│   ├── TECH_STACK.md
│   ├── ARCHITECTURE.md
│   └── DEVELOPMENT.md   # (this file)
└── tests/               # Integration tests
    └── game_tests.rs
```

## Making Changes

### Adding a New Feature

1. Create a new branch:
   ```bash
   git checkout -b feature/my-feature
   ```

2. Make your changes

3. Add tests for new functionality

4. Run the full CI check:
   ```bash
   cargo fmt -- --check && cargo clippy -- -D warnings && cargo test
   ```

5. Commit with a descriptive message:
   ```bash
   git commit -m "Add: description of feature"
   ```

6. Push and create a pull request

### Commit Message Format

```
Type: Short description

Longer description if needed.

- Bullet points for multiple changes
- Another change
```

Types:
- `Add`: New feature
- `Fix`: Bug fix
- `Update`: Improvement to existing feature
- `Refactor`: Code restructuring
- `Docs`: Documentation changes
- `Test`: Adding or updating tests

## Debugging Tips

### TUI Applications Are Tricky

Since the application takes over the terminal, you can't just `println!()` for debugging.

#### Option 1: Log to File

```rust
use std::fs::OpenOptions;
use std::io::Write;

fn debug_log(msg: &str) {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open("/tmp/snako_debug.log")
        .unwrap();
    writeln!(file, "{}", msg).unwrap();
}
```

Then in another terminal:
```bash
tail -f /tmp/snako_debug.log
```

#### Option 2: Restore Terminal Temporarily

```rust
// In your code where you want to debug
restore_terminal().unwrap();
println!("Debug: {:?}", some_value);
std::thread::sleep(std::time::Duration::from_secs(2));
setup_terminal().unwrap();
```

#### Option 3: Use a Debugger

With VS Code + rust-analyzer:

1. Add to `.vscode/launch.json`:
   ```json
   {
     "version": "0.2.0",
     "configurations": [
       {
         "type": "lldb",
         "request": "launch",
         "name": "Debug Snako",
         "cargo": {
           "args": ["build", "--bin=snako", "--package=snako"]
         },
         "args": [],
         "cwd": "${workspaceFolder}",
         "terminal": "external"
       }
     ]
   }
   ```

2. Set breakpoints in your code
3. Run the debugger (F5)

### Common Issues

#### Game Doesn't Start

- Check terminal size: Game requires minimum ~40x20 characters
- Try a different terminal emulator
- Check for error messages in stderr

#### Keyboard Input Not Working

- Make sure you're not running inside tmux/screen with conflicting keybindings
- On macOS, make sure Terminal.app or iTerm2 is the active window

#### Colors Look Wrong

- Use a terminal that supports 256 colors or true color
- Check your `TERM` environment variable:
  ```bash
  echo $TERM
  # Should be something like xterm-256color
  ```

#### Game Crashes on Resize

- This is a known edge case; the game should handle it gracefully
- If it doesn't, please file a bug report

## Testing Your Changes

### Manual Testing Checklist

Before submitting a PR, test these scenarios:

- [ ] Start game from menu
- [ ] Move snake in all directions
- [ ] Eat apple (score increases, snake grows)
- [ ] Collide with wall (game over)
- [ ] Collide with self (game over)
- [ ] Collide with dynamite (game over)
- [ ] Pause and resume
- [ ] Restart after game over
- [ ] Quit from menu, game, pause, and game over screens
- [ ] High score persists after restarting the application
- [ ] Resize terminal during gameplay

### Running in Different Terminals

Test on as many terminals as you have access to:

| Platform | Terminals to Test |
|----------|-------------------|
| Linux | gnome-terminal, konsole, alacritty, kitty |
| macOS | Terminal.app, iTerm2, Alacritty |
| Windows | Windows Terminal, cmd.exe, PowerShell |

## Release Process

Releases are automated via GitHub Actions.

1. Update version in `Cargo.toml`
2. Update `CHANGELOG.md`
3. Commit: `git commit -m "Release: v0.2.0"`
4. Tag: `git tag v0.2.0`
5. Push: `git push && git push --tags`

GitHub Actions will automatically:
- Build binaries for all platforms
- Create a GitHub release
- Upload artifacts
- Generate install scripts

## Getting Help

- **Questions**: Open a GitHub Discussion
- **Bugs**: Open a GitHub Issue with reproduction steps
- **Feature Requests**: Open a GitHub Issue with use case description

## Resources

- [Rust Book](https://doc.rust-lang.org/book/) - Learn Rust
- [Ratatui Docs](https://ratatui.rs/) - TUI framework docs
- [crossterm Docs](https://docs.rs/crossterm) - Terminal backend docs
- [Awesome TUIs](https://github.com/rothgar/awesome-tuis) - Inspiration
