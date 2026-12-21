use crate::core::coords::CellCoord;
use crate::core::coords::ColumnCoord;
use crate::core::coords::LocalVoxelCoord;
use crate::core::terrain::TerrainGenerator;
use crate::core::world::WORLD_SIZE;
pub const CELL_COUNT: usize = 32;
pub const CELL_DIM: usize = 16;
pub const CELL_SIZE: usize = CELL_DIM * CELL_DIM * CELL_DIM;

pub struct Column {
    cells: [Cell; CELL_COUNT],
}

impl Column {
    pub fn empty() -> Self {
        Self {
            cells: std::array::from_fn(|x| if x == 0 { Cell::one() } else { Cell::empty() }),
        }
    }

    pub fn generate_from<T>(generator: &T, column_coord: ColumnCoord) -> Self
    where
        T: TerrainGenerator,
    {
        Self {
            cells: std::array::from_fn(|x| {
                let cell_coord = CellCoord::new(column_coord, x);

                Cell::generate_from(generator, cell_coord)
            }),
        }
    }

    pub fn get_voxel(&self, cell_index: usize, local_voxel_coord: LocalVoxelCoord) -> Voxel {
        if cell_index >= CELL_COUNT {
            println!("what");
        }
        //debug_assert!(cell_index < CELL_COUNT);
        self.cells[cell_index].get_voxel(local_voxel_coord)
    }

    pub fn set_voxel(
        &mut self,
        voxel: Voxel,
        cell_index: usize,
        local_voxel_coord: LocalVoxelCoord,
    ) {
        self.cells[cell_index].set_voxel(voxel, local_voxel_coord)
    }

    pub fn get_cell(&self, coord: CellCoord) -> &Cell {
        &self.cells[coord.index()]
    }
}

#[derive(Clone)]
pub struct Cell {
    storage: CellStorage,
}

impl Cell {
    pub fn is_empty(&self) -> bool {
        match self.storage {
            CellStorage::Empty => true,
            CellStorage::Uniform(voxel) => voxel.is_empty(),
            CellStorage::Dense(_) => false,
        }
    }

    pub fn storage(&self) -> &CellStorage {
        &self.storage
    }

    pub fn empty() -> Self {
        Self {
            storage: CellStorage::Empty,
        }
    }

    pub fn generate_from<T>(generator: &T, cell_coord: CellCoord) -> Self
    where
        T: TerrainGenerator,
    {
        let mut voxels = Box::new([Voxel::EMPTY; CELL_SIZE]);
        let mut heights = [0i32; CELL_DIM * CELL_DIM];
        let start_height = (cell_coord.index() * CELL_DIM) as i32;
        let end_height = start_height + CELL_DIM as i32;
        for z in 0..CELL_DIM {
            for x in 0..CELL_DIM {
                let world_x = cell_coord.column_coord().0.x * CELL_DIM as i32;
                let world_z = cell_coord.column_coord().0.y * CELL_DIM as i32;
                let mut height = generator.height_at(world_x, world_z);
                heights[z * CELL_DIM + x] = height;
                if height < 0 {
                    println!("generating negative height {}", height);
                    height = 0;
                }

                for y in 0..CELL_DIM {
                    let local_voxel_coord = LocalVoxelCoord::new(x as i32, y as i32, z as i32);
                    let y_height = ((cell_coord.index() * CELL_DIM) + y) as i32;

                    if y_height > height {
                        voxels[local_voxel_coord.to_index()] = Voxel::EMPTY;
                    } else {
                        voxels[local_voxel_coord.to_index()] = Voxel(1);
                    }
                }
            }
        }

        Self {
            storage: CellStorage::Dense(voxels),
        }
    }

    pub fn one() -> Self {
        let mut voxels = Box::new([Voxel(0); 4096]);
        for z in 0..CELL_DIM {
            for x in 0..CELL_DIM {
                voxels[z * CELL_DIM + x] = Voxel(1);
            }
        }
        Self {
            storage: CellStorage::Dense(voxels),
        }
    }

    pub fn get_voxel(&self, local_voxel_coord: LocalVoxelCoord) -> Voxel {
        match &self.storage {
            CellStorage::Empty => Voxel::EMPTY,
            CellStorage::Uniform(voxel) => voxel.clone(),
            CellStorage::Dense(voxels) => {
                let voxel_index = local_voxel_coord.to_index();
                voxels[voxel_index]
            }
        }
    }

    pub fn set_voxel(&mut self, voxel: Voxel, local_voxel_coord: LocalVoxelCoord) {
        let voxel_index = local_voxel_coord.to_index();
        match &mut self.storage {
            CellStorage::Empty => {
                // If voxel is empty and storage is empty => no need to do anything.
                if !voxel.is_empty() {
                    let mut voxels = Box::new([Voxel(0); 4096]);
                    voxels[voxel_index] = voxel;
                    self.storage = CellStorage::Dense(voxels);
                }
            }
            CellStorage::Uniform(uniform) => {
                if *uniform != voxel {
                    let mut voxels = Box::new([Voxel(0); 4096]);
                    voxels[voxel_index] = voxel;
                    self.storage = CellStorage::Dense(voxels);
                }
            }
            CellStorage::Dense(voxels) => {
                voxels[voxel_index] = voxel;
            }
        }
    }
}

#[derive(Clone)]
pub enum CellStorage {
    Empty,
    Uniform(Voxel),
    Dense(Box<[Voxel; CELL_SIZE]>),
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Voxel(u8);

impl std::fmt::Display for Voxel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            0 => write!(f, "Air"),
            1 => write!(f, "Grass"),
            _ => write!(f, "Unknown"),
        }
    }
}

impl Voxel {
    pub const EMPTY: Voxel = Voxel(0);
    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }

    pub fn is_opaque(&self) -> bool {
        !self.is_empty() // TODO: All non-empty blocks are considered opaque for now
    }

    pub fn new(val: u8) -> Self {
        Self(val)
    }
}
