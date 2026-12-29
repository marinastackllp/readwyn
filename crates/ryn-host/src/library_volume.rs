use std::path::{Component, Path};

/// `None` for the start-up disk. `/Volumes/Macintosh HD` is a link to that disk, so the path is
/// resolved first.
pub fn volume_of(path: &Path) -> Option<String> {
    #[cfg(windows)]
    {
        ryn_device::drives::volume_of(path)
    }
    #[cfg(not(windows))]
    {
        volume_of_resolved(path, |path| std::fs::canonicalize(path))
    }
}

#[cfg(not(windows))]
fn volume_of_resolved(
    path: &Path,
    resolve: impl FnOnce(&Path) -> std::io::Result<std::path::PathBuf>,
) -> Option<String> {
    volume_of_real(&resolve(path).unwrap_or_else(|_| path.to_owned()))
}

#[cfg_attr(windows, allow(dead_code))]
fn volume_of_real(path: &Path) -> Option<String> {
    let mut components = path.components();
    if components.next() != Some(Component::RootDir) {
        return None;
    }
    let names: Vec<_> = components
        .take(4)
        .map(|c| match c {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    match names.as_slice() {
        // Not UI text: the folder of the volumes of macOS.
        ["Volumes", name, ..] if cfg!(target_os = "macos") => Some((*name).to_owned()),
        ["media", _user, name, ..] | ["run", "media", _user, name, ..]
            if cfg!(target_os = "linux") =>
        {
            Some((*name).to_owned())
        }
        _ => None,
    }
}

#[cfg(unix)]
pub(crate) fn is_top_of_a_disk(folder: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let disk = |path: &Path| std::fs::metadata(path).map(|m| m.dev()).ok();
    folder
        .parent()
        .is_none_or(|parent| disk(folder) != disk(parent))
}

#[cfg(not(unix))]
pub(crate) fn is_top_of_a_disk(folder: &Path) -> bool {
    folder.parent().is_none()
}

#[cfg(test)]
#[path = "library_volume_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "library_volume_of_a_folder_tests.rs"]
mod volume_of_a_folder_tests;

#[cfg(all(test, target_os = "linux"))]
#[path = "library_volume_top_of_a_disk_tests.rs"]
mod top_of_a_disk_tests;
