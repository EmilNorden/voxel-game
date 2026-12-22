use bevy::math::{IVec2, IVec3, Vec3};

use crate::core::column::{CELL_COUNT, CELL_DIM};
use crate::core::world::{MAX_COLUMN_XZ, MIN_COLUMN_XZ, WORLD_SIZE};

#[derive(Eq, PartialEq, Hash, Copy, Clone)]
pub struct ColumnCoord(pub IVec2);

impl ColumnCoord {
    pub fn new(x: i32, z: i32) -> Self {
        Self(IVec2::new(x, z))
    }

    fn is_within_bounds(&self) -> bool {
        self.0.x >= MIN_COLUMN_XZ
            && self.0.x <= MAX_COLUMN_XZ
            && self.0.y >= MIN_COLUMN_XZ
            && self.0.y <= MAX_COLUMN_XZ
    }

    pub fn index(&self) -> usize {
        /* In order to calculate array index for a given chunks X/Z coordinates,
        we must offset them by half the world size to keep the index non-negative. */
        // TODO: Do I need to assert (at build time) that WORLD_SIZE is even?
        let z = (self.0.y - MIN_COLUMN_XZ) as usize;
        let x = (self.0.x - MIN_COLUMN_XZ) as usize;

        z * WORLD_SIZE + x
    }

    pub fn from_index(index: usize) -> Self {
        let z = (index / WORLD_SIZE) as i32 + MIN_COLUMN_XZ;
        let x = (index % WORLD_SIZE) as i32 + MIN_COLUMN_XZ;
        Self(IVec2::new(x, z))
    }

    pub fn offset(&self, by: IVec2) -> Self {
        Self::new(self.0.x + by.x, self.0.y + by.y)
    }
}

#[derive(Eq, PartialEq, Hash, Copy, Clone)]
pub struct CellCoord {
    column: ColumnCoord,
    index: usize,
}

impl std::fmt::Display for CellCoord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Column: [{}, {}], Cell: {}",
            self.column.0.x, self.column.0.y, self.index
        )
    }
}

impl CellCoord {
    pub fn new(column: ColumnCoord, mut index: usize) -> Self {
        if index >= CELL_COUNT {
            index = CELL_COUNT - 1;
            //println!("WARNING: Tried to set index out of bounds")
        }
        Self { column, index }
    }

    pub fn column_coord(&self) -> ColumnCoord {
        self.column
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn offset(&self, by: IVec3) -> Self {
        Self::new(
            ColumnCoord::new(self.column.0.x + by.x, self.column.0.y + by.z),
            (self.index as i32 + by.y) as usize,
        )
    }

    pub fn is_within_bounds(&self) -> bool {
        self.index >= 0 && self.index < CELL_COUNT && self.column.is_within_bounds()
    }

    pub fn distance_squared(&self, coord: CellCoord) -> i32 {
        IVec3::new(self.column.0.x, self.index as i32, self.column.0.y).distance_squared(
            IVec3::new(coord.column.0.x, coord.index as i32, coord.column.0.y),
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct WorldVoxelCoord(pub IVec3);

impl WorldVoxelCoord {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self(IVec3::new(x, y, z))
    }

    pub fn cell_coord(&self) -> CellCoord {
        let column_x = self.0.x.div_euclid(CELL_DIM as i32);
        let cell_index = self.0.y.div_euclid(CELL_DIM as i32) as usize;
        let column_z = self.0.z.div_euclid(CELL_DIM as i32);

        CellCoord::new(ColumnCoord::new(column_x, column_z), cell_index)
    }

    pub fn local_coord(&self) -> LocalVoxelCoord {
        let voxel_x = self.0.x.rem_euclid(CELL_DIM as i32);
        let voxel_y = self.0.y.rem_euclid(CELL_DIM as i32);
        let voxel_z = self.0.z.rem_euclid(CELL_DIM as i32);

        LocalVoxelCoord::new(voxel_x, voxel_y, voxel_z)
    }

    pub fn offset(&self, by: IVec3) -> Self {
        WorldVoxelCoord::from(self.0 + by)
    }

    pub fn is_within_bounds(&self) -> bool {
        const MIN_XZ: i32 = MIN_COLUMN_XZ * CELL_DIM as i32;
        const MAX_XZ: i32 = (MAX_COLUMN_XZ * CELL_DIM as i32) + CELL_DIM as i32;
        const MAX_Y: i32 = (CELL_COUNT * CELL_DIM) as i32;

        self.0.x >= MIN_XZ
            && self.0.x < MAX_XZ
            && self.0.z >= MIN_XZ
            && self.0.z < MAX_XZ
            && self.0.y >= 0
            && self.0.y < MAX_Y
    }
}

impl From<Vec3> for WorldVoxelCoord {
    fn from(value: Vec3) -> Self {
        Self::new(value.x as i32, value.y as i32, value.z as i32)
    }
}

impl From<IVec3> for WorldVoxelCoord {
    fn from(value: IVec3) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalVoxelCoord(pub IVec3);

impl LocalVoxelCoord {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self(IVec3::new(x, y, z))
    }

    pub fn to_index(&self) -> usize {
        let x = self.0.x as usize;
        let y = self.0.y as usize;
        let z = self.0.z as usize;
        (y * CELL_DIM * CELL_DIM) + (z * CELL_DIM) + x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_index_should_handle_edge_cases() {
        let coord = ColumnCoord::new(-15, -15);
        let idx = coord.index();
        assert_eq!(idx, 0);

        let coord = ColumnCoord::new(-15, 0);
        let idx = coord.index();
        assert_eq!(idx, 480);

        let coord = ColumnCoord::new(0, -15);
        let idx = coord.index();
        assert_eq!(idx, 15);

        let coord = ColumnCoord::new(16, 16);
        let idx = coord.index();
        assert_eq!(idx, 1023);
    }
}
