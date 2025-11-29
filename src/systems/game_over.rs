//! Game over screen systems

use bevy::prelude::*;

use crate::components::*;
use crate::resources::*;
use crate::states::GameState;

/// Sets up the game over screen with final score and buttons
pub fn setup_game_over(mut commands: Commands, score: Res<Score>) {
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(20.0),
                ..default()
            },
            GameOverUI,
        ))
        .with_children(|parent| {
            // 游戏结束标题
            parent.spawn((
                Text::new("Game Over"),
                TextFont {
                    font_size: 80.0,
                    ..default()
                },
                TextColor(Color::srgb(0.8, 0.2, 0.2)),
            ));

            // 最终得分
            parent.spawn((
                Text::new(format!("Final Score: {}", score.0)),
                TextFont {
                    font_size: 50.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // 重新游戏按钮
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.7, 0.2)),
                    RestartButton,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Restart"),
                        TextFont {
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            // 返回主菜单按钮
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(200.0),
                        height: Val::Px(60.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.5, 0.5, 0.5)),
                    MenuButton,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Main Menu"),
                        TextFont {
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

/// Handles button interactions on the game over screen
pub fn game_over_system(
    mut next_state: ResMut<NextState<GameState>>,
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, Option<&RestartButton>, Option<&MenuButton>),
        (Changed<Interaction>, With<Button>),
    >,
) {
    for (interaction, mut color, restart_btn, menu_btn) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                if restart_btn.is_some() {
                    next_state.set(GameState::Playing);
                } else if menu_btn.is_some() {
                    next_state.set(GameState::Menu);
                }
            }
            Interaction::Hovered => {
                *color = if restart_btn.is_some() {
                    BackgroundColor(Color::srgb(0.25, 0.8, 0.25))
                } else {
                    BackgroundColor(Color::srgb(0.6, 0.6, 0.6))
                };
            }
            Interaction::None => {
                *color = if restart_btn.is_some() {
                    BackgroundColor(Color::srgb(0.2, 0.7, 0.2))
                } else {
                    BackgroundColor(Color::srgb(0.5, 0.5, 0.5))
                };
            }
        }
    }
}

/// Cleans up game over UI entities when exiting game over state
pub fn cleanup_game_over(mut commands: Commands, query: Query<Entity, With<GameOverUI>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
