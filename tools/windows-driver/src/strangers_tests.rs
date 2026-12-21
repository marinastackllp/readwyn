use super::*;

/// A folder of the private files in the Windows VM, for the scripts of the tests.
const PRIVATE_IN_VM: &str = r"C:\work\readwyn-private\abc";

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

#[test]
fn a_code_is_letters_digits_and_dashes() {
    assert!(valid_code("r2-windows-1").is_ok());
    assert!(valid_code("").is_err());
    assert!(valid_code("a b").is_err());
    assert!(valid_code("../x").is_err());
}

#[test]
fn only_a_seat_builds_and_only_free_ends_the_lease() {
    assert!(builds(&words("seat w-1 /tmp/out")));
    assert!(!builds(&words("act readwyn-win-1 /tmp/s.png move 1 2")));
    assert!(!builds(&words("free w-1")));
    assert!(releases(&words("strangers free w-1")));
    assert!(!releases(&words("strangers seat w-1 /tmp/out")));
    assert!(!releases(&words("shot")));
}

#[test]
fn the_books_of_the_strangers_go_to_the_documents_and_the_downloads_of_the_user() {
    let books = books().unwrap();
    assert_eq!(books.len(), 22);
    for (folder, _) in &books {
        assert!(windows_folder(folder).is_some(), "{folder}");
    }
    // The books come from the folder of the private files in the VM, never from the tree.
    let script = home_script(PRIVATE_IN_VM).unwrap();
    assert!(
        script.contains(
            r"Copy-Item -Force -LiteralPath 'C:\work\readwyn-private\abc\corpus\azw3\dracula-pg345.azw3' -Destination 'C:\Users\readwyn\Documents\Books'"
        ),
        "{script}"
    );
    assert!(
        script.contains(
            r"Copy-Item -Force -LiteralPath 'C:\work\readwyn-private\abc\corpus\comics\the-lantern-keeper-1.cbz' -Destination 'C:\Users\readwyn\Downloads'"
        ),
        "{script}"
    );
    assert!(!script.contains(r"'C:\work\readwyn\corpus"), "{script}");
    // Each folder is made once, before the copies.
    let make = r"New-Item -ItemType Directory -Force -Path 'C:\Users\readwyn\Documents\Books'";
    assert_eq!(script.matches(make).count(), 1);
    assert!(script.find(make) < script.find("Copy-Item"));
    // Each book is a private file: without the private files, this part skips.
    for (_, file) in &books {
        let Some(book) = ryn_test_rules::private::file(file) else {
            return;
        };
        assert!(book.is_file(), "{file}");
    }
}

#[test]
fn a_seat_blocks_the_website_and_the_repository_and_free_unblocks_them() {
    let seat = home_script(PRIVATE_IN_VM).unwrap();
    for host in BLOCKED {
        assert!(
            seat.contains(&format!("'0.0.0.0 {host} {MARK}'")),
            "{host}: {seat}"
        );
        assert!(seat.contains(&format!("':: {host} {MARK}'")), "{host}");
    }
    let free = free_script();
    // `free` keeps every line but those of the seat, and adds none.
    assert!(
        free.contains("-not $_.EndsWith('# readwyn strangers')"),
        "{free}"
    );
    assert!(free.contains("$added = @()"), "{free}");
    assert!(!free.contains("0.0.0.0"), "{free}");
}

#[test]
fn a_seat_hides_the_tree_and_the_private_files_from_the_user_and_free_shows_them_again() {
    let folders = r"foreach ($path in 'C:\work\readwyn', 'C:\work\readwyn-private') {";
    let seat = home_script(PRIVATE_IN_VM).unwrap();
    assert!(seat.contains(folders), "{seat}");
    assert!(
        seat.contains("& icacls.exe $path /deny 'readwyn:(OI)(CI)(RX)'"),
        "{seat}"
    );
    assert!(seat.contains("-bor [IO.FileAttributes]'Hidden, System'"));
    let free = free_script();
    assert!(free.contains(folders), "{free}");
    assert!(
        free.contains("& icacls.exe $path /remove:d 'readwyn'"),
        "{free}"
    );
    assert!(free.contains("-band (-bnot [IO.FileAttributes]'Hidden, System')"));
}

#[test]
fn no_script_of_a_seat_deletes_a_file() {
    for script in [home_script(PRIVATE_IN_VM).unwrap(), free_script()] {
        assert!(!script.contains("Remove-Item"), "{script}");
        assert!(!script.contains("__"), "{script}");
    }
}

#[test]
fn the_app_installs_from_the_test_package_for_the_user_of_the_session() {
    let line = install_command();
    let script = line
        .strip_prefix(r#"powershell -NoProfile -NonInteractive -Command ""#)
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or_else(|| panic!("{line}"));
    assert!(script.contains(r"Get-ChildItem -LiteralPath 'C:\work\package' -Filter '*-test.msix'"));
    assert!(script.contains("Add-AppxPackage -Path $package.FullName"));
    // A line of `cmd.exe` would change `"` and `%`.
    assert!(!script.contains('"') && !script.contains('%'), "{script}");
}

#[test]
fn the_screen_of_a_seat_is_the_screen_of_the_strangers() {
    assert!(
        display_command().ends_with(r"\ryn-win-session.exe do display 1280 800"),
        "{}",
        display_command()
    );
}

#[test]
fn a_seat_file_names_the_kind_the_vm_the_remote_and_the_record() {
    let seat = seat_json("readwyn-win-1", "remote-a", Path::new("/r/w-1"));
    assert_eq!(
        seat,
        json!({"kind": "windows", "vm": "readwyn-win-1", "remote": "remote-a", "out": "/r/w-1"})
    );
}

#[test]
fn a_vm_that_is_the_seat_of_another_code_is_not_seated_again() {
    let dir = std::env::temp_dir().join(format!("ryn-windows-seats-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let write = |name: &str, seat: Value| {
        std::fs::write(dir.join(name), seat.to_string()).unwrap();
    };
    write(
        "w-1.json",
        seat_json("readwyn-win-1", "remote-a", Path::new("/r")),
    );
    let mut freed = seat_json("readwyn-win-2", "remote-a", Path::new("/r"));
    freed["freed"] = json!(true);
    write("w-2.json", freed);
    write(
        "l-1.json",
        json!({"vm": "readwyn-win-3", "remote": "remote-a", "out": "/r"}),
    );
    assert_eq!(
        seat_of_vm(&dir, "remote-a", "readwyn-win-1").as_deref(),
        Some("w-1")
    );
    assert_eq!(seat_of_vm(&dir, "remote-b", "readwyn-win-1"), None);
    // A freed seat and a Linux seat hold no Windows VM.
    assert_eq!(seat_of_vm(&dir, "remote-a", "readwyn-win-2"), None);
    assert_eq!(seat_of_vm(&dir, "remote-a", "readwyn-win-3"), None);
    assert_eq!(
        seat_of_vm(&dir.join("none"), "remote-a", "readwyn-win-1"),
        None
    );
}
