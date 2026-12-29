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
