use avian2d::dynamics::rigid_body::LinearVelocity;
use bevy::prelude::*;

#[derive(Component, Clone, Default)]
pub struct Player;

#[derive(Component, Clone, Default)]
pub struct MovementV(pub Vec2);

#[derive(Component, Clone, Default)]
pub struct InputObj;

pub fn get_input_to_movement(
    mut input_and_move: Query<&mut MovementV, With<InputObj>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    for mut move_v in &mut input_and_move {
        let input_v = Vec2::new(
            {
                if keys.pressed(KeyCode::KeyD) {
                    1.
                }
                else if keys.pressed(KeyCode::KeyA) {
                    -1.
                }
                else {
                    0.
                }
            },
            {
                if keys.pressed(KeyCode::KeyW) {
                    1.
                }
                else if keys.pressed(KeyCode::KeyS) {
                    -1.
                }
                else {
                    0.
                }
            }
        );

        move_v.0 = input_v;

    }
}

pub fn do_movement(
    mut query: Query<(&mut LinearVelocity, &MovementV)>,
    time: Res<Time>,
) {
    let delta_secs = time.delta_secs();
    for (mut linear_velocity, movement_v) in &mut query {
        linear_velocity.x = movement_v.0.x * 20.0;
        linear_velocity.y = movement_v.0.y * 20.0;
        linear_velocity.normalize();
        println!("{}, {}", movement_v.0, linear_velocity.x);
    }
}
