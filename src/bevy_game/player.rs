use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

use crate::bevy_game::input::InputActions;

#[derive(Component)]
pub struct PlayerFpsCamera;

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update_player_movement);
    }
}

fn update_player_movement(
    input_actions: Res<InputActions>,
     mut query: Query<&mut Transform, With<PlayerFpsCamera>>,
     time: Res<Time>,
     mut exit: MessageWriter<AppExit>,
) {

    let camera_sensitivity =Vec2::new(0.05, 0.05);

    if input_actions.look_delta != Vec2::ZERO {
        let delta_yaw = -input_actions.look_delta.x * camera_sensitivity.x;
        let delta_pitch = -input_actions.look_delta.y * camera_sensitivity.y;

        for mut transform in &mut query {
            let (yaw, pitch, roll) = transform.rotation.to_euler(EulerRot::YXZ);
            let yaw = yaw + delta_yaw;
            const PITCH_LIMIT: f32 = FRAC_PI_2 - 0.01;
            let pitch = (pitch + delta_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);
            transform.rotation = Quat::from_euler(EulerRot::YXZ, yaw, pitch, roll);
        }
    }
    
    const SPEED:f32 = 2.0;

    for mut transform in &mut query {
        let forward = transform.forward();
        let right = transform.right();
        transform.translation += forward * input_actions.movement_axis.y * time.delta_secs() * SPEED;
        transform.translation += right * input_actions.movement_axis.x * time.delta_secs() * SPEED;
    }

    if input_actions.quit {
        exit.write(AppExit::Success);
    }
}