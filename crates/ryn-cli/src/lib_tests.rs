use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| (*a).to_owned()).collect()
}

#[test]
fn the_program_runs_as_the_cli_by_its_name_or_by_the_first_argument() {
    assert!(wanted(&args(&["/usr/bin/readwyn-cli", "books"])));
    assert!(wanted(&args(&["readwyn-cli"])));
    assert!(wanted(&args(&[
        r"C:\Program Files\Readwyn\readwyn-cli.exe"
    ])));
    assert!(wanted(&args(&["readwyn", "--cli", "books"])));
    assert!(!wanted(&args(&["readwyn"])));
    assert!(!wanted(&args(&["readwyn", "book.epub"])));
    assert!(!wanted(&args(&["readwyn", "--server"])));
    // Only the first argument: a file named --cli later is a file of the app.
    assert!(!wanted(&args(&["readwyn", "a.epub", "--cli"])));
}

#[test]
fn the_command_drops_the_program_and_the_cli_flag() {
    assert_eq!(
        command_args(args(&["readwyn", "--cli", "books"])),
        args(&["books"])
    );
    assert_eq!(
        command_args(args(&["readwyn-cli", "books", "--cli"])),
        args(&["books", "--cli"])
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

/// A wrong command line, the help, and the version answer without the libraries: they do not
/// start a server or wait for the app.
#[test]
fn a_wrong_command_line_needs_no_libraries() {
    assert!(needs_no_backend(&args(&["nosuch"])));
    assert!(needs_no_backend(&args(&["books", "--nosuch"])));
    assert!(needs_no_backend(&args(&["book", "show"])));
    assert!(needs_no_backend(&args(&["help"])));
    assert!(needs_no_backend(&args(&["version"])));
    assert!(needs_no_backend(&args(&["books", "--help"])));
    assert!(!needs_no_backend(&args(&["books"])));
    assert!(!needs_no_backend(&args(&["book", "show", "1"])));
}

/// The command host starts the app only with files and links of Readwyn: a word of a call
/// never starts the program in another role.
#[test]
fn the_app_starts_only_with_files_and_links_of_readwyn() {
    assert!(app_url("file:///home/a/Moby-Dick.epub"));
    assert!(app_url("readwyn://server/pair"));
    assert!(!app_url("--cli-host"));
    assert!(!app_url("--server"));
    assert!(!app_url("-n"));
    assert!(!app_url("https://example.com/book.epub"));
}

/// On a Mac, the command host runs under the path of the link `/usr/local/bin/readwyn-cli`. A
/// start of that link would run the command line again, and no window would open.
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
