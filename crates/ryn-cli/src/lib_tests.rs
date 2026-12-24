use super::*;

fn program_args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| (*a).to_owned()).collect()
}

#[test]
fn the_program_runs_as_the_cli_by_its_name_or_by_the_first_argument() {
    assert!(wanted(&program_args(&["/usr/bin/readwyn-cli", "books"])));
    assert!(wanted(&program_args(&["readwyn-cli"])));
    assert!(wanted(&program_args(&[
        r"C:\Program Files\Readwyn\readwyn-cli.exe"
    ])));
    assert!(wanted(&program_args(&["readwyn", "--cli", "books"])));
    assert!(!wanted(&program_args(&["readwyn"])));
    assert!(!wanted(&program_args(&["readwyn", "book.epub"])));
    assert!(!wanted(&program_args(&["readwyn", "--server"])));
    assert!(!wanted(&program_args(&["readwyn", "a.epub", "--cli"])));
}

#[test]
fn the_command_drops_the_program_and_the_cli_flag() {
    assert_eq!(
        command_args(program_args(&["readwyn", "--cli", "books"])),
        program_args(&["books"])
    );
    assert_eq!(
        command_args(program_args(&["readwyn-cli", "books", "--cli"])),
        program_args(&["books", "--cli"])
    );
}

#[test]
fn the_app_starts_through_open_inside_a_bundle() {
    let command = app_command(Path::new(
        "/Applications/Readwyn.app/Contents/MacOS/readwyn",
    ));
    if Path::new("/usr/bin/open").exists() {
        assert_eq!(command.get_program(), "/usr/bin/open");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["-a", "/Applications/Readwyn.app"]);
    }
    let plain = app_command(Path::new("/usr/bin/readwyn"));
    assert_eq!(plain.get_program(), "/usr/bin/readwyn");
}

#[test]
fn a_wrong_command_line_needs_no_libraries() {
    assert!(commands::needs_no_library(&args(&["nosuch"])));
    assert!(commands::needs_no_library(&args(&["books", "--nosuch"])));
    assert!(commands::needs_no_library(&args(&["book", "show"])));
    assert!(commands::needs_no_library(&args(&["help"])));
    assert!(commands::needs_no_library(&args(&["version"])));
    assert!(commands::needs_no_library(&args(&["books", "--help"])));
    assert!(!commands::needs_no_library(&args(&["books"])));
    assert!(!commands::needs_no_library(&args(&["book", "show", "1"])));
}

#[test]
fn host_stop_is_known_after_the_options_of_every_command() {
    for line in [
        &["host", "stop"][..],
        &["--library", "Work", "host", "stop"],
        &["-l", "Work", "host", "stop"],
        &["--library=Work", "--pretty", "host", "stop"],
        &["host", "--library", "Work", "stop"],
    ] {
        assert!(commands::stops_the_host(&args(line)), "{line:?}");
    }
    for line in [
        &["book", "search", "12", "host", "stop"][..],
        &["--library", "host", "stop"],
    ] {
        assert!(!commands::stops_the_host(&args(line)), "{line:?}");
    }
}

#[test]
fn a_help_option_after_two_dashes_is_text_of_a_command_that_needs_the_libraries() {
    for line in [
        &["book", "search", "12", "--", "--help"][..],
        &["book", "review", "3", "--", "-h"],
    ] {
        assert!(!commands::needs_no_library(&args(line)), "{line:?}");
    }
}

#[test]
fn the_app_starts_only_with_files_and_links_of_readwyn() {
    assert!(app_url("file:///home/a/Moby-Dick.epub"));
    assert!(app_url("readwyn://server/pair"));
    assert!(!app_url("--cli-host"));
    assert!(!app_url("--server"));
    assert!(!app_url("-n"));
    assert!(!app_url("https://example.com/book.epub"));
}

#[cfg(unix)]
#[test]
fn the_app_starts_from_a_link_to_the_command_line_program() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    let bundle = root.join("Readwyn.app");
    let app = bundle.join("Contents/MacOS/readwyn");
    let helper = bundle.join("Contents/Helpers/readwyn-cli");
    let link = root.join("bin/readwyn-cli");
    for file in [&app, &helper, &link] {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    }
    std::fs::write(&app, "").unwrap();
    symlink("../MacOS/readwyn", &helper).unwrap();
    symlink(&helper, &link).unwrap();
    let command = app_command(&link);
    if Path::new("/usr/bin/open").exists() {
        assert_eq!(command.get_program(), "/usr/bin/open");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, [std::ffi::OsStr::new("-a"), bundle.as_os_str()]);
    } else {
        assert_eq!(command.get_program(), app.as_os_str());
    }
}
