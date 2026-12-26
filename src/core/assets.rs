use std::path::PathBuf;

pub mod block;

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
