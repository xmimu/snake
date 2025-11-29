//! Core gameplay systems

use bevy::prelude::*;

use crate::components::*;
use crate::constants::*;
use crate::events::*;
use crate::resources::*;
use crate::states::GameState;

/// Generates a random food position that doesn't overlap with the snake
fn generate_food_position(snake_positions: &[Position]) -> Position {
    let mut attempts = 0;
    let max_attempts = 1000; // 防止无限循环
    
    loop {
        let new_x = (rand::random::<u32>() % ARENA_WIDTH) as i32;
        let new_y = (rand::random::<u32>() % ARENA_HEIGHT) as i32;
        let new_pos = Position { x: new_x, y: new_y };
        
        // 检查是否与蛇重叠
        if !snake_positions.contains(&new_pos) {
            return new_pos;
        }
        
        attempts += 1;
        if attempts >= max_attempts {
            // 如果尝试太多次，返回任意位置（游戏区域可能被蛇占满）
            return new_pos;
        }
    }
}

/// Initializes the game: spawns snake, food, and score UI
pub fn setup_game(mut commands: Commands, mut segments: ResMut<SnakeSegments>, mut score: ResMut<Score>) {
    // 重置得分和蛇身
    score.0 = 0;
    segments.0.clear();

    // UI - 得分显示
    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Px(60.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                ..default()
            },
            GameUI,
        ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Score: 0"),
                TextFont {
                    font_size: 40.0,
                    ..default()
                },
                TextColor(Color::WHITE),
                ScoreText,
            ));
        });

    // 蛇头
    let head = commands
        .spawn((
            Sprite::from_color(Color::srgb(0.2, 0.8, 0.2), Vec2::splat(CELL_SIZE - 2.0)),
            Transform::default(),
            SnakeHead {
                direction: Direction::Up,
            },
            SnakeSegment,
            Position { x: 10, y: 10 },
        ))
        .id();
    segments.0.push_front(head);

    // 蛇身
    for i in 1..=2 {
        let segment = commands
            .spawn((
                Sprite::from_color(Color::srgb(0.1, 0.6, 0.1), Vec2::splat(CELL_SIZE - 2.0)),
                Transform::default(),
                SnakeSegment,
                Position { x: 10, y: 10 - i },
            ))
            .id();
        segments.0.push_back(segment);
    }

    // 食物 - 生成在不与蛇重叠的位置
    let snake_positions: Vec<Position> = vec![
        Position { x: 10, y: 10 },
        Position { x: 10, y: 9 },
        Position { x: 10, y: 8 },
    ];
    
    let food_pos = generate_food_position(&snake_positions);
    commands.spawn((
        Sprite::from_color(Color::srgb(1.0, 0.0, 0.0), Vec2::splat(CELL_SIZE - 2.0)),
        Transform::default(),
        Food,
        food_pos,
    ));
}

/// Reads keyboard input and updates snake direction
pub fn snake_movement_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut heads: Query<&mut SnakeHead>,
) {
    if let Some(mut head) = heads.iter_mut().next() {
        let dir = if keyboard_input.just_pressed(KeyCode::ArrowLeft) {
            Direction::Left
        } else if keyboard_input.just_pressed(KeyCode::ArrowRight) {
            Direction::Right
        } else if keyboard_input.just_pressed(KeyCode::ArrowDown) {
            Direction::Down
        } else if keyboard_input.just_pressed(KeyCode::ArrowUp) {
            Direction::Up
        } else {
            head.direction
        };

        if dir != head.direction.opposite() {
            head.direction = dir;
        }
    }
}

/// Moves the snake based on the timer, checks for collisions
pub fn snake_movement(
    time: Res<Time>,
    mut timer: ResMut<MoveTimer>,
    segments: ResMut<SnakeSegments>,
    mut heads: Query<(Entity, &SnakeHead)>,
    mut positions: Query<&mut Position>,
    mut game_over_writer: MessageWriter<GameOverEvent>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }

    if let Some((head_entity, head)) = heads.iter_mut().next() {
        let segment_positions = segments
            .0
            .iter()
            .map(|e| *positions.get(*e).unwrap())
            .collect::<Vec<Position>>();

        let mut head_pos = positions.get_mut(head_entity).unwrap();

        match head.direction {
            Direction::Left => head_pos.x -= 1,
            Direction::Right => head_pos.x += 1,
            Direction::Up => head_pos.y += 1,
            Direction::Down => head_pos.y -= 1,
        }

        // 检查撞墙
        if head_pos.x < 0
            || head_pos.y < 0
            || head_pos.x >= ARENA_WIDTH as i32
            || head_pos.y >= ARENA_HEIGHT as i32
        {
            game_over_writer.write(GameOverEvent);
            return;
        }

        // 检查撞自己
        if segment_positions[1..].contains(&*head_pos) {
            game_over_writer.write(GameOverEvent);
            return;
        }

        segment_positions
            .iter()
            .zip(segments.0.iter().skip(1))
            .for_each(|(pos, segment)| {
                *positions.get_mut(*segment).unwrap() = *pos;
            });
    }
}

/// Checks if snake head overlaps food, triggers growth and spawns new food
pub fn snake_eating(
    mut commands: Commands,
    mut growth_writer: MessageWriter<GrowthEvent>,
    food_positions: Query<(Entity, &Position), With<Food>>,
    head_positions: Query<&Position, With<SnakeHead>>,
    segments: Res<SnakeSegments>,
    all_positions: Query<&Position>,
) {
    for head_pos in head_positions.iter() {
        for (entity, food_pos) in food_positions.iter() {
            if food_pos == head_pos {
                commands.entity(entity).despawn();
                growth_writer.write(GrowthEvent);

                // 收集所有蛇身位置
                let snake_positions: Vec<Position> = segments
                    .0
                    .iter()
                    .filter_map(|&e| all_positions.get(e).ok().copied())
                    .collect();

                // 生成新食物，确保不与蛇重叠
                let food_pos = generate_food_position(&snake_positions);

                commands.spawn((
                    Sprite::from_color(Color::srgb(1.0, 0.0, 0.0), Vec2::splat(CELL_SIZE - 2.0)),
                    Transform::default(),
                    Food,
                    food_pos,
                ));
            }
        }
    }
}

/// Handles snake growth when a GrowthEvent is received
pub fn snake_growth(
    mut commands: Commands,
    mut growth_reader: MessageReader<GrowthEvent>,
    mut segments: ResMut<SnakeSegments>,
    mut score: ResMut<Score>,
    positions: Query<&Position>,
) {
    if growth_reader.read().next().is_some() {
        score.0 += 1;
        
        if let Some(last_segment) = segments.0.back() {
            if let Ok(last_pos) = positions.get(*last_segment) {
                let new_segment = commands
                    .spawn((
                        Sprite::from_color(Color::srgb(0.1, 0.6, 0.1), Vec2::splat(CELL_SIZE - 2.0)),
                        Transform::default(),
                        SnakeSegment,
                        Position {
                            x: last_pos.x,
                            y: last_pos.y,
                        },
                    ))
                    .id();
                segments.0.push_back(new_segment);
            }
        }
    }
}

/// Updates the score display text when score changes
pub fn update_score_display(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if score.is_changed() {
        for mut text in &mut query {
            **text = format!("Score: {}", score.0);
        }
    }
}

/// Listens for GameOverEvent and transitions to GameOver state
pub fn check_game_over(
    mut next_state: ResMut<NextState<GameState>>,
    mut game_over_reader: MessageReader<GameOverEvent>,
) {
    if game_over_reader.read().next().is_some() {
        next_state.set(GameState::GameOver);
    }
}

/// Cleans up all game entities when exiting playing state
pub fn cleanup_game(
    mut commands: Commands,
    ui_query: Query<Entity, With<GameUI>>,
    game_entities: Query<Entity, Or<(With<SnakeSegment>, With<Food>)>>,
) {
    for entity in &ui_query {
        commands.entity(entity).despawn();
    }
    for entity in &game_entities {
        commands.entity(entity).despawn();
    }
}

/// Converts grid positions to world coordinates for rendering
pub fn position_translation(mut q: Query<(&Position, &mut Transform)>) {
    for (pos, mut transform) in q.iter_mut() {
        transform.translation = Vec3::new(
            pos.x as f32 * CELL_SIZE - (ARENA_WIDTH as f32 * CELL_SIZE) / 2.0 + CELL_SIZE / 2.0,
            pos.y as f32 * CELL_SIZE - (ARENA_HEIGHT as f32 * CELL_SIZE) / 2.0 + CELL_SIZE / 2.0,
            0.0,
        );
    }
}
