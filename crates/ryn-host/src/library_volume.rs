use std::path::Path;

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

#[cfg(all(test, target_os = "linux"))]
#[path = "library_volume_top_of_a_disk_tests.rs"]
mod top_of_a_disk_tests;
