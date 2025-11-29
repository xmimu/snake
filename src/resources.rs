//! Game resources

use bevy::prelude::*;
use std::collections::VecDeque;

use crate::constants::SNAKE_MOVE_INTERVAL;

/// Tracks the player's current score
#[derive(Resource, Default)]
pub struct Score(pub u32);

/// Stores all snake segment entities in order (head to tail)
#[derive(Resource, Default)]
pub struct SnakeSegments(pub VecDeque<Entity>);

/// Timer for controlling snake movement speed
#[derive(Resource)]
pub struct MoveTimer(pub Timer);

impl Default for MoveTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(
            SNAKE_MOVE_INTERVAL,
            TimerMode::Repeating,
        ))
    }
}
