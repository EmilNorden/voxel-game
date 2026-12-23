use std::{fs::File, io::BufReader, path::PathBuf};

use serde_json::Value;

pub struct BlockTextures {
    positive_x: Option<String>,
    positive_y: Option<String>,
    positive_z: Option<String>,
    negative_x: Option<String>,
    negative_y: Option<String>,
    negative_z: Option<String>,
}

pub struct BlockMetadata {
    id: u8,
    name: String,
    hardness: u32,
    textures: BlockTextures,
}

pub fn resolve_assets_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            let beside_exe = exe_dir.join("assets");
            if beside_exe.exists() {
                return beside_exe;
            }
        }
    }

    // Fallback for local `cargo run` from a crate/workspace
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets")
}

pub fn load_metadata() -> anyhow::Result<Vec<BlockMetadata>> {
    let assets_dir = resolve_assets_dir();
    let block_jsons = std::fs::read_dir(assets_dir.join("blocks"))?
        .filter_map(|res| res.ok())
        .map(|dir_entry| dir_entry.path())
        .filter_map(|path| {
            if path.extension().map_or(false, |ext| ext == "json") {
                Some(path)
            } else {
                None
            }
        });

    let mut metas = Vec::new();
    for path in block_jsons {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let json: Value = serde_json::from_reader(reader)?;

        // TODO: Dont unwrap
        let id = json["id"].as_number().and_then(|x| x.as_u64()).unwrap() as u8;
        let name = json["name"].as_str().unwrap().to_owned();
        let hardness = json["hardness"]
            .as_number()
            .and_then(|x| x.as_i64())
            .unwrap() as u32;
        let textures = &json["textures"];

        let uniform = textures.get("uniform");

        let mut textures = BlockTextures {
            positive_x: textures
                .get("+x")
                .or(uniform)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x)),
            positive_y: textures
                .get("+y")
                .or(uniform)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x)),
            positive_z: textures
                .get("+z")
                .or(uniform)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x)),
            negative_x: textures
                .get("-x")
                .or(uniform)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x)),
            negative_y: textures
                .get("-y")
                .or(uniform)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x)),
            negative_z: textures
                .get("-z")
                .or(uniform)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x)),
        };

        metas.push(BlockMetadata {
            id,
            name,
            hardness,
            textures,
        });
    }

    Ok(metas)
}
