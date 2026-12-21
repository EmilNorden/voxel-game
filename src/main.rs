
use bevy::prelude::*;

mod core;
mod bevy_game;

fn setup(mut commands: Commands) {
    //TODO: This shouldnt be here.
    // Transform for the camera and lighting, looking at (0,0,0) (the position of the mesh).
   let light_transform =
        Transform::from_xyz(2.5, 2.5, 2.5).looking_at(Vec3::ZERO, Vec3::Y);

    // Light up the scene.
    commands.spawn((DirectionalLight::default(), light_transform));
}

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.5, 0.5, 0.9)))
        .add_plugins(DefaultPlugins)
        .add_plugins((
            bevy_game::world::WorldPlugin,
            bevy_game::input::InputPlugin,
            bevy_game::player::PlayerPlugin,
            bevy_game::physics::PhysicsPlugin))
        .add_systems(Startup, setup)
        .run();
}