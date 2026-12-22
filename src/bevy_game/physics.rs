use bevy::prelude::*;

use crate::{bevy_game::world::VoxelWorld, core::coords::WorldVoxelCoord};

#[derive(Component, Default)]
pub struct Velocity(pub Vec3);

#[derive(Component, Default)]
pub struct GoalVelocity(pub Vec3);

#[derive(Component, Default)]
pub struct AccumulatedForces(pub Vec3); // cleared every fixed tick

#[derive(Component, Default)]
pub struct Grounded(pub bool);

#[derive(Component, Clone, Copy)]
pub struct Collider {
    pub half_extents: Vec3, // e.g. Vec3::new(0.3, 0.9, 0.3)
}

#[derive(Component, Default)]
pub struct EdgeGuard {
    pub enabled: bool, // toggle e.g. when sneaking/crouching
}

#[derive(Resource)]
struct PhysicsState {
    elapsed_time_secs: f32,
}

impl PhysicsState {
    pub fn new() -> Self {
        Self {
            elapsed_time_secs: 0.0,
        }
    }
}

pub struct PhysicsPlugin;

impl Plugin for PhysicsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PhysicsState::new()).add_systems(
            Update,
            (
                clear_accumulated_forces,
                interpolate_velocities,
                apply_gravity,
                run_physics,
            ),
        );
    }
}

fn clear_accumulated_forces(mut entities: Query<&mut AccumulatedForces>) {
    for mut accum in &mut entities {
        accum.0 = Vec3::ZERO;
    }
}

fn interpolate_velocities(
    mut entities: Query<(&mut Velocity, &GoalVelocity, &Grounded)>,
    time: Res<Time>,
) {
    let secs = time.delta_secs();
    let ground_rate = 14.0; // higher = snappier stop/start
    let air_rate = 3.0;

    for (mut velocity, goal_velocity, grounded) in &mut entities {
        let rate = if grounded.0 { ground_rate } else { air_rate };
        let t = 1.0 - (-rate * secs).exp();

        let current_xz = Vec2::new(velocity.0.x, velocity.0.z);
        let goal_xz = Vec2::new(goal_velocity.0.x, goal_velocity.0.z);

        let current_x = velocity.0.x;
        let goal_x = goal_velocity.0.x;

        let current_z = velocity.0.z;
        let goal_z = goal_velocity.0.z;

        let next_x = if current_x > goal_x && goal_x > 0.0 {
            current_x
        } else {
            current_x.lerp(goal_x, t)
        };

        let next_z = if current_z > goal_z && goal_z > 0.0 {
            current_z
        } else {
            current_z.lerp(goal_z, t)
        };

        velocity.0.x = next_x;
        velocity.0.z = next_z;

        /*let next_xz = if current_xz.length() > goal_xz.length()
            && goal_xz.length_squared() > 0.0
            && current_xz.normalize().dot(goal_xz.normalize()) > 0.8
        {
            current_xz
        } else {
            current_xz.lerp(goal_xz, t)
        };

        velocity.0.x = next_xz.x;
        velocity.0.z = next_xz.y;*/
    }
}

fn apply_gravity(mut entities: Query<(&mut Velocity, &Grounded)>, time: Res<Time>) {
    let secs = time.delta_secs();

    for (mut velocity, grounded) in &mut entities {
        if !grounded.0 {
            velocity.0.y -= 9.81 * secs;
        }
    }
}

fn run_physics(
    mut state: ResMut<PhysicsState>,
    mut physics_entities: Query<(
        &mut Transform,
        &mut Velocity,
        &mut Grounded,
        &Collider,
        Option<&EdgeGuard>,
    )>,
    time: Res<Time>,
    world: Res<VoxelWorld>,
) {
    let mut elapsed = state.elapsed_time_secs + time.delta_secs();

    const STEP_SIZE: f32 = 1.0 / 120.0;
    while elapsed >= STEP_SIZE {
        step_physics(STEP_SIZE, &mut physics_entities, &world);
        elapsed -= STEP_SIZE;
    }

    state.elapsed_time_secs = elapsed;
}

fn step_physics(
    timestep: f32,
    mut physics_entities: &mut Query<(
        &mut Transform,
        &mut Velocity,
        &mut Grounded,
        &Collider,
        Option<&EdgeGuard>,
    )>,
    world: &Res<VoxelWorld>,
) {
    for (mut transform, mut velocity, mut grounded, collider, edge_guard) in physics_entities {
        let hx = collider.half_extents.x;
        let hz = collider.half_extents.z;
        let height = collider.half_extents.y * 2.0;

        let guard_edges =
            grounded.0 && velocity.0.y <= 0.0 && edge_guard.is_some_and(|g| g.enabled);

        // X
        let dx = velocity.0.x * timestep;
        if dx != 0.0 {
            let blocked_by_edge = guard_edges
                && has_support(&world, transform.translation, hx, hz)
                && !has_support(
                    &world,
                    transform.translation + Vec3::new(dx, 0.0, 0.0),
                    hx,
                    hz,
                );

            if blocked_by_edge {
                velocity.0.x = 0.0;
            } else {
                transform.translation.x += dx;
                resolve_x(
                    &world,
                    &mut transform.translation,
                    &mut velocity.0.x,
                    hx,
                    hz,
                    height,
                );
            }
        }

        let dz = velocity.0.z * timestep;
        if dz != 0.0 {
            let blocked_by_edge = guard_edges
                && has_support(&world, transform.translation, hx, hz)
                && !has_support(
                    &world,
                    transform.translation + Vec3::new(0.0, 0.0, dz),
                    hx,
                    hz,
                );

            if blocked_by_edge {
                velocity.0.z = 0.0;
            } else {
                transform.translation.z += dz;
                resolve_z(
                    &world,
                    &mut transform.translation,
                    &mut velocity.0.z,
                    hx,
                    hz,
                    height,
                );
            }
        }

        let prev_vy = velocity.0.y;
        transform.translation.y += velocity.0.y * timestep;
        grounded.0 = resolve_y(
            &world,
            &mut transform.translation,
            &mut velocity.0.y,
            prev_vy,
            hx,
            hz,
            height,
        );

        /*let world_coord = WorldVoxelCoord::from(transform.translation);
        if !world.get_voxel(world_coord).is_empty() {
            let y_delta = transform.translation.y.fract();
            let x_delta = transform.translation.x.fract();
            println!("Collision! {}, {}", x_delta, y_delta);
            // Prioritise pushing player UP in case they are standing on the very edge of a voxel
            if y_delta > 0.5 && world.get_voxel(world_coord.offset(IVec3::new(0, 1, 0))).is_empty() {
                // TODO: Should we check more voxels above or only 1?
                // TODO: I should replace the empty check with a function call like "can player stand here?" and use it for all cases
                transform.translation.y = (world_coord.0.y+1) as f32;
                grounded.0 = true;
                velocity.0.y = 0.0;
            }
            else if x_delta < 0.5 && world.get_voxel(world_coord.offset(IVec3::new(-1, 0, 0))).is_empty() {
                transform.translation.x = (world_coord.0.x as f32) - 0.05f32;

            }
        }
        else {
            grounded.0 = false;
        }*/
    }
}

fn aabb_voxels(min: Vec3, max: Vec3) -> impl Iterator<Item = IVec3> {
    let min_i = min.floor().as_ivec3();
    let max_i = (max - Vec3::splat(1e-4)).floor().as_ivec3();
    (min_i.x..=max_i.x).flat_map(move |x| {
        (min_i.y..=max_i.y).flat_map(move |y| (min_i.z..=max_i.z).map(move |z| IVec3::new(x, y, z)))
    })
}

fn has_support(world: &VoxelWorld, feet: Vec3, hx: f32, hz: f32) -> bool {
    let min_x = (feet.x - hx).floor() as i32;
    let max_x = (feet.x + hx - 1e-4).floor() as i32;
    let min_z = (feet.z - hz).floor() as i32;
    let max_z = (feet.z + hz - 1e-4).floor() as i32;
    let y = (feet.y - 1e-4).floor() as i32;

    for x in min_x..=max_x {
        for z in min_z..=max_z {
            if !world.is_empty(WorldVoxelCoord::new(x, y, z)) {
                return true;
            }
        }
    }
    false
}

fn resolve_x(world: &VoxelWorld, pos: &mut Vec3, vel_x: &mut f32, hx: f32, hz: f32, height: f32) {
    let min = Vec3::new(pos.x - hx, pos.y, pos.z - hz);
    let max = Vec3::new(pos.x + hx, pos.y + height, pos.z + hz);

    for c in aabb_voxels(min, max) {
        if !world.is_empty(WorldVoxelCoord::from(c)) {
            if *vel_x > 0.0 {
                pos.x = c.x as f32 - hx;
            } else if *vel_x < 0.0 {
                pos.x = (c.x + 1) as f32 + hx;
            }
            *vel_x = 0.0;
            break;
        }
    }
}

fn resolve_z(world: &VoxelWorld, pos: &mut Vec3, vel_z: &mut f32, hx: f32, hz: f32, height: f32) {
    let min = Vec3::new(pos.x - hx, pos.y, pos.z - hz);
    let max = Vec3::new(pos.x + hx, pos.y + height, pos.z + hz);

    for c in aabb_voxels(min, max) {
        if !world.is_empty(WorldVoxelCoord::from(c)) {
            if *vel_z > 0.0 {
                pos.z = c.z as f32 - hz;
            } else if *vel_z < 0.0 {
                pos.z = (c.z + 1) as f32 + hz;
            }
            *vel_z = 0.0;
            break;
        }
    }
}

fn resolve_y(
    world: &VoxelWorld,
    pos: &mut Vec3,
    vel_y: &mut f32,
    prev_vy: f32,
    hx: f32,
    hz: f32,
    height: f32,
) -> bool {
    let min = Vec3::new(pos.x - hx, pos.y, pos.z - hz);
    let max = Vec3::new(pos.x + hx, pos.y + height, pos.z + hz);

    let mut hit_floor = false;

    for c in aabb_voxels(min, max) {
        if !world.is_empty(WorldVoxelCoord::from(c)) {
            if prev_vy < 0.0 {
                pos.y = (c.y + 1) as f32;
                hit_floor = true;
            } else if prev_vy > 0.0 {
                pos.y = c.y as f32 - height;
            }
            *vel_y = 0.0;
            break;
        }
    }

    //grounded

    // Resting contact check: if we're not rising, probe just below feet
    // (reuses the same footprint idea as your edge-guard support check)
    let supported = hit_floor || (*vel_y <= 0.0 && has_support_eps(world, *pos, hx, hz, 1e-3));

    supported
}

fn has_support_eps(world: &VoxelWorld, feet: Vec3, hx: f32, hz: f32, eps: f32) -> bool {
    let min_x = (feet.x - hx).floor() as i32;
    let max_x = (feet.x + hx - 1e-4).floor() as i32;
    let min_z = (feet.z - hz).floor() as i32;
    let max_z = (feet.z + hz - 1e-4).floor() as i32;
    let y = (feet.y - eps).floor() as i32;

    for x in min_x..=max_x {
        for z in min_z..=max_z {
            if !world.is_empty(WorldVoxelCoord::from(IVec3::new(x, y, z))) {
                return true;
            }
        }
    }
    false
}
