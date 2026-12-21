use ryn_http::{FakeHttp, Method, Response};

use super::*;

const CAR: &[u8] = b"the compiled icon of the accent";

fn sha() -> &'static str {
    Box::leak(ryn_hash::sha256_hex(CAR).into_boxed_str())
}

fn file() -> IconFile {
    IconFile {
        accent: "mint",
        size: CAR.len() as u64,
        sha256: sha(),
    }
}

/// A folder with the program of the app, as `Contents/Helpers/readwyn-icon`.
fn program(dir: &Path, app: &str) -> PathBuf {
    let helpers = dir.join(app).join("Contents/Helpers");
    fs::create_dir_all(&helpers).expect("folder");
    let program = helpers.join(PROGRAM);
    fs::write(&program, b"program").expect("program");
    program
}

fn server() -> FakeHttp {
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        &format!("https://downloads.readwyn.com/icons/{}", sha()),
        Response::new(200, CAR.to_vec()),
    );
    http
}

#[test]
fn the_server_names_each_icon_by_its_hash() {
    assert_eq!(
        file().url(),
        format!("https://downloads.readwyn.com/icons/{}", sha())
    );
}

#[test]
fn the_table_has_each_accent_but_cobalt() {
    assert!(file_of(Accent::Cobalt).is_none());
    for accent in &Accent::ALL[1..] {
        let file = file_of(*accent).expect("an icon");
        assert_eq!(file.sha256.len(), 64, "{accent:?}");
        assert!(file.size > 100_000, "{accent:?}");
    }
}

#[test]
fn a_helper_is_ready_only_when_its_icon_is_on_this_computer() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let program = program(dir.path(), "Readwyn.app");
    assert_eq!(ready(&folder, Accent::Mint, &file(), &program), Ok(None));
    // A part of the icon is not the icon.
    let car = folder.join("Readwyn Mint.app/Contents/Resources/Assets.car");
    fs::create_dir_all(car.parent().expect("folder")).expect("folder");
    fs::write(&car, &CAR[..4]).expect("part");
    assert_eq!(ready(&folder, Accent::Mint, &file(), &program), Ok(None));
}

// The helper is a symbolic link to the program: Windows does not make one.
#[cfg(unix)]
#[test]
fn the_download_makes_the_helper_with_a_link_to_the_program_of_the_app() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let program = program(dir.path(), "Readwyn.app");
    let http = server();
    let helper = fetch(&http, &folder, Accent::Mint, &file(), &program).expect("helper");
    assert_eq!(helper, folder.join("Readwyn Mint.app"));
    let contents = helper.join("Contents");
    assert_eq!(
        fs::read(contents.join("Resources/Assets.car")).expect("car"),
        CAR
    );
    assert_eq!(
        fs::read_link(contents.join("MacOS/readwyn-icon")).expect("link"),
        program
    );
    let plist = fs::read_to_string(contents.join("Info.plist")).expect("plist");
    for part in [
        "<key>CFBundleExecutable</key>\n\t<string>readwyn-icon</string>",
        "<key>CFBundleIconName</key>\n\t<string>Readwyn</string>",
        "<string>com.readwyn.Readwyn.icon.mint</string>",
        "<string>Readwyn Mint</string>",
        "<key>CFBundlePackageType</key>\n\t<string>APPL</string>",
        "<key>LSBackgroundOnly</key>\n\t<true/>",
    ] {
        assert!(plist.contains(part), "{part}\n{plist}");
    }
    assert!(!plist.contains('@'), "{plist}");
    // Only the helper and the lock of the downloads stay: no folder of the download, and no
    // lock in the helper.
    let mut names: Vec<String> = fs::read_dir(&folder)
        .expect("folder")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(
        names,
        [
            "Readwyn Mint.app",
            "Readwyn Mint.app.new.download.lock",
            downloads::LOCK
        ]
    );
    assert!(!helper.join(downloads::LOCK).exists());
    assert_eq!(
        ready(&folder, Accent::Mint, &file(), &program),
        Ok(Some(helper))
    );
    // A helper that is ready downloads nothing.
    fetch(&http, &folder, Accent::Mint, &file(), &program).expect("again");
    assert_eq!(http.requests().len(), 1);
}

// The helper is a symbolic link to the program: Windows does not make one.
#[cfg(unix)]
#[test]
fn a_helper_links_to_the_program_of_the_app_where_it_is_now() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let old = program(dir.path(), "Readwyn.app");
    let helper = fetch(&server(), &folder, Accent::Mint, &file(), &old).expect("helper");
    let moved = program(dir.path(), "Apps/Readwyn.app");
    assert_eq!(
        ready(&folder, Accent::Mint, &file(), &moved),
        Ok(Some(helper.clone()))
    );
    assert_eq!(
        fs::read_link(helper.join("Contents/MacOS/readwyn-icon")).expect("link"),
        moved
    );
    // A missing Info.plist comes back.
    fs::remove_file(helper.join("Contents/Info.plist")).expect("remove");
    ready(&folder, Accent::Mint, &file(), &moved).expect("ready");
    assert!(helper.join("Contents/Info.plist").is_file());
}

// The helper is a symbolic link to the program: Windows does not make one.
#[cfg(unix)]
#[test]
fn a_new_icon_of_the_accent_replaces_the_helper() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let program = program(dir.path(), "Readwyn.app");
    let old = folder.join("Readwyn Mint.app/Contents/Resources/Assets.car");
    fs::create_dir_all(old.parent().expect("folder")).expect("folder");
    fs::write(&old, b"an older icon of another size").expect("old");
    let helper = fetch(&server(), &folder, Accent::Mint, &file(), &program).expect("helper");
    assert_eq!(
        fs::read(helper.join("Contents/Resources/Assets.car")).expect("car"),
        CAR
    );
}

#[test]
fn a_failed_download_makes_no_helper() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let program = program(dir.path(), "Readwyn.app");
    // The server sends other bytes of the same size.
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        "https://downloads.readwyn.com/icons/",
        Response::new(200, vec![b'x'; CAR.len()]),
    );
    assert!(fetch(&http, &folder, Accent::Mint, &file(), &program).is_err());
    assert_eq!(ready(&folder, Accent::Mint, &file(), &program), Ok(None));
    // Offline: the fake answers 404 without a route.
    assert!(fetch(&FakeHttp::new(), &folder, Accent::Mint, &file(), &program).is_err());
    assert!(!folder.join("Readwyn Mint.app").exists());
}

#[test]
fn an_app_without_the_program_makes_no_helper() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let program = dir.path().join("readwyn-icon");
    assert!(fetch(&server(), &folder, Accent::Mint, &file(), &program).is_err());
    assert!(!folder.join("Readwyn Mint.app").exists());
}

// The helper is a symbolic link to the program: Windows does not make one.
#[cfg(unix)]
#[test]
fn sec_an_icon_of_the_pinned_size_with_other_bytes_is_not_ready_and_is_downloaded_again() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let program = program(dir.path(), "Readwyn.app");
    let car = folder.join("Readwyn Mint.app/Contents/Resources/Assets.car");
    fs::create_dir_all(car.parent().expect("folder")).expect("folder");
    let other = vec![b'x'; CAR.len()];
    fs::write(&car, &other).expect("other bytes");
    assert_eq!(ready(&folder, Accent::Mint, &file(), &program), Ok(None));
    let http = server();
    fetch(&http, &folder, Accent::Mint, &file(), &program).expect("helper");
    assert_eq!(fs::read(&car).expect("car"), CAR);
    assert_eq!(http.requests().len(), 1);
}

/// An error of a fault of the computer gives the message of the fault, not the words of the
/// system (`docs/storage.md`, "Faults of the computer").
#[test]
fn a_fault_of_the_computer_gives_its_message() {
    let error = io::Error::from(io::ErrorKind::StorageFull);
    assert_eq!(
        failed("write", Path::new("/tmp/Info.plist"), error),
        ryn_api::fault::Fault::DiskFull.message()
    );
}

/// A write of the Info.plist that a stop left goes with the sweep of the start; the helper
/// stays.
#[test]
fn the_sweep_removes_a_stopped_write_in_a_helper() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Accent Icons");
    let contents = folder.join("Readwyn Mint.app/Contents");
    fs::create_dir_all(&contents).expect("folder");
    fs::write(contents.join("Info.plist"), b"plist").expect("plist");
    // A process ID that no process has.
    let stopped = contents.join(".Info.plist.2147483000-1.tmp");
    fs::write(&stopped, b"pl").expect("temporary");
    sweep(&folder);
    assert!(!stopped.exists());
    assert!(contents.join("Info.plist").exists());
}

/// The folder of the link goes only under the helper, which is there: a helper whose folder
/// went away gets no new folder under its old name.
#[test]
fn a_helper_that_went_away_gets_no_new_folder() {
    let dir = tempfile::tempdir().expect("dir");
    let program = program(dir.path(), "Readwyn.app");
    let helper = dir.path().join("gone").join("Readwyn Mint.app");
    assert!(link_folder(&helper).is_err());
    assert!(!dir.path().join("gone").exists());
    let _ = program;
}
