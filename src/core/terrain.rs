use crate::core::column::Column;
use noise::{Fbm, NoiseFn, Perlin};
use noise::utils::{NoiseMapBuilder, PlaneMapBuilder};

pub trait TerrainGenerator {
    fn height_at(&self, world_x: i32, world_z: i32) -> i32;
}
pub struct PerlinTerrainGenerator {
    perlin: Perlin,
    fbm: Fbm<Perlin>,
    seed: u32,
}

impl TerrainGenerator for PerlinTerrainGenerator {
    fn height_at(&self, world_x: i32, world_z: i32) -> i32 {
        // Scale coordinates to control feature size (frequency).
        let scale = 0.001;
        let x = world_x as f64 * scale;
        let z = world_z as f64 * scale;

        // Returns roughly [-1.0, 1.0] (exact range can vary slightly by combinator).
        let n = self.fbm.get([x, z]);
        (64.0 + n * 24.0).round() as i32
    }
}

impl PerlinTerrainGenerator {
    pub fn new(seed: u32) -> Self {
        let mut fbm = Fbm::<Perlin>::new(seed);
        fbm.octaves = 4;
        fbm.frequency = 1.0;

        Self {
            perlin: Perlin::new(seed),
            fbm,
            seed,
        }
    }
}