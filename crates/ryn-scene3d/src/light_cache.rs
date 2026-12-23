//! The folders of the baked light of the 3D library: `<root>/<library id>/day` for the
//! Light scheme and `<root>/<library id>/dusk` for the Dark scheme ([`folder`]), under the
//! root that the app gives (`Paths::light_cache` of `ryn-host`, `<cache root>/3D light`).
//!
//! The renderer keeps one cache file for each scene (`light-<hash>.bin`): the hash covers
//! the meshes, the lights, and the place, the size, and the colour of each book. A new
//! book, a removed book, or a book that now stands forward makes a new file. Each library
//! and each light has its own folder. When the light of a visit is ready (the first lit
//! frame), the app deletes the files of the folder except the [`KEEP`] newest ([`prune`]).

use std::path::{Path, PathBuf};

use crate::Light;

/// The cache files that a folder keeps: the file of the last visit, and the one before
/// it (a status that changes back costs no bake).
pub const KEEP: usize = 2;

/// The cache folder of the light of `library` in `light`: one folder for each library and
/// each light, under `root` (the root that the app gives).
pub fn folder(root: &Path, library: &str, light: Light) -> PathBuf {
    root.join(ryn_api::id_folder_name(library))
        .join(match light {
            Light::Day => "day",
            Light::Dusk => "dusk",
        })
}

fn is_cache_file(name: &str) -> bool {
    name.starts_with("light-") && name.ends_with(".bin")
}

/// Deletes the cache files of `dir` but the `keep` newest (by the time of the last
/// change). Other files stay, for example the file that a bake writes before it renames
/// it. An error only leaves a file in place.
pub fn prune(dir: &Path, keep: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = entries
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(is_cache_file))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, path) in files.into_iter().skip(keep) {
        let _ = std::fs::remove_file(path);
    }
}
