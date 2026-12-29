use std::path::Path;
use std::thread::{self, JoinHandle};

const PREFIX: &str = ".removing-";

pub fn removal_name(path: &Path) -> Option<String> {
    let name = path.file_name()?;
    Some(format!(
        // Not UI text: the name of a folder that is being removed.
        "{PREFIX}{}-{}-{}",
        std::process::id(),
        name.to_string_lossy(),
        ryn_protocol::keys::random_hex(8)
    ))
}

pub fn is_moved(name: &str) -> bool {
    name.starts_with(PREFIX)
}

pub fn removal_process(name: &str) -> Option<u32> {
    let (pid, _) = name.strip_prefix(PREFIX)?.split_once('-')?;
    pid.parse().ok()
}

pub fn remove_later(path: &Path) {
    remove_after(path, || ());
}

fn remove_after(path: &Path, wait: impl FnOnce() + Send + 'static) -> Option<JoinHandle<()>> {
    let (Some(parent), Some(name)) = (path.parent(), removal_name(path)) else {
        let _ = ryn_api::fs_retry::remove_dir_all(path);
        return None;
    };
    let moved = parent.join(name);
    if ryn_api::fs_retry::rename(path, &moved).is_err() {
        let _ = ryn_api::fs_retry::remove_dir_all(path);
        return None;
    }
    let removing = moved.clone();
    let started = thread::Builder::new()
        .name("ryn-remove".into())
        .spawn(move || {
            wait();
            let _ = ryn_api::fs_retry::remove_dir_all(&removing);
        });
    if started.is_err() {
        let _ = ryn_api::fs_retry::remove_dir_all(&moved);
    }
    started.ok()
}

#[cfg(test)]
#[path = "removal_tests.rs"]
mod tests;
