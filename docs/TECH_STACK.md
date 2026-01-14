# Snako Technology Stack

This document explains the technology choices made for Snako and the reasoning behind them.

## Overview

Snako is built with:
- **Language**: Rust
- **TUI Framework**: Ratatui
- **Terminal Backend**: crossterm
- **Serialization**: serde + serde_json
- **Distribution**: cargo-dist

## Why Rust?

### Considered Alternatives

| Language | Framework | Pros | Cons |
|----------|-----------|------|------|
| **Rust** | Ratatui | Single binary, fast, memory-safe | Steeper learning curve |
| Go | BubbleTea | Simple, single binary | Fewer game examples |
| Python | Textual | Easy to learn, rapid development | Requires Python runtime, slower |
| C | ncurses | Maximum control, minimal deps | Manual memory management, platform-specific |

### Why Rust Won

1. **Single Binary Distribution**: Rust compiles to a single executable with no runtime dependencies. Users can download and run immediately without installing Python, Go, or any other runtime.

2. **Performance**: Terminal games need consistent, fast rendering. Rust's zero-cost abstractions ensure the game runs smoothly even on older hardware.

3. **Memory Safety**: Rust's ownership system prevents common bugs like null pointer dereferences and buffer overflows at compile time, not runtime.

4. **Cross-Platform**: The same codebase compiles for Linux, macOS, and Windows without modification.

5. **Ecosystem**: The Rust TUI ecosystem is mature with well-maintained libraries and active communities.

## TUI Framework: Ratatui

### What is Ratatui?

[Ratatui](https://ratatui.rs/) is a Rust library for building rich terminal user interfaces. It's the community-maintained successor to `tui-rs`.

### Why Ratatui over Alternatives?

| Library | Type | Pros | Cons |
|---------|------|------|------|
| **Ratatui** | Immediate-mode | Rich widgets, active community, great docs | Requires understanding immediate-mode rendering |
| crossterm (alone) | Low-level | Maximum control | Must build everything from scratch |
| termion | Low-level | Lightweight | Linux/macOS only, no Windows |
| ncurses-rs | Wrapper | Battle-tested | C dependency, harder cross-compilation |
| FINAL CUT | C++ wrapper | Feature-rich | Not native Rust |

### Ratatui Features We Use

- **Widgets**: Paragraph, Block, Layout for UI composition
- **Styling**: Colors, modifiers (bold, blink) for visual feedback
- **Layout**: Constraint-based layouts that adapt to terminal size
- **Double-buffering**: Only sends actual changes to terminal (efficient)

### Immediate-Mode Rendering Explained

Traditional GUI frameworks are "retained-mode" - you create widgets once and the framework manages their state. Ratatui is "immediate-mode" - you redraw everything every frame.

```rust
// Every frame, we describe what should be on screen
loop {
    terminal.draw(|frame| {
        // Describe entire UI here
        let paragraph = Paragraph::new("Hello");
        frame.render_widget(paragraph, area);
    })?;
}
```

This approach is simpler for games because:
- Game state changes frequently
- No need to synchronize widget state with game state
- Full control over what's rendered when

## Terminal Backend: crossterm

### Why crossterm?

[crossterm](https://github.com/crossterm-rs/crossterm) provides low-level terminal manipulation that works across platforms.

| Backend | Platforms | Features |
|---------|-----------|----------|
| **crossterm** | Linux, macOS, Windows | Full-featured, pure Rust |
| termion | Linux, macOS | Lightweight but no Windows |
| termwiz | Linux, macOS, Windows | Used by wezterm, less documented |

### crossterm Features We Use

- **Raw mode**: Disable line buffering for immediate key input
- **Alternate screen**: Separate buffer that doesn't pollute scrollback
- **Event polling**: Non-blocking keyboard input with timeout
- **Cursor control**: Hide cursor during gameplay
- **Colors**: 256-color and RGB support

## Dependencies Breakdown

```toml
[dependencies]
ratatui = "0.29"           # TUI rendering framework
crossterm = "0.28"         # Terminal manipulation backend
serde = "1.0"              # Serialization framework
serde_json = "1.0"         # JSON format for high scores
directories = "5.0"        # XDG-compliant config paths
rand = "0.8"               # Random number generation
anyhow = "1.0"             # Ergonomic error handling
chrono = "0.4"             # Time handling for game timer
```

### Why Each Dependency?

| Crate | Purpose | Why Not Alternatives? |
|-------|---------|----------------------|
| `ratatui` | TUI framework | Most active, best documented |
| `crossterm` | Terminal backend | Only choice for Windows + pure Rust |
| `serde` + `serde_json` | High score persistence | Industry standard, type-safe |
| `directories` | Find config folder | Handles XDG spec, Windows, macOS correctly |
| `rand` | Apple/dynamite spawning | Fast, well-tested, no external deps |
| `anyhow` | Error handling | Ergonomic, good backtraces |
| `chrono` | Game timer | Handles time zones, formatting |

## Distribution: cargo-dist

### What is cargo-dist?

[cargo-dist](https://opensource.axo.dev/cargo-dist/) automates building and distributing Rust binaries. It generates:
- GitHub Actions workflows
- Shell install scripts (Unix)
- PowerShell install scripts (Windows)
- Pre-built binaries for multiple platforms

### Target Platforms

| Target | OS | Architecture |
|--------|-----|--------------|
| `x86_64-unknown-linux-gnu` | Linux | Intel/AMD 64-bit |
| `aarch64-unknown-linux-gnu` | Linux | ARM 64-bit (Raspberry Pi 4+, etc.) |
| `x86_64-apple-darwin` | macOS | Intel Macs |
| `aarch64-apple-darwin` | macOS | Apple Silicon (M1/M2/M3) |
| `x86_64-pc-windows-msvc` | Windows | Intel/AMD 64-bit |

### Installation Methods

1. **curl/PowerShell** (Recommended for users)
   ```bash
   curl -sSL https://raw.githubusercontent.com/ankitvashisht12/snako/main/scripts/install.sh | bash
   ```

2. **Cargo** (For Rust developers)
   ```bash
   cargo install snako
   ```

3. **Manual download** from GitHub Releases

## Why Not These Alternatives?

### Why Not a Web-Based Game?

- Terminal games have a nostalgic charm
- No browser dependency
- Works over SSH
- Lower latency for gameplay

### Why Not ncurses?

- ncurses is a C library requiring FFI bindings
- Cross-compilation is harder
- Windows support requires PDCurses (different API)
- Ratatui provides similar features in pure Rust

### Why Not a Game Engine (like Bevy)?

- Overkill for a simple snake game
- Larger binary size
- TUI-specific, not general game development

## Future Considerations

### Potential Improvements

1. **Async runtime**: If we add networking (multiplayer), we might add `tokio`
2. **Configuration file**: Could add `toml` for user settings
3. **Sound**: Could add `rodio` for sound effects (optional feature)

### Won't Add

1. **GUI mode**: Keeping it terminal-only for simplicity
2. **Scripting**: No need for Lua/Python scripting in a snake game
3. **Database**: JSON file is sufficient for high scores

## References

- [Ratatui Documentation](https://ratatui.rs/)
- [crossterm Documentation](https://docs.rs/crossterm)
- [The Rust Book](https://doc.rust-lang.org/book/)
- [cargo-dist Documentation](https://opensource.axo.dev/cargo-dist/)
- [Awesome TUIs](https://github.com/rothgar/awesome-tuis)
