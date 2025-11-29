//! Game events

use bevy::prelude::*;

/// Message sent when the snake eats food and should grow
#[derive(Message)]
pub struct GrowthEvent;

/// Message sent when the game should end (collision detected)
#[derive(Message)]
pub struct GameOverEvent;
