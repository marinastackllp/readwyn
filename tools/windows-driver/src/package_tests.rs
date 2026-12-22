use super::*;

#[test]
fn the_downloads_are_pinned_and_checked_before_they_are_used() {
    let script = fetch_script();
    assert!(script.contains(ORT_SHA256), "{script}");
    assert!(script.contains(SDK_SHA256), "{script}");
    assert!(script.contains("sha256sum -c"), "{script}");
    assert!(
        script.contains("runtimes/win-x64/native/onnxruntime.dll"),
        "{script}"
    );
    assert!(script.contains(&format!("'{SDK_BIN}/*'")), "{script}");
}

#[test]
fn the_vm_gets_the_app_and_the_command_line_program() {
    let programs = programs();
    assert!(
        programs[0].ends_with("/release/readwyn.exe"),
        "{programs:?}"
    );
    // `CLI` of `tools/make-windows-packages/src/stage.rs`.
    assert!(
        programs[1].ends_with("/release/readwyn-cli.exe"),
        "{programs:?}"
    );
}

#[test]
fn the_package_takes_onnx_runtime_where_the_packager_looks() {
    // `ONNXRUNTIME_DIR` of `tools/make-windows-packages/src/stage.rs`.
    assert_eq!(ort_dir(), "/work/readwyn/.tools/windows/onnxruntime");
}

#[test]
fn the_build_leaves_out_espeak_only_without_listening() {
    let with = build_command(true);
    assert!(with.contains("'espeak-build'"), "{with}");
    assert!(with.contains("'ryn-make-windows-packages'"), "{with}");
    assert!(with.contains("'ryn-cli-launcher'"), "{with}");
    assert!(with.contains("+crt-static"), "{with}");
    assert!(!build_command(false).contains("'espeak-build'"));
    // The app is compiled with the build that About Readwyn shows.
    assert!(with.contains("export READWYN_BUILD="), "{with}");
    // A step that fails ends the job.
    assert!(with.contains(") || exit $?"), "{with}");
}

#[test]
fn the_vm_packs_with_the_release_program_and_the_tools_of_the_container() {
    let script = pack_script(&["--test".to_owned()]);
    assert!(
        script.contains(r"$env:CARGO_TARGET_DIR = 'C:\var\target-windows\x86_64-pc-windows-msvc'"),
        "{script}"
    );
    assert!(
        script.contains(
            "READWYN_WINDOWS_SDK_BIN = 'C:\\var\\cache\\readwyn-windows\\sdk-buildtools-"
        ),
        "{script}"
    );
    assert!(
        script.contains(r"C:\var\target-windows-static\x86_64-pc-windows-msvc\release\ryn-make-windows-packages.exe"),
        "{script}"
    );
    assert!(script.contains("'--test'"), "{script}");
}
