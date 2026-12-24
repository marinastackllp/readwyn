use std::path::{Path, PathBuf};

use crate::Light;

/// The file of the last visit, and the one before it: a status that changes back costs no bake.
pub const KEEP: usize = 2;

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

pub fn prune(dir: &Path, keep: usize) {
    ryn_api::fs_temp::sweep(dir);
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
        let _ = ryn_api::fs_retry::remove_file(&path);
    }
}
