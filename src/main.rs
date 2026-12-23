use bevy::{color::palettes::basic::PURPLE, prelude::*};
use avian2d::prelude::*;

mod ent;
use crate::ent::move_and_input::{InputObj, MovementV, Player, do_movement, get_input_to_movement};

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, PhysicsPlugins::default()))
        .add_systems(Startup, debug_scene.spawn())
        .add_systems(FixedUpdate, (get_input_to_movement, do_movement).chain())
        .run();
}

fn debug_scene() -> impl SceneList {
    bsn_list! {
        Camera2d
        --
        @player()
    }
}

fn player() -> impl Scene {
    bsn! {
        Player
        RigidBody::Kinematic
        LinearVelocity(Vec2::new(0.,0.))
        Collider::rectangle(50., 100.)
        MovementV(Vec2::new(0.,0.))
        InputObj
        Mesh2d(asset_value(Rectangle::new(50., 100.)))
        MeshMaterial2d<ColorMaterial>(asset_value(Color::from(PURPLE)))
        Transform::default()
    }
}
