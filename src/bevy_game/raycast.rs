use bevy::prelude::*;

use crate::core::{
    column::{CELL_DIM, Voxel},
    coords::{CellCoord, ColumnCoord, WorldVoxelCoord},
};

struct DdaStepper {
    pub coord: IVec3,
    step: IVec3,
    t_delta: Vec3,
    pub t_max: Vec3,
}

impl DdaStepper {
    fn new(origin: Vec3, dir: Vec3, start_coord: IVec3, cell_size: f32) -> Self {
        let mut step = IVec3::ONE;
        let mut t_delta = Vec3::splat(f32::INFINITY);
        let mut t_max = Vec3::splat(f32::INFINITY);

        for axis in 0..3 {
            let d = dir[axis];
            let s = start_coord[axis] as f32 * cell_size;

            if d > 0.0 {
                step[axis] = 1;
                t_delta[axis] = cell_size / d;
                let next_boundary = s + cell_size;
                t_max[axis] = (next_boundary - origin[axis]) / d;
            } else if d < 0.0 {
                step[axis] = -1;
                t_delta[axis] = cell_size / -d;
                t_max[axis] = (origin[axis] - s) / -d;
            }
        }

        Self {
            coord: start_coord,
            step,
            t_delta,
            t_max,
        }
    }

    /// Advances to the next grid cell and returns `(entered_face_normal, t_at_boundary)`.
    fn step(&mut self) -> (IVec3, f32) {
        let mut axis = 0;
        if self.t_max.y < self.t_max[axis] {
            axis = 1;
        }
        if self.t_max.z < self.t_max[axis] {
            axis = 2;
        }

        let t_hit = self.t_max[axis];
        self.coord[axis] += self.step[axis];
        self.t_max[axis] += self.t_delta[axis];

        let mut normal = IVec3::ZERO;
        normal[axis] = -self.step[axis];

        (normal, t_hit)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoxelHit {
    pub voxel: Voxel,
    pub voxel_pos: IVec3,
    pub normal: IVec3,
    pub distance: f32,
}

pub fn raycast_voxels(
    world: &crate::core::world::World,
    origin: Vec3,
    dir: Vec3,
    max_distance: f32,
) -> Option<VoxelHit> {
    let dir = dir.normalize_or_zero();
    if dir == Vec3::ZERO || max_distance <= 0.0 {
        return None;
    }

    let start_voxel = origin.floor().as_ivec3();
    let start_cell = start_voxel.div_euclid(IVec3::splat(CELL_DIM as i32));

    let mut cell_dda = DdaStepper::new(origin, dir, start_cell, CELL_DIM as f32);
    let mut current_cell = start_cell;
    let mut cell_entry_normal = IVec3::ZERO;
    let mut cell_entry_t = 0.0_f32;

    loop {
        if cell_entry_t > max_distance {
            return None;
        }

        let cell_coord = CellCoord::new(
            ColumnCoord::new(current_cell.x, current_cell.z),
            current_cell.y as usize,
        );
        if let Some(cell) = world.get_cell(cell_coord) {
            match cell.storage() {
                crate::core::column::CellStorage::Empty => {}
                crate::core::column::CellStorage::Uniform(voxel) => {
                    // Nudge slightly inside the entered face so floor() picks the right voxel.
                    let entry_pos = origin + dir * (cell_entry_t + 1e-4).min(max_distance);
                    return Some(VoxelHit {
                        voxel: *voxel,
                        voxel_pos: entry_pos.floor().as_ivec3(),
                        normal: cell_entry_normal,
                        distance: cell_entry_t,
                    });
                }
                crate::core::column::CellStorage::Dense(_) => {
                    let entry_pos = origin + dir * (cell_entry_t + 1e-4).min(max_distance);
                    let mut voxel_pos = entry_pos.floor().as_ivec3();
                    let mut voxel_dda = DdaStepper::new(origin, dir, voxel_pos, 1.0);
                    let mut first_step = true;
                    let mut hit_normal = cell_entry_normal;
                    let mut hit_t = cell_entry_t;

                    loop {
                        if hit_t > max_distance {
                            return None;
                        }

                        if let Some(voxel) = world.get_voxel(WorldVoxelCoord::new(
                            voxel_pos.x,
                            voxel_pos.y,
                            voxel_pos.z,
                        )) {
                            if !voxel.is_empty() {
                                return Some(VoxelHit {
                                    voxel,
                                    voxel_pos,
                                    normal: hit_normal,
                                    distance: cell_entry_t,
                                });
                                /*if let Some(shape_t) = world.intersect_voxel_shape(
                                    voxel_pos,
                                    origin,
                                    dir,
                                    hit_t.max(0.0),
                                    max_distance,
                                ) {
                                    if shape_t <= max_distance {
                                        return Some(VoxelHit {
                                            voxel_pos,
                                            normal: hit_normal,
                                            distance: shape_t,
                                        });
                                    }
                                }*/
                            }

                            let (step_normal, next_t) = voxel_dda.step();
                            voxel_pos = voxel_dda.coord;
                            hit_normal = if first_step && cell_entry_normal != IVec3::ZERO {
                                cell_entry_normal
                            } else {
                                step_normal
                            };
                            first_step = false;
                            hit_t = next_t;

                            // Exit inner loop as soon as we leave the 16x16x16 cell.
                            if voxel_pos.div_euclid(IVec3::splat(CELL_DIM as i32)) != current_cell {
                                break;
                            }
                        } else {
                            // We are out of bounds.
                            break;
                        }
                    }
                }
            }
        }

        let (next_normal, next_t) = cell_dda.step();

        current_cell = cell_dda.coord;
        cell_entry_normal = next_normal;
        cell_entry_t = next_t;
    }
}
