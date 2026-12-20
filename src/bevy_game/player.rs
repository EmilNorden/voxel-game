use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::bevy_game::{input::InputActions, physics::{AccumulatedForces, Collider, EdgeGuard, GoalVelocity, Grounded, Velocity}};

#[derive(Component)]
pub struct PlayerBody;

#[derive(Component)]
pub struct PlayerFpsCamera;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(Startup, spawn_player)
            .add_systems(Update, (update_player_camera, update_player_movement));
    }
}

fn spawn_player(mut commands: Commands) {
    commands.spawn((
        PlayerBody,
        Transform::from_xyz(5.0, 5.0, 5.0),
        Velocity(Vec3::ZERO),
        GoalVelocity(Vec3::ZERO),
        AccumulatedForces(Vec3::ZERO),
        Grounded(false),
        Collider { half_extents: Vec3::new(0.3, 0.9, 0.3) },
        EdgeGuard { enabled: false },
        Visibility::default(),
    )).with_child((
        PlayerFpsCamera,
        Camera3d::default(),
        Transform::from_xyz(0.0, 1.8, 0.0), // Eye height relative to feet
    ));
}

fn update_player_camera(
    input_actions: Res<InputActions>,
    mut camera: Single<&mut Transform, With<PlayerFpsCamera>>,
) {
    let mut camera_transform = camera.into_inner();

    let camera_sensitivity =Vec2::new(0.05, 0.05);

    if input_actions.look_delta.y != 0.0 {
        let delta_pitch = -input_actions.look_delta.y * camera_sensitivity.y;

        let (yaw, pitch, roll) = camera_transform.rotation.to_euler(EulerRot::YXZ);
        const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
        let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        camera_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }
}

fn update_player_movement(
    input_actions: Res<InputActions>,
    mut player: Single<(&mut Transform, &mut Velocity, &mut GoalVelocity, &Grounded), With<PlayerBody>>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
) {
    let (mut player_transform, mut player_velocity, mut player_goal_velocity, grounded) = player.into_inner();

    let camera_sensitivity =Vec2::new(0.05, 0.05);

    if input_actions.look_delta.x != 0.0 {
        let delta_yaw = -input_actions.look_delta.x * camera_sensitivity.x;

        let (yaw, pitch, roll) = player_transform.rotation.to_euler(EulerRot::YXZ);
        let yaw = yaw + delta_yaw;
        player_transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
    }

    const SPEED:f32 = 3.0;

    let forward = player_transform.forward();
    let right = player_transform.right();

    player_goal_velocity.0 = (forward * input_actions.movement_axis.y * SPEED) + 
                                (right * input_actions.movement_axis.x * SPEED);

    if grounded.0 && input_actions.jump {
        player_velocity.0.y = 5.0
    }

    if input_actions.quit {
        exit.write(AppExit::Success);
    }
}