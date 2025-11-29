//! Game state management

use bevy::prelude::*;

/// Represents the current state of the game
#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum GameState {
    /// Main menu screen
    #[default]
    Menu,
    /// Active gameplay
    Playing,
    /// Game over screen
    GameOver,
}
