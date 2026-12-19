use std::f32::consts::FRAC_PI_2;

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
    render::render_resource::PrimitiveTopology,
    input::mouse::AccumulatedMouseMotion,
    window::{CursorGrabMode, CursorOptions},
};

use crate::bevy_game::{player::PlayerFpsCamera, world::CustomUV};

mod core;
mod bevy_game;

fn setup(mut commands: Commands) {
    //TODO: This shouldnt be here.
    // Transform for the camera and lighting, looking at (0,0,0) (the position of the mesh).
    let camera_and_light_transform =
        Transform::from_xyz(1.8, 1.8, 1.8).looking_at(Vec3::ZERO, Vec3::Y);

    // Camera in 3D space.
    commands.spawn((Camera3d::default(), camera_and_light_transform, PlayerFpsCamera));

    // Light up the scene.
    commands.spawn((PointLight::default(), camera_and_light_transform));
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins((
            bevy_game::world::WorldPlugin,
            bevy_game::input::InputPlugin,
            bevy_game::player::PlayerPlugin))
        .add_systems(Startup, setup)
        .run();
}