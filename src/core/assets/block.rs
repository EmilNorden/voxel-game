use std::{collections::HashMap, fs::File, io::BufReader};

use serde_json::Value;

use crate::core::assets::resolve_assets_dir;

pub struct BlockTextures {
    pub positive_x: String,
    pub positive_y: String,
    pub positive_z: String,
    pub negative_x: String,
    pub negative_y: String,
    pub negative_z: String,
}

pub struct BlockMetadata {
    pub id: u8,
    pub name: String,
    pub hardness: u32,
    pub textures: BlockTextures,
}

pub fn load_metadata() -> Result<Vec<BlockMetadata>, String> {
    let assets_dir = resolve_assets_dir();
    let blocks_dir = assets_dir.join("blocks");
    let block_jsons = std::fs::read_dir(assets_dir.join("blocks"))
        .expect(&format!("Error reading directory {}", blocks_dir.display()))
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
        let file = File::open(&path).expect(&format!("Unable to read file {}", path.display()));
        let reader = BufReader::new(file);
        let json: Value = serde_json::from_reader(reader).or_else(|x| Err(x.to_string()))?;

        //.(&format!("Unable to deserialize {}", path.display()));

        let id = json["id"]
            .as_number()
            .and_then(|x| x.as_u64())
            .ok_or(&format!(
                "{}: Incorrect format for field 'id'",
                path.display()
            ))? as u8;

        /*if id_to_name.contains_key(&id) {
            Err("")
        }*/

        let name = json["name"]
            .as_str()
            .expect(&format!(
                "{}: Incorrect format for field 'name'",
                path.display()
            ))
            .to_owned();
        let hardness = json["hardness"]
            .as_number()
            .and_then(|x| x.as_i64())
            .expect(&format!(
                "{}: Incorrect format for field 'hardness'",
                path.display()
            )) as u32;
        let textures = &json["textures"];

        let default = textures.get("default");

        let textures = BlockTextures {
            positive_x: textures
                .get("+x")
                .or(default)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x))
                .expect(&format!("{}: No value for +x texture", path.display())),
            positive_y: textures
                .get("+y")
                .or(default)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x))
                .expect(&format!("{}: No value for +y texture", path.display())),
            positive_z: textures
                .get("+z")
                .or(default)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x))
                .expect(&format!("{}: No value for +z texture", path.display())),
            negative_x: textures
                .get("-x")
                .or(default)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x))
                .expect(&format!("{}: No value for -x texture", path.display())),
            negative_y: textures
                .get("-y")
                .or(default)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x))
                .expect(&format!("{}: No value for -y texture", path.display())),
            negative_z: textures
                .get("-z")
                .or(default)
                .and_then(|x| x.as_str())
                .map(|x| String::from(x))
                .expect(&format!("{}: No value for -z texture", path.display())),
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
