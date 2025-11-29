//! A classic Snake game built with Bevy 0.17
//! 
//! ## Features
//! - Main menu with start and quit options
//! - Classic snake gameplay with arrow key controls
//! - Score tracking
//! - Game over screen with restart and menu options
//! - State management for smooth transitions

use bevy::prelude::*;

mod components;
mod constants;
mod events;
mod resources;
mod states;
mod systems;

use constants::*;
use events::*;
use resources::*;
use states::*;
use systems::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Snake Game".to_string(),
                resolution: (
                    (ARENA_WIDTH as f32 * CELL_SIZE) as u32,
                    (ARENA_HEIGHT as f32 * CELL_SIZE) as u32 + UI_HEIGHT,
                )
                    .into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.1, 0.1, 0.1)))
        .init_state::<GameState>()
        .insert_resource(Score::default())
        .insert_resource(SnakeSegments::default())
        .insert_resource(MoveTimer::default())
        .add_message::<GrowthEvent>()
        .add_message::<GameOverEvent>()
        .add_systems(Startup, setup_camera)
        .add_systems(OnEnter(GameState::Menu), setup_menu)
        .add_systems(Update, menu_system.run_if(in_state(GameState::Menu)))
        .add_systems(OnExit(GameState::Menu), cleanup_menu)
        .add_systems(OnEnter(GameState::Playing), setup_game)
        .add_systems(
            Update,
            (
                snake_movement_input,
                snake_movement,
                snake_eating,
                snake_growth,
                update_score_display,
                check_game_over,
            )
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(PostUpdate, position_translation.run_if(in_state(GameState::Playing)))
        .add_systems(OnExit(GameState::Playing), cleanup_game)
        .add_systems(OnEnter(GameState::GameOver), setup_game_over)
        .add_systems(Update, game_over_system.run_if(in_state(GameState::GameOver)))
        .add_systems(OnExit(GameState::GameOver), cleanup_game_over)
        .run();
}


