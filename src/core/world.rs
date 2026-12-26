use crate::core::column::{CELL_COUNT, Cell};
use crate::core::coords::{CellCoord, ColumnCoord};
use crate::core::world_generator::WorldGenerator;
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
}

#[derive(Clone, Copy)]
struct CandidateCell {
    coord: CellCoord,
    distance_sq: i32,
}

pub struct CellsInRadiusSorted {
    candidates: Vec<CandidateCell>,
    index: usize,
}

impl CellsInRadiusSorted {
    /// `player_pos` is in world units; `radius_cells` is in cell units.
    pub fn new(player_pos: Vec3, radius_cells: i32) -> Self {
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
            candidates,
            index: 0,
        }
    }
}

impl Iterator for CellsInRadiusSorted {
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
