use crate::core::column::{CELL_COUNT, CELL_DIM, Cell};
use crate::core::coords::{CellCoord, ColumnCoord};
use crate::core::terrain::TerrainGenerator;
use bevy::math::Vec3;

use super::column::{Column, Voxel};
use super::coords::WorldVoxelCoord;

pub const WORLD_SIZE: usize = 32;
pub const MIN_COLUMN_XZ: i32 = -(WORLD_SIZE as i32 / 2);
pub const MAX_COLUMN_XZ: i32 = (WORLD_SIZE as i32 / 2) - 1;

pub struct World {
    columns: [Column; WORLD_SIZE * WORLD_SIZE],
}

impl World {
    pub fn empty() -> Self {
        Self {
            columns: std::array::from_fn(|_| Column::empty()),
        }
    }

    pub fn generate_from<T>(generator: &T) -> Self
    where
        T: TerrainGenerator,
    {
        Self {
            columns: std::array::from_fn(|x| {
                /*let column_coord = ColumnCoord::from_index(x);

                let world_x = column_coord.0.x * CELL_DIM as i32;
                let world_z = column_coord.0.y * CELL_DIM as i32;
                let height = generator.height_at(world_x, world_z);
                Column::empty()*/
                Column::generate_from(generator, ColumnCoord::from_index(x))
            }),
        }
    }

    pub fn get_voxel(&self, coord: WorldVoxelCoord) -> Option<Voxel> {
        if coord.is_within_bounds() {
            let cell_coord = coord.cell_coord();
            let local_coord = coord.local_coord();

            Some(
                self.columns[cell_coord.column_coord().index()]
                    .get_voxel(cell_coord.index(), local_coord),
            )
        } else {
            None
        }
    }

    pub fn set_voxel(&mut self, coord: WorldVoxelCoord, voxel: Voxel) {
        if coord.is_within_bounds() {
            let cell_coord = coord.cell_coord();
            let local_coord = coord.local_coord();

            self.columns[cell_coord.column_coord().index()].set_voxel(
                voxel,
                cell_coord.index(),
                local_coord,
            )
        }
    }

    pub fn get_cell(&self, coord: CellCoord) -> Option<&Cell> {
        if coord.is_within_bounds() {
            let index = coord.column_coord().index();
            Some(self.columns[index].get_cell(coord))
        } else {
            None
        }
    }

    pub fn ray_cast(
        &self,
        ray_origin: Vec3,
        ray_dir: Vec3,
        max_dist: f32,
    ) -> Option<(Voxel, WorldVoxelCoord)> {
        self.ray_cast_internal(ray_origin, ray_dir, max_dist, 0.0)
    }

    fn ray_cast_internal(
        &self,
        ray_origin: Vec3,
        ray_dir: Vec3,
        max_dist: f32,
        current_dist: f32,
    ) -> Option<(Voxel, WorldVoxelCoord)> {
        if current_dist >= max_dist {
            return None;
        }

        // Find the next Cell that intersects
        let world_coord = WorldVoxelCoord::new(
            ray_origin.x as i32,
            ray_origin.y as i32,
            ray_origin.z as i32,
        );
        let cell_coord = world_coord.cell_coord();

        if let Some(cell) = self.get_cell(cell_coord) {
            if cell.is_empty() {
                // This cell is empty, so increment the ray to the next cell intersection.
                let traversal = self.traverse_grid(ray_origin, ray_dir, CELL_DIM as f32);
                return self.ray_cast_internal(
                    traversal.grid_intersection,
                    ray_dir,
                    max_dist,
                    current_dist + traversal.dist_traveled,
                );
            }

            let local_coord = world_coord.local_coord();
            let voxel = cell.get_voxel(local_coord);
            if !voxel.is_empty() {
                return Some((voxel, world_coord));
            }

            let traversal = self.traverse_grid(ray_origin, ray_dir, 1.0);
            return self.ray_cast_internal(
                traversal.grid_intersection,
                ray_dir,
                max_dist,
                current_dist + traversal.dist_traveled,
            );
        }

        // If we reach here it is because we are touching cells outside the worlds bounds, so it should be OK to return None.
        None
    }

    fn traverse_grid(&self, ray_origin: Vec3, ray_dir: Vec3, grid_size: f32) -> RayTraversalResult {
        let grid_x = ray_origin.x.div_euclid(grid_size);
        let grid_y = ray_origin.y.div_euclid(grid_size);
        let grid_z = ray_origin.z.div_euclid(grid_size);

        let dt_x = if ray_dir.x > 0.0 {
            let grid_x1 = (grid_x + 1.0) * grid_size;
            (grid_x1 - ray_origin.x) / ray_dir.x
        } else {
            (ray_origin.x - grid_x) / ray_dir.x
        };

        let dt_y = if ray_dir.y > 0.0 {
            let grid_y1 = (grid_y + 1.0) * grid_size;
            (grid_y1 - ray_origin.y) / ray_dir.y
        } else {
            (ray_origin.y - grid_y) / ray_dir.y
        };

        let dt_z = if ray_dir.z > 0.0 {
            let grid_z1 = (grid_z + 1.0) * grid_size;
            (grid_z1 - ray_origin.z) / ray_dir.z
        } else {
            (ray_origin.z - grid_z) / ray_dir.z
        };

        let min_t = dt_x.min(dt_y).min(dt_z);

        RayTraversalResult {
            grid_intersection: Vec3::new(
                ray_origin.x + ray_dir.x * min_t,
                ray_origin.y + ray_dir.y * min_t,
                ray_origin.z + ray_dir.z * min_t,
            ),
            dist_traveled: min_t,
        }
    }
}

struct RayTraversalResult {
    pub grid_intersection: Vec3,
    pub dist_traveled: f32,
}
