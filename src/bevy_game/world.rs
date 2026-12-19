use bevy::{
    asset::RenderAssetUsages, mesh::{Indices, PrimitiveTopology}, platform::collections::{HashMap, HashSet}, prelude::*, tasks::AsyncComputeTaskPool,
};

use crossbeam_channel::{Sender, Receiver};

use crate::{bevy_game::{mesh::generate_mesh_for_cell, player::PlayerFpsCamera, raycast::VoxelHit}, core::{column::{Cell, Voxel}, coords::{CellCoord, WorldVoxelCoord}}};

#[derive(Component)]
pub struct CustomUV;

#[derive(Component)]
struct DebugText;

#[derive(Component)]
struct LookatText;

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(VoxelWorld::empty());
        app.insert_resource(ActiveChunkMeshes::new());
        app.insert_resource(LoadingChunkMeshes::new());
        app.add_systems(Startup, (setup_channel, setup));
        app.add_systems(Update, (load_chunk_meshes, new_mesh_loaded, update_debug_text));
    }
}

#[derive(Resource)]
pub struct VoxelWorld {
    pub world: crate::core::world::World,
}

impl VoxelWorld {
    fn get_cell(&self, coord: CellCoord) -> &Cell {
        self.world.get_cell(coord)
    }

    pub fn ray_cast(&self, ray_origin: Vec3, ray_dir: Vec3, max_dist: f32) -> Option<(Voxel, WorldVoxelCoord)> {
        self.world.ray_cast(ray_origin, ray_dir, max_dist)
    }

    pub fn ray_cast2(&self, ray_origin: Vec3, ray_dir: Vec3, max_dist: f32) -> Option<VoxelHit> {
        crate::bevy_game::raycast::raycast_voxels(&self.world, ray_origin, ray_dir, max_dist)
    }
}

#[derive(Resource)]
pub struct ActiveChunkMeshes {
    pub by_coord: HashMap<CellCoord, Entity>,
}

impl ActiveChunkMeshes {
    pub fn new() -> Self {
        Self { by_coord: HashMap::new() }
    }

    fn is_active(&self, coord: CellCoord) -> bool {
        self.by_coord.contains_key(&coord)
    }
}

#[derive(Resource)]
pub struct LoadingChunkMeshes {
    pub by_coord: HashSet<CellCoord>,
}

impl LoadingChunkMeshes {
    pub fn new() -> Self { Self { by_coord: HashSet::new() }}
}

#[derive(Resource)]
pub struct MeshChannel {
    pub sender: Sender<(Mesh, CellCoord)>,
    pub receiver: Receiver<(Mesh, CellCoord)>,
}


impl VoxelWorld {
    pub fn empty() -> Self {
        Self {
            world: crate::core::world::World::empty(),
        }
    }
}

fn setup(mut commands: Commands) {
    let text_font = TextFont::default();

    commands.spawn((
        Text::default(),
        text_font.clone(),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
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
    asset_server: Res<AssetServer>) {
    for (mesh, cell_coord) in channel.receiver.try_iter() {
    
        let custom_texture_handle: Handle<Image> = asset_server.load("textures/array_texture.png");
        let mesh_handle = meshes.add(mesh);
        let entity = commands.spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(custom_texture_handle),
                ..default()
            })),
            CustomUV,
        )).id();

        /*MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(custom_texture_handle),
                ..default()
            })), */

        println!("Another mesh loaded!");
        active_meshes.by_coord.insert(cell_coord, entity);
    }
}

fn load_chunk_meshes(
    transform: Single<&Transform, With<PlayerFpsCamera>>,
    active_meshes: Res<ActiveChunkMeshes>,
    mut loading_chunk_meshes: ResMut<LoadingChunkMeshes>,
    channel: Res<MeshChannel>,
    world: Res<VoxelWorld>,
) {
    let transform: &Transform = transform.into_inner();
    let world_coordinate = WorldVoxelCoord::from(transform.translation);

    let cell_coord = world_coordinate.cell_coord();

    if  !loading_chunk_meshes.by_coord.contains(&cell_coord) && 
        !active_meshes.is_active(cell_coord) {

        loading_chunk_meshes.by_coord.insert(cell_coord);

        let pool = AsyncComputeTaskPool::get();

        let sender = channel.sender.clone();
        let cell = world.get_cell(cell_coord).clone();

        // TODO: For now I am cloning the Cell data, resulting in heap allocations. This can be avoided.
        pool.spawn(async move {
            let _ = sender.send((create_cell_mesh(cell, cell_coord), cell_coord));
        }).detach();

    }
    
}

fn create_cell_mesh(cell: Cell, cell_coord: CellCoord) -> Mesh {
    let column_coord = cell_coord.column_coord();
    let offset = Vec3::new(column_coord.0.x as f32 * 16.0, cell_coord.index() as f32 * 16.0, column_coord.0.y as f32 * 16.0);
    let mut mesh = generate_mesh_for_cell(&cell);
    mesh.translate_by(offset);

    mesh
}

fn update_debug_text(
    transform: Single<&Transform, With<PlayerFpsCamera>>,
    mut pos_text: Single<&mut Text, With<DebugText>>,
    //mut lookat_text: Single<&mut Text, With<LookatText>>,
    world: Res<VoxelWorld>,
) {
    let mut debug_text = format!("Pos: X: {:.2}, Y: {:.2}, Z: {:.2}\nDir:X: {:.2}, Y: {:.2}, Z: {:.2} ",
        transform.translation.x, transform.translation.y, transform.translation.z,
        transform.forward().x, transform.forward().y, transform.forward().z);

    if let Some(res) = world.ray_cast2(transform.translation, transform.forward().as_vec3(), 10.0) {
        debug_text += &format!("\nLooking at {} (X: {:.2}, Y: {:.2}, Z: {:.2})", res.voxel, res.voxel_pos.x, res.voxel_pos.y, res.voxel_pos.z);
    }
    
    pos_text.0 = debug_text;
    
}