//! Game components

use bevy::prelude::*;

// ============================================================================
// Game Entities
// ============================================================================

/// The four possible movement directions for the snake
#[derive(PartialEq, Copy, Clone, Debug)]
pub enum Direction {
    Left,
    Up,
    Right,
    Down,
}

impl Direction {
    /// Returns the opposite direction
    pub fn opposite(&self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }
}

/// Marks the head of the snake and stores its current direction
#[derive(Component)]
pub struct SnakeHead {
    pub direction: Direction,
}

/// Marks an entity as part of the snake's body
#[derive(Component)]
pub struct SnakeSegment;

/// Marks an entity as food that the snake can eat
#[derive(Component)]
pub struct Food;

/// Grid position of an entity
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

// ============================================================================
// UI Markers
// ============================================================================

/// Marks UI elements belonging to the main menu
#[derive(Component)]
pub struct MenuUI;

/// Marks UI elements belonging to the game screen
#[derive(Component)]
pub struct GameUI;

/// Marks UI elements belonging to the game over screen
#[derive(Component)]
pub struct GameOverUI;

/// Marks the text element displaying the score
#[derive(Component)]
pub struct ScoreText;

/// Marks the "Start Game" button
#[derive(Component)]
pub struct StartButton;

/// Marks the "Quit Game" button
#[derive(Component)]
pub struct QuitButton;

/// Marks the "Restart" button
#[derive(Component)]
pub struct RestartButton;

/// Marks the "Main Menu" button
#[derive(Component)]
pub struct MenuButton;
