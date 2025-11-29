# Snake Game

A classic Snake game implementation built with [Bevy 0.17](https://bevyengine.org/).

## Features

- 🎮 Classic snake gameplay with smooth controls
- 📊 Real-time score tracking
- 🎨 Clean UI with main menu and game over screens
- 🔄 State management for seamless transitions
- ⚡ Built with Bevy's ECS architecture

## Controls

- **Arrow Keys**: Move the snake (Up, Down, Left, Right)
- **Menu Navigation**: Click buttons with mouse

## How to Play

1. Launch the game to see the main menu
2. Click "Start Game" to begin
3. Control the snake to eat red food pellets
4. Each food eaten increases your score and makes the snake longer
5. Avoid hitting walls or your own body
6. When game over, choose to restart or return to the main menu

## Building and Running

### Prerequisites

- Rust toolchain (1.70.0 or later)
- Cargo

### Build

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release
```

### Run

```bash
# Debug mode
cargo run

# Release mode (better performance)
cargo run --release
```

## Project Structure

```
snake/
├── src/
│   ├── main.rs              # Application entry point
│   ├── constants.rs         # Game configuration constants
│   ├── states.rs            # Game state definitions
│   ├── events.rs            # Game event messages
│   ├── resources.rs         # Global resources
│   ├── components.rs        # ECS components and markers
│   └── systems/             # Game systems organized by feature
│       ├── mod.rs           # Systems module exports
│       ├── menu.rs          # Main menu systems
│       ├── game.rs          # Core gameplay systems
│       └── game_over.rs     # Game over screen systems
├── Cargo.toml               # Dependencies and project configuration
└── README.md                # This file
```

## Code Architecture

The project follows a clean, modular architecture using Bevy's Entity Component System (ECS):

### Modules

#### `constants.rs`
Game configuration constants:
- `ARENA_WIDTH` / `ARENA_HEIGHT`: Grid dimensions (20x20)
- `CELL_SIZE`: Pixel size per grid cell (30.0)
- `SNAKE_MOVE_INTERVAL`: Snake movement speed (0.15s)
- `UI_HEIGHT`: Header UI height (60px)

#### `states.rs`
Game state management:
- **Menu**: Main menu screen with start/quit options
- **Playing**: Active gameplay state
- **GameOver**: End screen showing final score

#### `events.rs`
Event messages for game logic:
- `GrowthEvent`: Triggered when snake eats food
- `GameOverEvent`: Triggered on collision

#### `resources.rs`
Global resources:
- `Score`: Tracks current score
- `SnakeSegments`: Stores snake body entity references
- `MoveTimer`: Controls snake movement timing

#### `components.rs`
ECS components and UI markers:
- **Game Entities**: `SnakeHead`, `SnakeSegment`, `Food`, `Position`, `Direction`
- **UI Markers**: `MenuUI`, `GameUI`, `GameOverUI`, `ScoreText`, Button markers

#### `systems/`
Game systems organized by feature:

**`menu.rs`** - Main Menu Systems:
- `setup_camera`: Initializes 2D camera
- `setup_menu`: Creates main menu UI
- `menu_system`: Handles menu button interactions
- `cleanup_menu`: Removes menu entities on exit

**`game.rs`** - Core Gameplay Systems:
- `setup_game`: Spawns snake, food, and UI
- `snake_movement_input`: Processes keyboard input
- `snake_movement`: Updates snake position and checks collisions
- `snake_eating`: Detects food collision and spawns new food
- `snake_growth`: Adds new segments when food is eaten
- `update_score_display`: Updates score text UI
- `check_game_over`: Listens for game over events
- `position_translation`: Converts grid to world coordinates
- `cleanup_game`: Removes game entities on exit

**`game_over.rs`** - Game Over Systems:
- `setup_game_over`: Creates game over screen with final score
- `game_over_system`: Handles restart/menu button interactions
- `cleanup_game_over`: Removes game over entities on exit

## Configuration

You can modify game parameters in `src/constants.rs`:

```rust
pub const ARENA_WIDTH: u32 = 20;           // Grid width
pub const ARENA_HEIGHT: u32 = 20;          // Grid height
pub const CELL_SIZE: f32 = 30.0;           // Pixel size per cell
pub const SNAKE_MOVE_INTERVAL: f32 = 0.15; // Movement speed (seconds)
pub const UI_HEIGHT: u32 = 60;             // Header height in pixels
```

## Dependencies

- **bevy**: Game engine (v0.17.3)
- **rand**: Random number generation for food spawning (v0.9.2)

## License

This project is open source and available for educational purposes.

## Contributing

Feel free to fork this project and submit pull requests for improvements!

## Acknowledgments

- Built with [Bevy Engine](https://bevyengine.org/)
- Inspired by the classic Snake game
