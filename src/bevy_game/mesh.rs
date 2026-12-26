use bevy::{
    asset::{Asset, Handle, RenderAssetUsages},
    image::Image,
    material::{descriptor::RenderPipelineDescriptor, specialize::SpecializedMeshPipelineError},
    mesh::{
        Indices, Mesh, MeshVertexAttribute, MeshVertexBufferLayoutRef, PrimitiveTopology,
        VertexFormat,
    },
    pbr::{
        ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
        StandardMaterial,
    },
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::{
    bevy_game::world::TextureArrayBundle,
    core::{
        column::{CELL_DIM, Cell},
        coords::LocalVoxelCoord,
    },
};

fn is_voxel_opaque(cell: &Cell, x: i32, y: i32, z: i32) -> bool {
    if x == -1
        || y == -1
        || z == -1
        || x == CELL_DIM as i32
        || y == CELL_DIM as i32
        || z == CELL_DIM as i32
    {
        // TODO: Handle all adjacent cell voxels are non-opaque for now. I need access to those voxels in here to do the correct solution
        return false;
    }
    let voxel = cell.get_voxel(LocalVoxelCoord::new(x, y, z));
    voxel.is_opaque()
}

pub fn generate_mesh_for_cell(cell: &Cell, block_textures: &TextureArrayBundle) -> Option<Mesh> {
    let mut vertices = Vec::new();
    let mut uvs = Vec::new();
    let mut normals = Vec::new();
    let mut indices = Vec::new();
    let mut layers = Vec::new();
    for y in 0..CELL_DIM as i32 {
        for z in 0..CELL_DIM as i32 {
            for x in 0..CELL_DIM as i32 {
                let voxel = cell.get_voxel(LocalVoxelCoord::new(x, y, z));

                if !voxel.is_empty() {
                    // TOP FACE
                    if !is_voxel_opaque(cell, x, y + 1, z) {
                        let x = x as f32;
                        let y = y as f32;
                        let z = z as f32;
                        let vertex_count = vertices.len() as u32;
                        vertices.extend_from_slice(&[
                            [0.0 + x, 1.0 + y, 0.0 + z],
                            [1.0 + x, 1.0 + y, 0.0 + z],
                            [1.0 + x, 1.0 + y, 1.0 + z],
                            [0.0 + x, 1.0 + y, 1.0 + z],
                        ]);

                        uvs.extend_from_slice(&[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]);
                        layers.extend_from_slice(&[1i32, 1, 1, 1]);
                        //uvs.extend_from_slice(&[[0.0, 0.2], [0.0, 0.0], [1.0, 0.0], [1.0, 0.2]]);

                        normals.extend_from_slice(&[
                            [0.0, 1.0, 0.0],
                            [0.0, 1.0, 0.0],
                            [0.0, 1.0, 0.0],
                            [0.0, 1.0, 0.0],
                        ]);

                        indices.extend_from_slice(&[
                            vertex_count + 0,
                            vertex_count + 3,
                            vertex_count + 1,
                            vertex_count + 1,
                            vertex_count + 3,
                            vertex_count + 2,
                        ]);
                    }

                    // BOTTOM FACE
                    if !is_voxel_opaque(cell, x, y - 1, z) {
                        let x = x as f32;
                        let y = y as f32;
                        let z = z as f32;
                        let vertex_count = vertices.len() as u32;
                        vertices.extend_from_slice(&[
                            [0.0 + x, 0.0 + y, 0.0 + z],
                            [1.0 + x, 0.0 + y, 0.0 + z],
                            [1.0 + x, 0.0 + y, 1.0 + z],
                            [0.0 + x, 0.0 + y, 1.0 + z],
                        ]);

                        uvs.extend_from_slice(&[
                            [0.0, 0.45],
                            [0.0, 0.25],
                            [1.0, 0.25],
                            [1.0, 0.45],
                        ]);

                        layers.extend_from_slice(&[0, 0, 0, 0]);

                        normals.extend_from_slice(&[
                            [0.0, -1.0, 0.0],
                            [0.0, -1.0, 0.0],
                            [0.0, -1.0, 0.0],
                            [0.0, -1.0, 0.0],
                        ]);

                        indices.extend_from_slice(&[
                            vertex_count + 0,
                            vertex_count + 1,
                            vertex_count + 3,
                            vertex_count + 1,
                            vertex_count + 2,
                            vertex_count + 3,
                        ]);
                    }

                    // RIGHT FACE
                    if !is_voxel_opaque(cell, x + 1, y, z) {
                        let x = x as f32;
                        let y = y as f32;
                        let z = z as f32;
                        let vertex_count = vertices.len() as u32;
                        vertices.extend_from_slice(&[
                            [1.0 + x, 0.0 + y, 0.0 + z],
                            [1.0 + x, 0.0 + y, 1.0 + z],
                            [1.0 + x, 1.0 + y, 1.0 + z],
                            [1.0 + x, 1.0 + y, 0.0 + z],
                        ]);

                        uvs.extend_from_slice(&[[1.0, 0.45], [0.0, 0.45], [0.0, 0.2], [1.0, 0.2]]);
                        layers.extend_from_slice(&[0, 0, 0, 0]);

                        normals.extend_from_slice(&[
                            [1.0, 0.0, 0.0],
                            [1.0, 0.0, 0.0],
                            [1.0, 0.0, 0.0],
                            [1.0, 0.0, 0.0],
                        ]);

                        indices.extend_from_slice(&[
                            vertex_count + 0,
                            vertex_count + 3,
                            vertex_count + 1,
                            vertex_count + 1,
                            vertex_count + 3,
                            vertex_count + 2,
                        ]);
                    }

                    // LEFT FACE
                    if !is_voxel_opaque(cell, x - 1, y, z) {
                        let x = x as f32;
                        let y = y as f32;
                        let z = z as f32;
                        let vertex_count = vertices.len() as u32;
                        vertices.extend_from_slice(&[
                            [0.0 + x, 0.0 + y, 0.0 + z],
                            [0.0 + x, 0.0 + y, 1.0 + z],
                            [0.0 + x, 1.0 + y, 1.0 + z],
                            [0.0 + x, 1.0 + y, 0.0 + z],
                        ]);

                        uvs.extend_from_slice(&[[1.0, 0.45], [0.0, 0.45], [0.0, 0.2], [1.0, 0.2]]);
                        layers.extend_from_slice(&[0, 0, 0, 0]);

                        normals.extend_from_slice(&[
                            [-1.0, 0.0, 0.0],
                            [-1.0, 0.0, 0.0],
                            [-1.0, 0.0, 0.0],
                            [-1.0, 0.0, 0.0],
                        ]);

                        indices.extend_from_slice(&[
                            vertex_count + 0,
                            vertex_count + 1,
                            vertex_count + 3,
                            vertex_count + 1,
                            vertex_count + 2,
                            vertex_count + 3,
                        ]);
                    }

                    // BACK_FACE
                    if !is_voxel_opaque(cell, x, y, z + 1) {
                        let x = x as f32;
                        let y = y as f32;
                        let z = z as f32;
                        let vertex_count = vertices.len() as u32;
                        vertices.extend_from_slice(&[
                            [0.0 + x, 0.0 + y, 1.0 + z],
                            [0.0 + x, 1.0 + y, 1.0 + z],
                            [1.0 + x, 1.0 + y, 1.0 + z],
                            [1.0 + x, 0.0 + y, 1.0 + z],
                        ]);

                        uvs.extend_from_slice(&[[0.0, 0.45], [0.0, 0.2], [1.0, 0.2], [1.0, 0.45]]);
                        layers.extend_from_slice(&[0, 0, 0, 0]);

                        normals.extend_from_slice(&[
                            [0.0, 0.0, 1.0],
                            [0.0, 0.0, 1.0],
                            [0.0, 0.0, 1.0],
                            [0.0, 0.0, 1.0],
                        ]);

                        indices.extend_from_slice(&[
                            vertex_count + 0,
                            vertex_count + 3,
                            vertex_count + 1,
                            vertex_count + 1,
                            vertex_count + 3,
                            vertex_count + 2,
                        ]);
                    }

                    // FRONT FACE
                    if !is_voxel_opaque(cell, x, y, z - 1) {
                        let x = x as f32;
                        let y = y as f32;
                        let z = z as f32;
                        let vertex_count = vertices.len() as u32;
                        vertices.extend_from_slice(&[
                            [0.0 + x, 0.0 + y, 0.0 + z],
                            [0.0 + x, 1.0 + y, 0.0 + z],
                            [1.0 + x, 1.0 + y, 0.0 + z],
                            [1.0 + x, 0.0 + y, 0.0 + z],
                        ]);

                        uvs.extend_from_slice(&[[0.0, 0.45], [0.0, 0.2], [1.0, 0.2], [1.0, 0.45]]);
                        layers.extend_from_slice(&[0, 0, 0, 0]);

                        normals.extend_from_slice(&[
                            [0.0, 0.0, -1.0],
                            [0.0, 0.0, -1.0],
                            [0.0, 0.0, -1.0],
                            [0.0, 0.0, -1.0],
                        ]);

                        indices.extend_from_slice(&[
                            vertex_count + 0,
                            vertex_count + 1,
                            vertex_count + 3,
                            vertex_count + 1,
                            vertex_count + 2,
                            vertex_count + 3,
                        ]);
                    }
                }
            }
        }
    }

    if vertices.is_empty() {
        None
    } else {
        Some(
            Mesh::new(
                PrimitiveTopology::TriangleList,
                RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
            )
            .with_inserted_attribute(
                Mesh::ATTRIBUTE_POSITION,
                // Each array is an [x, y, z] coordinate in local space.
                // The camera coordinate space is right-handed x-right, y-up, z-back. This means "forward" is -Z.
                // Meshes always rotate around their local [0, 0, 0] when a rotation is applied to their Transform.
                // By centering our mesh around the origin, rotating the mesh preserves its center of mass.
                vertices,
            )
            // Set-up UV coordinates to point to the upper (V < 0.5), "dirt+grass" part of the texture.
            // Take a look at the custom image (assets/textures/array_texture.png)
            // so the UV coords will make more sense
            // Note: (0.0, 0.0) = Top-Left in UV mapping, (1.0, 1.0) = Bottom-Right in UV mapping
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
            // For meshes with flat shading, normals are orthogonal (pointing out) from the direction of
            // the surface.
            // Normals are required for correct lighting calculations.
            // Each array represents a normalized vector, which length should be equal to 1.0.
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            // Create the triangles out of the 24 vertices we created.
            // To construct a square, we need 2 triangles, therefore 12 triangles in total.
            // To construct a triangle, we need the indices of its 3 defined vertices, adding them one
            // by one, in a counter-clockwise order (relative to the position of the viewer, the order
            // should appear counter-clockwise from the front of the triangle, in this case from outside the cube).
            // Read more about how to correctly build a mesh manually in the Bevy documentation of a Mesh,
            // further examples and the implementation of the built-in shapes.
            //
            // The first two defined triangles look like this (marked with the vertex indices,
            // and the axis), when looking down at the top (+y) of the cube:
            //   -Z
            //   ^
            // 0---1
            // |  /|
            // | / | -> +X
            // |/  |
            // 3---2
            //
            // The right face's (+x) triangles look like this, seen from the outside of the cube.
            //   +Y
            //   ^
            // 10--11
            // |  /|
            // | / | -> -Z
            // |/  |
            // 9---8
            //
            // The back face's (+z) triangles look like this, seen from the outside of the cube.
            //   +Y
            //   ^
            // 17--18
            // |\  |
            // | \ | -> +X
            // |  \|
            // 16--19
            .with_inserted_indices(Indices::U32(indices))
            .with_inserted_attribute(ATTRIBUTE_LAYER, layers),
        )
    }
}

pub const ATTRIBUTE_LAYER: MeshVertexAttribute = MeshVertexAttribute::new(
    "Vertex_Layer",
    bevy::mesh::Mesh::FIRST_AVAILABLE_CUSTOM_ATTRIBUTE,
    VertexFormat::Sint32,
);

pub type VoxelMaterial = ExtendedMaterial<StandardMaterial, VoxelArrayExtension>;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone, Default)]
pub struct VoxelArrayExtension {
    #[texture(100, dimension = "2d_array")]
    #[sampler(101)]
    pub layers: Option<Handle<Image>>,
}

impl MaterialExtension for VoxelArrayExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/voxel_array.wesl".into()
    }

    fn deferred_fragment_shader() -> ShaderRef {
        "shaders/voxel_array.wesl".into()
    }

    fn specialize(
        pipeline: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let mut vertex_attributes = Vec::new();

        // Keep standard vertex attributes
        if layout.0.contains(Mesh::ATTRIBUTE_POSITION) {
            vertex_attributes.push(Mesh::ATTRIBUTE_POSITION.at_shader_location(0));
        }
        if layout.0.contains(Mesh::ATTRIBUTE_NORMAL) {
            vertex_attributes.push(Mesh::ATTRIBUTE_NORMAL.at_shader_location(1));
        }
        if layout.0.contains(Mesh::ATTRIBUTE_UV_0) {
            vertex_attributes.push(Mesh::ATTRIBUTE_UV_0.at_shader_location(2));
        }

        vertex_attributes.push(ATTRIBUTE_LAYER.at_shader_location(16));

        let vertex_layout = layout.0.get_layout(&vertex_attributes)?;
        descriptor.vertex.buffers = vec![vertex_layout];

        Ok(())
    }
}
