# Snako Architecture

This document describes the system design and architecture of Snako.

## High-Level Overview

```
┌─────────────────────────────────────────────────────────────┐
│                         main.rs                              │
│  - Terminal setup/teardown                                   │
│  - Panic recovery hook                                       │
│  - Application entry point                                   │
└─────────────────────────┬───────────────────────────────────┘
                          │
                          ▼
┌─────────────────────────────────────────────────────────────┐
│                         app.rs                               │
│  - Main game loop                                            │
│  - Coordinates input, update, render                         │
│  - Manages game state transitions                            │
└─────────────────────────┬───────────────────────────────────┘
                          │
          ┌───────────────┼───────────────┐
          ▼               ▼               ▼
    ┌──────────┐    ┌──────────┐    ┌──────────┐
    │  input/  │    │  game/   │    │   ui/    │
    │ handler  │    │  logic   │    │ renderer │
    └──────────┘    └──────────┘    └──────────┘
          │               │               │
          │               ▼               │
          │        ┌──────────┐          │
          │        │ storage/ │          │
          │        │highscore │          │
          │        └──────────┘          │
          │               │               │
          └───────────────┴───────────────┘
                          │
                          ▼
                   ┌──────────┐
                   │ Terminal │
                   │(crossterm)│
                   └──────────┘
```

## Module Structure

```
src/
├── main.rs              # Entry point
├── app.rs               # Application controller
├── game/
│   ├── mod.rs           # Module exports, Position, Direction
│   ├── state.rs         # GameState, GamePhase
│   ├── snake.rs         # Snake entity
│   ├── apple.rs         # Apple entity
│   ├── dynamite.rs      # Dynamite + DynamiteSpawner
│   ├── collision.rs     # Collision detection
│   └── difficulty.rs    # Speed scaling algorithm
├── input/
│   ├── mod.rs           # Module exports
│   └── handler.rs       # Key event → GameAction mapping
├── ui/
│   ├── mod.rs           # Module exports
│   ├── renderer.rs      # Render orchestration
│   ├── game_screen.rs   # Playing state UI
│   ├── menu_screen.rs   # Menu state UI
│   └── gameover_screen.rs # Game over state UI
└── storage/
    ├── mod.rs           # Module exports
    └── highscore.rs     # Persistence logic
```

## Data Flow

### Game Loop (60 FPS target)

```
┌──────────────────────────────────────────────────────────┐
│                      GAME LOOP                            │
│                                                           │
│  ┌─────────┐    ┌─────────┐    ┌─────────┐    ┌────────┐ │
│  │ RENDER  │───▶│  POLL   │───▶│  INPUT  │───▶│ UPDATE │ │
│  │         │    │ (16ms)  │    │         │    │        │ │
│  └─────────┘    └─────────┘    └─────────┘    └────────┘ │
│       ▲                                            │      │
│       └────────────────────────────────────────────┘      │
└──────────────────────────────────────────────────────────┘
```

1. **RENDER**: Draw current game state to terminal buffer
2. **POLL**: Wait for input events (with timeout)
3. **INPUT**: Convert key events to game actions
4. **UPDATE**: Advance game state (on tick interval)

### Event Processing

```
KeyEvent (crossterm)
        │
        ▼
┌───────────────────┐
│  input/handler.rs │
│                   │
│  KeyCode::Up ────▶│ GameAction::Move(Up)
│  KeyCode::W  ────▶│ GameAction::Move(Up)
│  KeyCode::P  ────▶│ GameAction::Pause
│  KeyCode::Q  ────▶│ GameAction::Quit
└───────────────────┘
        │
        ▼
    GameAction
        │
        ▼
┌───────────────────┐
│     app.rs        │
│                   │
│ Move(dir) ───────▶│ snake.set_direction(dir)
│ Pause    ────────▶│ state.pause()
│ Quit     ────────▶│ should_quit = true
└───────────────────┘
```

## State Machine

### GamePhase Transitions

```
                    ┌─────────┐
                    │  Menu   │◀─────────────────────┐
                    └────┬────┘                      │
                         │                           │
                    Enter/Space                      │
                         │                           │
                         ▼                           │
                    ┌─────────┐                      │
        ┌──────────│ Playing │──────────┐           │
        │          └────┬────┘          │           │
        │               │               │           │
      P/Esc        Collision          Q/Esc         │
        │               │               │           │
        ▼               ▼               │           │
   ┌─────────┐    ┌──────────┐          │           │
   │ Paused  │    │ GameOver │──────────┤           │
   └────┬────┘    └────┬─────┘          │           │
        │              │                │           │
    P/Esc/Enter   Enter/Space           │           │
        │              │                │           │
        ▼              │                ▼           │
   ┌─────────┐         │           Application      │
   │ Playing │         │              Exit          │
   └─────────┘         │                            │
                       └────────────────────────────┘
                          (Restart → Menu or Playing)
```

### State Definitions

| State | Description | Allowed Actions |
|-------|-------------|-----------------|
| `Menu` | Title screen, waiting to start | Start, Quit |
| `Playing` | Active gameplay | Move, Pause, Quit |
| `Paused` | Game frozen, overlay shown | Resume, Quit |
| `GameOver` | Game ended, showing score | Restart, Quit |

## Core Data Structures

### Position

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: i16,  // Signed to detect boundary crossing
    pub y: i16,
}
```

Why `i16`? Allows negative values for boundary detection without overflow.

### Direction

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
```

### Snake

```rust
pub struct Snake {
    pub body: VecDeque<Position>,  // Head at front (index 0)
    pub direction: Direction,
    pub next_direction: Option<Direction>,  // Queued input
    pub should_grow: bool,
}
```

**Why VecDeque?**
- O(1) push_front (add new head)
- O(1) pop_back (remove tail)
- Perfect for snake movement

**Why next_direction?**
- Prevents multiple direction changes per tick
- Avoids 180-degree instant death

### GameState

```rust
pub struct GameState {
    pub phase: GamePhase,
    pub snake: Snake,
    pub apple: Apple,
    pub dynamite_spawner: DynamiteSpawner,
    pub score: u32,
    pub high_score: u32,
    pub start_time: Instant,
    pub paused_duration: Duration,
    pub grid_width: u16,
    pub grid_height: u16,
    pub tick_interval: Duration,
}
```

## Collision Detection

### Collision Types

```
┌────────────────────────────────────────┐
│            GAME GRID                   │
│  ┌──────────────────────────────────┐  │
│  │                                  │  │
│  │    @@####                       │  │
│  │        ##         🍎             │  │
│  │        ##                [3]    │  │
│  │        ##                       │  │
│  │                                  │  │
│  └──────────────────────────────────┘  │
│     Wall collision: head outside grid  │
└────────────────────────────────────────┘

Self collision: head position == any body segment position
Apple collision: head position == apple position
Dynamite collision: head position == any dynamite position
```

### Collision Priority

```rust
fn update_game(&mut self) {
    self.snake.advance();
    let head = self.snake.head();

    // 1. Wall collision (highest priority - immediate death)
    if check_wall_collision(head, width, height) {
        return self.game_over();
    }

    // 2. Self collision (death)
    if check_self_collision(&self.snake) {
        return self.game_over();
    }

    // 3. Dynamite collision (death)
    if check_dynamite_collision(head, &self.dynamite_spawner) {
        return self.game_over();
    }

    // 4. Apple collision (growth + score)
    if head == self.apple.position {
        self.eat_apple();
    }
}
```

## Rendering Pipeline

### Layout Structure

```
┌─────────────────────────────────────────────────────────┐
│                      TERMINAL AREA                       │
│                                                          │
│  ┌────────────────────────────────────────────────────┐ │
│  │ Stats Bar (3 rows)                                  │ │
│  │ Time: 02:35 | Score: 150 | High Score: 420         │ │
│  └────────────────────────────────────────────────────┘ │
│                                                          │
│  ┌────────────────────────────────────────────────────┐ │
│  │                                                     │ │
│  │                    GAME AREA                        │ │
│  │                  (remaining space)                  │ │
│  │                                                     │ │
│  │                                                     │ │
│  └────────────────────────────────────────────────────┘ │
│                                                          │
└─────────────────────────────────────────────────────────┘
```

### Render Flow

```rust
pub fn render(frame: &mut Frame, state: &GameState) {
    match state.phase {
        GamePhase::Menu => render_menu(frame, state),
        GamePhase::Playing => render_game(frame, state),
        GamePhase::Paused => {
            render_game(frame, state);      // Base layer
            render_pause_overlay(frame);     // Overlay
        }
        GamePhase::GameOver => render_game_over(frame, state),
    }
}
```

### Cell Rendering

Each game cell = 2 terminal columns x 1 row (approximate square)

```
Game Position (5, 3) → Terminal Position (inner.x + 10, inner.y + 3)
                                          ↑
                                    5 * 2 = 10
```

## Difficulty System

### Speed Curve

```
Tick Interval (ms)
    │
150 ├──●
    │    ╲
120 ├      ╲
    │        ╲
 90 ├          ╲
    │            ╲
 60 ├              ──────────────────
    │
 50 ├─────────────────────────────── (minimum)
    │
    └───┬───┬───┬───┬───┬───┬───┬───▶ Snake Length
        3  10  20  30  40  50  60
```

### Formula

```rust
fn calculate_tick_interval(length: usize, base: Duration) -> Duration {
    let base_ms = base.as_millis() as f64;  // 150.0
    let min_ms = 50.0;
    let k = 0.15;  // Scaling factor

    let new_ms = min_ms + (base_ms - min_ms) / (1.0 + k * (length - 3.0).max(0.0));

    Duration::from_millis(new_ms as u64)
}
```

## Storage System

### File Location

```
Platform        Path
────────────────────────────────────────────────────────
Linux           ~/.local/share/snako/save.json
macOS           ~/Library/Application Support/com.snako.Snako/save.json
Windows         %LOCALAPPDATA%\snako\save.json
```

### Data Format

```json
{
  "high_score": 1250,
  "total_games_played": 42,
  "total_apples_eaten": 567
}
```

### Load/Save Flow

```
Application Start
       │
       ▼
┌──────────────┐
│ Load save.json│───▶ File exists? ───No───▶ Use defaults (0)
└──────────────┘              │
                             Yes
                              │
                              ▼
                    Parse JSON → GameData
                              │
                              ▼
                    Set state.high_score


Game Over / Application Exit
       │
       ▼
┌──────────────┐
│ Check if     │
│ new high     │───No───▶ Don't save
│ score        │
└──────────────┘
       │Yes
       ▼
┌──────────────┐
│ Update GameData │
│ Write save.json │
└──────────────┘
```

## Error Handling Strategy

### Terminal Recovery

```rust
fn main() -> Result<()> {
    // Install panic hook BEFORE any terminal setup
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();  // Best effort
        original_hook(info);
    }));

    // Now safe to setup terminal
    let mut terminal = setup_terminal()?;

    // ... game loop ...

    // Normal cleanup
    restore_terminal()?;
    Ok(())
}
```

### Error Propagation

```
Low-level error (IO, JSON parse)
            │
            ▼
    anyhow::Error (with context)
            │
            ▼
    Propagate to main()
            │
            ▼
    restore_terminal()
            │
            ▼
    Print error and exit
```

## Testing Strategy

### Unit Tests

| Module | Tests |
|--------|-------|
| `collision.rs` | Wall bounds, self-collision detection |
| `difficulty.rs` | Speed curve values, bounds |
| `snake.rs` | Movement, growth, direction queuing |

### Integration Tests

| Test | Description |
|------|-------------|
| `game_tests.rs` | Full game tick simulation |
| `storage_tests.rs` | Save/load round-trip |

### Manual Testing Checklist

- [ ] Game runs on Linux terminal
- [ ] Game runs on macOS Terminal.app
- [ ] Game runs on macOS iTerm2
- [ ] Game runs on Windows Terminal
- [ ] Game runs on Windows cmd.exe
- [ ] Terminal resize doesn't crash
- [ ] Pause/resume works correctly
- [ ] High score persists between sessions
- [ ] Ctrl+C exits cleanly

## Performance Considerations

### Target Metrics

| Metric | Target | Reason |
|--------|--------|--------|
| Frame rate | 60 FPS | Smooth input response |
| Input latency | < 16ms | Responsive controls |
| Memory usage | < 10 MB | Works on minimal systems |
| Binary size | < 5 MB | Quick downloads |

### Optimizations Applied

1. **Double buffering**: Ratatui only sends changed cells
2. **Efficient collections**: VecDeque for O(1) snake operations
3. **Release builds**: LTO enabled for smaller/faster binary
4. **Minimal allocations**: Reuse buffers in game loop

## Future Architecture Considerations

### Potential Extensions

1. **Multiplayer**: Would require async runtime (tokio), network module
2. **Themes**: Configuration module for colors/symbols
3. **Replay**: Event recording module for game replays

### Won't Change

1. **Immediate-mode rendering**: Core design principle
2. **Single-threaded**: No need for complexity
3. **Pure Rust**: No C dependencies
