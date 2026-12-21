use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::bevy_game::{
    input::InputActions,
    physics::{AccumulatedForces, Collider, EdgeGuard, GoalVelocity, Grounded, Velocity},
    world::VoxelWorld,
};

pub const WALK_SPEED: f32 = 15.0;
pub const EYE_HEIGHT: f32 = 1.8;

#[derive(Component)]
pub struct PlayerBody;

#[derive(Component)]
pub struct PlayerFpsCamera;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(Update, (update_player_camera, update_player_movement));
    }
}

fn spawn_player(mut commands: Commands, world: Res<VoxelWorld>) {
    let spawn_height = world.height_at(5, 5) + 1;
    println!("Spawning at height: {}", spawn_height);
    commands
        .spawn((
            PlayerBody,
            Transform::from_xyz(5.0, spawn_height as f32, 5.0),
            Velocity(Vec3::ZERO),
            GoalVelocity(Vec3::ZERO),
            AccumulatedForces(Vec3::ZERO),
            Grounded(false),
            Collider {
                half_extents: Vec3::new(0.3, 0.9, 0.3),
            },
            EdgeGuard { enabled: false },
            Visibility::default(),
        ))
        .with_child((
            PlayerFpsCamera,
            Camera3d::default(),
            Transform::from_xyz(0.0, EYE_HEIGHT, 0.0), // Eye height relative to feet
        ));
}

fn update_player_camera(
    input_actions: Res<InputActions>,
    mut camera: Single<&mut Transform, With<PlayerFpsCamera>>,
    player: Single<(&Velocity, &EdgeGuard), With<PlayerBody>>,
    time: Res<Time>,
) {
    let mut camera_transform = camera.into_inner();

    let camera_sensitivity = Vec2::new(0.05, 0.05);

    if input_actions.look_delta.y != 0.0 {
        let delta_pitch = -input_actions.look_delta.y * camera_sensitivity.y;

        let (yaw, pitch, roll) = camera_transform.rotation.to_euler(EulerRot::YXZ);
        const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
        let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        camera_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }

    let (velocity, edge) = player.into_inner();

    let mut eye_height = EYE_HEIGHT;
    if input_actions.crouch {
        eye_height = EYE_HEIGHT / 2.0;
    }

    camera_transform.translation = Vec3::new(0.0, eye_height, 0.0)

    /*let vel = Vec2::new(player_velocity.0.x, player_velocity.0.z).length() / WALK_SPEED;
    let bob = (time.elapsed_secs() * 4.0 * vel).sin() * 0.1;
    camera_transform.translation = Vec3::new(0.0, EYE_HEIGHT + bob, 0.0)*/
}

fn update_player_movement(
    input_actions: Res<InputActions>,
    mut player: Single<
        (
            &mut Transform,
            &mut Velocity,
            &mut GoalVelocity,
            &Grounded,
            &mut EdgeGuard,
        ),
        With<PlayerBody>,
    >,
    mut exit: MessageWriter<AppExit>,
    world: Res<VoxelWorld>,
) {
    let (
        mut player_transform,
        mut player_velocity,
        mut player_goal_velocity,
        grounded,
        mut edge_guard,
    ) = player.into_inner();

    let camera_sensitivity = Vec2::new(0.05, 0.05);

    if input_actions.look_delta.x != 0.0 {
        let delta_yaw = -input_actions.look_delta.x * camera_sensitivity.x;

        let (yaw, pitch, roll) = player_transform.rotation.to_euler(EulerRot::YXZ);
        let yaw = yaw + delta_yaw;
        player_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }

    let forward = player_transform.forward();
    let right = player_transform.right();

    player_goal_velocity.0 = (forward * input_actions.movement_axis.y * WALK_SPEED)
        + (right * input_actions.movement_axis.x * WALK_SPEED);

    if grounded.0 && input_actions.jump {
        player_velocity.0.y = 5.0
    }

    if input_actions.quit {
        exit.write(AppExit::Success);
    }

    edge_guard.enabled = input_actions.crouch;

    if player_transform.translation.y < -100.0 {
        let spawn_height = world.height_at(5, 5) + 1;
        player_transform.translation = Vec3::new(5.0, spawn_height as f32, 5.0);
    }
}
