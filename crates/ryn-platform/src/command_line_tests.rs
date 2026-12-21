use super::*;

/// A folder with an app bundle whose program is a link to `Contents/MacOS/readwyn`, as
/// `tools/make-app` makes it.
fn bundle(dir: &Path) -> (PathBuf, PathBuf) {
    let contents = dir.join("Readwyn.app/Contents");
    std::fs::create_dir_all(contents.join("MacOS")).unwrap();
    std::fs::create_dir_all(contents.join("Helpers")).unwrap();
    let exe = contents.join("MacOS/readwyn");
    std::fs::write(&exe, b"app").unwrap();
    let program = contents.join("Helpers/readwyn-cli");
    std::os::unix::fs::symlink("../MacOS/readwyn", &program).unwrap();
    (exe, program)
}

#[test]
fn the_program_is_in_the_helpers_of_the_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let (exe, program) = bundle(dir.path());
    assert_eq!(program_of(&exe), Some(program));
    // A build of cargo has no bundle, and a bundle without the program has no program.
    assert_eq!(program_of(Path::new("/work/target/debug/readwyn")), None);
    std::fs::remove_file(dir.path().join("Readwyn.app/Contents/Helpers/readwyn-cli")).unwrap();
    assert_eq!(program_of(&exe), None);
}

#[test]
fn the_link_is_installed_only_if_it_leads_to_this_app() {
    let dir = tempfile::tempdir().unwrap();
    let (_, program) = bundle(dir.path());
    let link = dir.path().join("bin/readwyn-cli");
    assert_eq!(state_of(&link, &program), CommandLineState::Missing);
    std::fs::create_dir_all(dir.path().join("bin")).unwrap();
    std::os::unix::fs::symlink(&program, &link).unwrap();
    assert_eq!(state_of(&link, &program), CommandLineState::Installed);
    // A link to a copy of the app that was deleted.
    std::fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(
        dir.path().join("Old.app/Contents/Helpers/readwyn-cli"),
        &link,
    )
    .unwrap();
    assert_eq!(state_of(&link, &program), CommandLineState::Other);
    // Another program of the same name.
    std::fs::remove_file(&link).unwrap();
    std::fs::write(&link, b"other").unwrap();
    assert_eq!(state_of(&link, &program), CommandLineState::Other);
}

#[test]
fn the_script_makes_the_folder_and_the_link_as_an_administrator() {
    let script = install_script(
        Path::new("/Applications/Readwyn.app/Contents/Helpers/readwyn-cli"),
        Path::new("/usr/local/bin/readwyn-cli"),
    );
    assert_eq!(
        script,
        "do shell script \"/bin/mkdir -p /usr/local/bin && /bin/ln -sf \
         /Applications/Readwyn.app/Contents/Helpers/readwyn-cli /usr/local/bin/readwyn-cli\" \
         with administrator privileges"
    );
}

/// A quote or a backslash in the path of the app stays inside the string of AppleScript and
/// inside one word of the shell.
#[test]
fn a_quote_in_the_path_stays_inside_the_script() {
    let script = install_script(
        Path::new("/Users/a/Kid's \"Books\"\\Readwyn.app/Contents/Helpers/readwyn-cli"),
        Path::new("/usr/local/bin/readwyn-cli"),
    );
    assert!(
        script.contains(
            r#"'/Users/a/Kid'\\''s \"Books\"\\Readwyn.app/Contents/Helpers/readwyn-cli'"#
        ),
        "{script}"
    );
}

#[test]
fn a_cancelled_dialog_is_no_error() {
    assert!(cancelled("0:96: execution error: User canceled. (-128)\n"));
    assert!(!cancelled(
        "0:96: execution error: ln: /usr/local/bin: Read-only file system (1)\n"
    ));
}

#[test]
fn a_build_outside_a_mac_bundle_has_no_command_line_group() {
    assert_eq!(status(false).unwrap(), None);
}
