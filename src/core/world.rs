use crate::core::column::{CELL_COUNT, CELL_DIM, Cell};
use crate::core::coords::{CellCoord, ColumnCoord};
use crate::core::terrain::TerrainGenerator;
use crate::core::world_generator::WorldGenerator;
use bevy::math::{IVec3, Vec3};

use super::column::{Column, Voxel};
use super::coords::WorldVoxelCoord;

pub const WORLD_SIZE: usize = 32;
pub const MIN_COLUMN_XZ: i32 = -(WORLD_SIZE as i32 / 2);
pub const MAX_COLUMN_XZ: i32 = (WORLD_SIZE as i32 / 2) - 1;

pub struct World {
    columns: [Column; WORLD_SIZE * WORLD_SIZE],
}

impl World {
    pub fn generate_from(generator: &WorldGenerator) -> Self {
        Self {
            columns: std::array::from_fn(|x| {
                /*let column_coord = ColumnCoord::from_index(x);

                let world_x = column_coord.0.x * CELL_DIM as i32;
                let world_z = column_coord.0.y * CELL_DIM as i32;
                let height = generator.height_at(world_x, world_z);
                Column::empty()*/
                let column = ColumnCoord::from_index(x);
                generator.generate_column(column.0.x, column.0.y)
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

#[derive(Clone, Copy)]
struct CandidateCell {
    coord: CellCoord,
    distance_sq: i32,
}

pub struct CellsInRadiusSorted<'a> {
    world: &'a World,
    candidates: Vec<CandidateCell>,
    index: usize,
}

impl<'a> CellsInRadiusSorted<'a> {
    /// `player_pos` is in world units; `radius_cells` is in cell units.
    pub fn new(world: &'a World, player_pos: Vec3, radius_cells: i32) -> Self {
        let mut candidates = Vec::new();

        if radius_cells >= 0 {
            let radius_sq = radius_cells * radius_cells;
            let player_cell = WorldVoxelCoord::from(player_pos).cell_coord();
            let player_column = player_cell.column_coord();

            let min_z = player_column.0.y - radius_cells;
            let max_z = player_column.0.y + radius_cells;

            let min_x = player_column.0.x - radius_cells;
            let max_x = player_column.0.y + radius_cells;

            let min_y = (player_cell.index() as i32 - radius_cells).max(0);
            let max_y = (player_cell.index() as i32 + radius_cells).min(CELL_COUNT as i32);

            // Reserve a rough upper bound to avoid repeated reallocations.
            let box_volume =
                ((max_x - min_x + 1) * (max_y - min_y + 1) * (max_z - min_z + 1)) as usize;
            candidates.reserve(box_volume / 2);

            for z in min_z..=max_z {
                for y in min_y..=max_y {
                    for x in min_x..=max_x {
                        let coord = CellCoord::new(ColumnCoord::new(x, z), y as usize);
                        let distance_sq = player_cell.distance_squared(coord);

                        if distance_sq <= radius_sq {
                            candidates.push(CandidateCell { coord, distance_sq });
                        }
                    }
                }
            }

            candidates.sort_by(|a, b| a.distance_sq.cmp(&b.distance_sq));
        }

        Self {
            world,
            candidates,
            index: 0,
        }
    }
}

struct RayTraversalResult {
    pub grid_intersection: Vec3,
    pub dist_traveled: f32,
}

impl<'a> Iterator for CellsInRadiusSorted<'a> {
    type Item = CellCoord;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.candidates.len() {
            let candidate = self.candidates[self.index];
            self.index += 1;

            return Some(candidate.coord);
        }
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.candidates.len().saturating_sub(self.index);
        (0, Some(remaining))
    }
}
