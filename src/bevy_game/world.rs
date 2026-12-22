use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::AsyncComputeTaskPool,
};

use crossbeam_channel::{Receiver, Sender};

use crate::{
    bevy_game::{
        input::InputActions,
        mesh::generate_mesh_for_cell,
        physics::Grounded,
        player::{PlayerBody, PlayerFpsCamera},
        raycast::VoxelHit,
    },
    core::{
        column::{CELL_COUNT, CELL_DIM, Cell, Voxel},
        coords::{CellCoord, WorldVoxelCoord},
        terrain::PerlinTerrainGenerator,
        world::CellsInRadiusSorted,
        world_generator::WorldGenerator,
    },
};

#[derive(Component)]
pub struct CustomUV;

#[derive(Component)]
struct DebugText;

#[derive(Component)]
struct LookatText;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(VoxelWorld::new(0));
        app.insert_resource(ActiveChunkMeshes::new());
        app.insert_resource(LoadingChunkMeshes::new());
        app.insert_resource(VoxelPlacementCooldown { in_seconds: 0.0 });
        app.insert_resource(DirtyCells::new());
        app.add_systems(Startup, (setup_channel, setup));
        app.add_systems(
            Update,
            (
                voxel_manipulation,
                load_meshes_in_player_radius,
                new_mesh_loaded,
                update_debug_text,
                commit_dirty_cells,
            ),
        );
    }
}

#[derive(Resource)]
pub struct VoxelPlacementCooldown {
    pub in_seconds: f32,
}

#[derive(Resource)]
pub struct VoxelWorld {
    pub world: crate::core::world::World,
}

impl VoxelWorld {
    pub fn new(seed: u32) -> Self {
        let world_generator = WorldGenerator::new(0);
        Self {
            world: crate::core::world::World::generate_from(&world_generator),
        }
    }

    fn get_cell(&self, coord: CellCoord) -> Option<&Cell> {
        self.world.get_cell(coord)
    }

    pub fn get_voxel(&self, coord: WorldVoxelCoord) -> Option<Voxel> {
        self.world.get_voxel(coord)
    }

    fn set_voxel(&mut self, coord: WorldVoxelCoord, voxel: Voxel) {
        self.world.set_voxel(coord, voxel);
    }

    pub fn ray_cast(&self, ray_origin: Vec3, ray_dir: Vec3, max_dist: f32) -> Option<VoxelHit> {
        crate::bevy_game::raycast::raycast_voxels(&self.world, ray_origin, ray_dir, max_dist)
    }

    pub fn is_empty(&self, coord: WorldVoxelCoord) -> bool {
        if let Some(voxel) = self.get_voxel(coord) {
            voxel.is_empty()
        } else {
            true // Treat out of bounds as empty for simplicity
        }
    }

    pub fn height_at(&self, x: i32, z: i32) -> i32 {
        for y in (0..CELL_COUNT * CELL_DIM).rev() {
            let coord = WorldVoxelCoord::new(x, y as i32, z);
            if let Some(voxel) = self.get_voxel(coord) {
                if !voxel.is_empty() {
                    return y as i32;
                }
            }
        }
        0
    }
}

#[derive(Resource)]
pub struct ActiveChunkMeshes {
    pub by_coord: HashMap<CellCoord, Entity>,
}

impl ActiveChunkMeshes {
    pub fn new() -> Self {
        Self {
            by_coord: HashMap::new(),
        }
    }

    fn is_active(&self, coord: CellCoord) -> bool {
        self.by_coord.contains_key(&coord)
    }
}

#[derive(Resource)]
pub struct DirtyCells {
    pub by_coord: HashSet<CellCoord>,
}

impl DirtyCells {
    pub fn new() -> Self {
        Self {
            by_coord: HashSet::new(),
        }
    }
}

#[derive(Resource)]
pub struct LoadingChunkMeshes {
    pub by_coord: HashSet<CellCoord>,
}

impl LoadingChunkMeshes {
    pub fn new() -> Self {
        Self {
            by_coord: HashSet::new(),
        }
    }
}

#[derive(Resource)]
pub struct MeshChannel {
    pub sender: Sender<(Option<Mesh>, CellCoord)>,
    pub receiver: Receiver<(Option<Mesh>, CellCoord)>,
}

fn setup(mut commands: Commands) {
    let text_font = TextFont::default();

    commands.spawn((
        Text::default(),
        text_font.clone(),
        Node {
            position_type: PositionType::Absolute,
            top: px(150),
            left: px(12),
            ..default()
        },
        DebugText,
    ));

    commands.spawn((
        Text::default(),
        text_font,
        Node {
            position_type: PositionType::Absolute,
            top: px(24),
            left: px(12),
            ..default()
        },
        LookatText,
    ));
}

fn setup_channel(mut commands: Commands) {
    let (sender, receiver) = crossbeam_channel::unbounded();

    commands.insert_resource(MeshChannel { sender, receiver })
}

fn new_mesh_loaded(
    mut commands: Commands,
    channel: Res<MeshChannel>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut active_meshes: ResMut<ActiveChunkMeshes>,
    asset_server: Res<AssetServer>,
) {
    for (maybe_mesh, cell_coord) in channel.receiver.try_iter().take(3) {
        if let Some(mesh) = maybe_mesh {
            let custom_texture_handle: Handle<Image> =
                asset_server.load("textures/array_texture.png");
            let mesh_handle = meshes.add(mesh);

            let entity = commands
                .spawn((
                    Mesh3d(mesh_handle),
                    MeshMaterial3d(materials.add(StandardMaterial {
                        base_color_texture: Some(custom_texture_handle),
                        ..default()
                    })),
                    CustomUV,
                ))
                .id();

            if let Some(old_entity) = active_meshes.by_coord.remove(&cell_coord) {
                commands.entity(old_entity).try_despawn();
            }
            active_meshes.by_coord.insert(cell_coord, entity);
        } else {
            println!("Mesh for {} contained no vertices", cell_coord);
        }
    }
}

fn load_meshes_in_player_radius(
    transform: Single<&GlobalTransform, With<PlayerFpsCamera>>,
    active_meshes: Res<ActiveChunkMeshes>,
    mut loading_chunk_meshes: ResMut<LoadingChunkMeshes>,
    channel: Res<MeshChannel>,
    world: Res<VoxelWorld>,
) {
    let pool = AsyncComputeTaskPool::get();
    let transform: &GlobalTransform = transform.into_inner();
    let world_coordinate = WorldVoxelCoord::from(transform.translation());

    const RADIUS: i32 = 10;

    for cell_coord in CellsInRadiusSorted::new(&world.world, transform.translation(), RADIUS) {
        if !loading_chunk_meshes.by_coord.contains(&cell_coord)
            && !active_meshes.is_active(cell_coord)
        {
            if let Some(cell) = world.get_cell(cell_coord) {
                let sender = channel.sender.clone();
                loading_chunk_meshes.by_coord.insert(cell_coord);

                if !cell.is_empty() {
                    let cell = cell.clone();
                    println!("Loading mesh for cell {}", cell_coord);
                    // TODO: For now I am cloning the Cell data, resulting in heap allocations. This can be avoided.
                    pool.spawn(async move {
                        let _ = sender.send((create_cell_mesh(cell, cell_coord), cell_coord));
                    })
                    .detach();
                }
            }
        }
    }

    /*let player_cell_coord = world_coordinate.cell_coord();
    let player_column_coord = player_cell_coord.column_coord();
    for z in -RADIUS..=RADIUS {
        for x in -RADIUS..=RADIUS {
            let column_coord = player_column_coord.offset(IVec2::new(x, z));
            for y in 0..CELL_COUNT {
                let cell_coord = CellCoord::new(column_coord, y);

                if !loading_chunk_meshes.by_coord.contains(&cell_coord)
                    && !active_meshes.is_active(cell_coord)
                {
                    loading_chunk_meshes.by_coord.insert(cell_coord);

                    let sender = channel.sender.clone();

                    if let Some(cell) = world.get_cell(cell_coord) {
                        if !cell.is_empty() {
                            let cell = cell.clone();
                            println!("Loading mesh for cell {}", cell_coord);
                            // TODO: For now I am cloning the Cell data, resulting in heap allocations. This can be avoided.
                            pool.spawn(async move {
                                let _ =
                                    sender.send((create_cell_mesh(cell, cell_coord), cell_coord));
                            })
                            .detach();
                        }
                    }
                }
            }
        }
    }*/
}

fn create_cell_mesh(cell: Cell, cell_coord: CellCoord) -> Option<Mesh> {
    let column_coord = cell_coord.column_coord();
    let offset = Vec3::new(
        column_coord.0.x as f32 * 16.0,
        cell_coord.index() as f32 * 16.0,
        column_coord.0.y as f32 * 16.0,
    );
    let mut mesh = generate_mesh_for_cell(&cell);

    mesh.map(|mut x| {
        x.translate_by(offset);
        x
    })
}

fn update_debug_text(
    cam_transform: Single<&GlobalTransform, With<PlayerFpsCamera>>,
    player: Single<&Grounded, With<PlayerBody>>,
    mut pos_text: Single<&mut Text, With<DebugText>>,
    world: Res<VoxelWorld>,
) {
    let mut debug_text = format!(
        "Pos: X: {:.2}, Y: {:.2}, Z: {:.2}\nDir:X: {:.2}, Y: {:.2}, Z: {:.2}\nGrounded: {}",
        cam_transform.translation().x,
        cam_transform.translation().y,
        cam_transform.translation().z,
        cam_transform.forward().x,
        cam_transform.forward().y,
        cam_transform.forward().z,
        player.0
    );

    if let Some(res) = world.ray_cast(
        cam_transform.translation(),
        cam_transform.forward().as_vec3(),
        10.0,
    ) {
        debug_text += &format!(
            "\nLooking at {} (X: {:.2}, Y: {:.2}, Z: {:.2})",
            res.voxel, res.voxel_pos.x, res.voxel_pos.y, res.voxel_pos.z
        );
    }

    pos_text.0 = debug_text;
}

fn voxel_manipulation(
    transform: Single<&GlobalTransform, With<PlayerFpsCamera>>,
    mut world: ResMut<VoxelWorld>,
    input_actions: Res<InputActions>,
    mut dirty_cells: ResMut<DirtyCells>,
    mut cooldown: ResMut<VoxelPlacementCooldown>,
    time: Res<Time>,
) {
    if cooldown.in_seconds > 0.0 {
        cooldown.in_seconds -= time.delta_secs();
        return;
    }

    if input_actions.place_block {
        if let Some(res) =
            world.ray_cast(transform.translation(), transform.forward().as_vec3(), 10.0)
        {
            let block_coord = if input_actions.special {
                let block_coord = WorldVoxelCoord::from(res.voxel_pos.as_vec3());
                world.set_voxel(block_coord, Voxel::EMPTY);

                block_coord
            } else {
                let block_coord = WorldVoxelCoord::from((res.voxel_pos + res.normal).as_vec3());
                world.set_voxel(block_coord, Voxel::new(1));

                block_coord
            };

            let cell_coord = block_coord.cell_coord();
            dirty_cells.by_coord.insert(cell_coord);

            if block_coord.0.x == 0 {
                dirty_cells
                    .by_coord
                    .insert(cell_coord.offset(IVec3::new(-1, 0, 0)));
            } else if block_coord.0.x == CELL_DIM as i32 {
                dirty_cells
                    .by_coord
                    .insert(cell_coord.offset(IVec3::new(1, 0, 0)));
            }

            if block_coord.0.y == 0 {
                dirty_cells
                    .by_coord
                    .insert(cell_coord.offset(IVec3::new(0, -1, 0)));
            } else if block_coord.0.y == CELL_DIM as i32 {
                dirty_cells
                    .by_coord
                    .insert(cell_coord.offset(IVec3::new(0, 1, 0)));
            }

            if block_coord.0.z == 0 {
                dirty_cells
                    .by_coord
                    .insert(cell_coord.offset(IVec3::new(0, 0, -1)));
            } else if block_coord.0.z == CELL_DIM as i32 {
                dirty_cells
                    .by_coord
                    .insert(cell_coord.offset(IVec3::new(0, 0, 1)));
            }

            cooldown.in_seconds = 0.5;
        }
    }
}

fn commit_dirty_cells(
    mut dirty_cells: ResMut<DirtyCells>,
    channel: Res<MeshChannel>,
    world: Res<VoxelWorld>,
) {
    let pool = AsyncComputeTaskPool::get();

    for cell_coord in dirty_cells.by_coord.drain() {
        // TODO: For now I am cloning the Cell data, resulting in heap allocations. This can be avoided.
        let sender = channel.sender.clone();
        if let Some(cell) = world.get_cell(cell_coord) {
            let cell = cell.clone();
            pool.spawn(async move {
                let _ = sender.send((create_cell_mesh(cell, cell_coord), cell_coord));
            })
            .detach();
        }
    }
}
