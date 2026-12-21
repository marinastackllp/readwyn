//! `readwyn.exe` carries the resources of `windows/app/readwyn.rc`: its icon and its
//! manifest. Without the manifest, Windows does not start the program (0xC0000139: GPUI
//! imports `TaskDialogIndirect`, which only the common controls of version 6 have). The
//! resources come from `crates/ryn-app/build.rs` whenever the target is Windows, also in a
//! build for Windows on Linux (`docs/platforms/windows.md`, "Builds").
#![cfg(windows)]

use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{
    FindResourceW, LOAD_LIBRARY_AS_DATAFILE, LOAD_LIBRARY_AS_IMAGE_RESOURCE, LoadLibraryExW,
    LoadResource, LockResource, SizeofResource,
};
use windows::Win32::UI::WindowsAndMessaging::{RT_GROUP_ICON, RT_MANIFEST};
use windows::core::{HSTRING, PCWSTR};

const MANIFEST: &[u8] = include_bytes!("../../../windows/app/readwyn.manifest");

/// The resource id 1, as `MAKEINTRESOURCE(1)` gives it: the id of the manifest of a
/// program, and the id of the icon that GPUI loads for its windows.
fn id_1() -> PCWSTR {
    PCWSTR(std::ptr::without_provenance(1))
}

#[test]
fn the_program_carries_its_manifest_and_its_icon() {
    let program = HSTRING::from(env!("CARGO_BIN_EXE_readwyn"));
    // SAFETY: the program loads as data: none of its code runs.
    let module = unsafe {
        LoadLibraryExW(
            &program,
            None,
            LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE,
        )
    }
    .expect("readwyn.exe loads as data");
    // SAFETY: `module` stays loaded until the `FreeLibrary` below, and the resource is
    // `size` bytes long.
    let manifest = unsafe {
        let found = FindResourceW(Some(module), id_1(), RT_MANIFEST);
        assert!(!found.is_invalid(), "readwyn.exe has no manifest");
        let size = SizeofResource(Some(module), found) as usize;
        let data = LoadResource(Some(module), found).expect("the manifest loads");
        std::slice::from_raw_parts(LockResource(data).cast::<u8>(), size).to_vec()
    };
    // SAFETY: as above.
    let icon = unsafe { FindResourceW(Some(module), id_1(), RT_GROUP_ICON) };
    // SAFETY: nothing of the module is used after this.
    unsafe { FreeLibrary(module) }.expect("readwyn.exe unloads");
    assert!(
        manifest == MANIFEST,
        "the manifest of readwyn.exe is not windows/app/readwyn.manifest"
    );
    assert!(!icon.is_invalid(), "readwyn.exe has no icon 1");
}
