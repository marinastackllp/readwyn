use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_LocalAppData, FOLDERID_Profile, KF_FLAG_DEFAULT, SHGetKnownFolderPath,
};
use windows::core::GUID;

fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: the call writes a string that `CoTaskMemFree` frees below; nothing else
    // holds it.
    unsafe {
        let path = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let wide = path.as_wide().to_vec();
        CoTaskMemFree(Some(path.0.cast()));
        Some(PathBuf::from(OsString::from_wide(&wide)))
    }
}

pub fn local_app_data() -> Option<PathBuf> {
    known_folder(&FOLDERID_LocalAppData)
}

pub fn profile() -> Option<PathBuf> {
    known_folder(&FOLDERID_Profile)
}
