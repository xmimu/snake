//! Menu-related systems

use bevy::prelude::*;

use crate::components::*;
use crate::states::GameState;

/// Spawns the 2D camera
pub fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// Sets up the main menu UI with title and buttons
pub fn setup_menu(mut commands: Commands) {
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
            MenuUI,
        ))
        .with_children(|parent| {
            // 标题
            parent.spawn((
                Text::new("Snake Game"),
                TextFont {
                    font_size: 80.0,
                    ..default()
                },
                TextColor(Color::srgb(0.2, 0.8, 0.2)),
            ));

            // 开始按钮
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
                    StartButton,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Start Game"),
                        TextFont {
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });

            // 退出按钮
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
                    BackgroundColor(Color::srgb(0.7, 0.2, 0.2)),
                    QuitButton,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Quit Game"),
                        TextFont {
                            font_size: 30.0,
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

/// Handles button interactions in the main menu
pub fn menu_system(
    mut next_state: ResMut<NextState<GameState>>,
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, Option<&StartButton>, Option<&QuitButton>),
        (Changed<Interaction>, With<Button>),
    >,
    mut exit: MessageWriter<AppExit>,
) {
    for (interaction, mut color, start_btn, quit_btn) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                if start_btn.is_some() {
                    next_state.set(GameState::Playing);
                } else if quit_btn.is_some() {
                    exit.write(AppExit::Success);
                }
            }
            Interaction::Hovered => {
                *color = if start_btn.is_some() {
                    BackgroundColor(Color::srgb(0.25, 0.8, 0.25))
                } else {
                    BackgroundColor(Color::srgb(0.8, 0.25, 0.25))
                };
            }
            Interaction::None => {
                *color = if start_btn.is_some() {
                    BackgroundColor(Color::srgb(0.2, 0.7, 0.2))
                } else {
                    BackgroundColor(Color::srgb(0.7, 0.2, 0.2))
                };
            }
        }
    }
}

/// Cleans up menu UI entities when exiting menu state
pub fn cleanup_menu(mut commands: Commands, query: Query<Entity, With<MenuUI>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
