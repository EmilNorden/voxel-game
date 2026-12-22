use crate::core::{
    column::{CELL_COUNT, CELL_DIM, CELL_SIZE, Cell, CellStorage, Column, Voxel, VoxelArray},
    coords::LocalVoxelCoord,
    terrain::{PerlinTerrainGenerator, TerrainGenerator},
};

pub struct WorldGenerator {
    seed: u32,
    terrain: PerlinTerrainGenerator,
}

impl WorldGenerator {
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            terrain: PerlinTerrainGenerator::new(seed),
        }
    }

    pub fn generate_column(&self, column_x: i32, column_z: i32) -> Column {
        let mut heightmap = [0i32; CELL_DIM * CELL_DIM];
        for z in 0..CELL_DIM {
            for x in 0..CELL_DIM {
                heightmap[z * CELL_DIM + x] = self.terrain.height_at(
                    column_x * CELL_DIM as i32 + x as i32,
                    column_z * CELL_DIM as i32 + z as i32,
                );
            }
        }

        let mut cells: [Cell; CELL_COUNT] = std::array::from_fn(|_| Cell::empty());
        for i in 0..CELL_COUNT {
            let mut voxels = VoxelArray::new(Voxel::EMPTY);
            let mut first_voxel = None;
            let mut is_dense = false;

            for z in 0..CELL_DIM {
                for x in 0..CELL_DIM {
                    for y in 0..CELL_DIM {
                        let voxel_height = (i * CELL_DIM + y) as i32;
                        let terrain_height = heightmap[z * CELL_DIM + x];
                        let voxel_coord = LocalVoxelCoord::new(x as i32, y as i32, z as i32);
                        let voxel = if voxel_height == terrain_height {
                            Voxel::new(1)
                            // GRASS
                        } else if voxel_height < terrain_height {
                            Voxel::new(2)
                        } else {
                            Voxel::EMPTY
                        };

                        if first_voxel.is_none() {
                            first_voxel = Some(voxel);
                        } else if !is_dense && first_voxel.unwrap() != voxel {
                            is_dense = true;
                        }

                        voxels.set(voxel_coord, voxel);
                    }
                }
            }

            cells[i] = if is_dense {
                Cell::new(CellStorage::Dense(voxels))
            } else if first_voxel.unwrap().is_empty() {
                Cell::new(CellStorage::Empty)
            } else {
                Cell::new(CellStorage::Uniform(first_voxel.unwrap()))
            };
        }

        Column::new(cells)
    }
}
