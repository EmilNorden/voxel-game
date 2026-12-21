use bevy::{
    input::mouse::AccumulatedMouseMotion,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

#[derive(Default, Resource)]
pub struct InputActions {
    pub place_block: bool,
    pub look_delta: Vec2,
    pub movement_axis: Vec2,
    pub special: bool,
    pub crouch: bool,
    pub jump: bool,
    pub quit: bool,
}

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(InputActions::default())
            .add_systems(Startup, grab_cursor)
            .add_systems(Update, (handle_mouse_input, handle_keyboard_input));
    }
}

fn grab_cursor(mut cursor_options: Single<&mut CursorOptions>) {
    cursor_options.visible = false;
    cursor_options.grab_mode = CursorGrabMode::Locked;
}

fn handle_mouse_input(
    mouse_input: Res<AccumulatedMouseMotion>,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    mut input_actions: ResMut<InputActions>,
) {
    let delta = mouse_input.delta;

    input_actions.look_delta = delta; // TODO: Multiply by mouse sensitivity
    input_actions.place_block = mouse_button_input.pressed(MouseButton::Left);
}

fn handle_keyboard_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut input_actions: ResMut<InputActions>,
) {
    let mut movement_axis = Vec2::ZERO;
    if keyboard_input.pressed(KeyCode::KeyW) {
        movement_axis += Vec2::new(0.0, 1.0);
    } else if keyboard_input.pressed(KeyCode::KeyS) {
        movement_axis += Vec2::new(0.0, -1.0);
    }

    if keyboard_input.pressed(KeyCode::KeyA) {
        movement_axis += Vec2::new(-1.0, 0.0);
    } else if keyboard_input.pressed(KeyCode::KeyD) {
        movement_axis += Vec2::new(1.0, 0.0);
    }

    input_actions.movement_axis = movement_axis;
    input_actions.jump = keyboard_input.pressed(KeyCode::Space);
    input_actions.special = keyboard_input.pressed(KeyCode::KeyE);
    input_actions.crouch = keyboard_input.pressed(KeyCode::ShiftLeft);
    input_actions.quit = keyboard_input.pressed(KeyCode::Escape);
}
