use super::*;

#[test]
fn mut_a_folder_on_a_missing_volume_names_the_volume() {
    let name = format!("ReadwynNoVolume{}", std::process::id());
    let mount = if cfg!(target_os = "macos") {
        std::path::PathBuf::from("/Volumes")
    } else {
        std::path::PathBuf::from("/media/nobody")
    };
    let folder = mount.join(&name).join("Readwyn").join("Fiction archive");
    assert!(!folder.exists());
    let expected = (cfg!(target_os = "macos") || cfg!(target_os = "linux")).then(|| name.clone());
    assert_eq!(volume_of(&folder), expected);
}

/// Each system has its own mount points: the mount points of Linux name no volume on
/// macOS, and `/Volumes` names no volume on Linux.
#[test]
fn mut_the_mount_points_of_another_system_name_no_volume() {
    let on_linux = cfg!(target_os = "linux").then(|| "Shelf".to_owned());
    let on_macos = cfg!(target_os = "macos").then(|| "Shelf".to_owned());
    assert_eq!(
        volume_of_real(Path::new("/media/sid/Shelf/Readwyn")),
        on_linux
    );
    assert_eq!(
        volume_of_real(Path::new("/run/media/sid/Shelf/Readwyn")),
        on_linux
    );
    assert_eq!(
        volume_of_real(Path::new("/Volumes/Shelf/Readwyn")),
        on_macos
    );
}
