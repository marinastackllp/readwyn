use std::backtrace::Backtrace;
use std::fmt;

use super::*;

fn about() -> About {
    About {
        process: "app",
        version: "0.1.0",
        build: Some("2026.11.171200".to_owned()),
        image: Some(Image {
            load_address: 0x1_0280_4000,
            uuid: Some([
                0x0b, 0x1f, 0x2a, 0x3b, 0x4c, 0x5d, 0x6e, 0x7f, 0x80, 0x91, 0xa2, 0xb3, 0xc4, 0xd5,
                0xe6, 0xf7,
            ]),
        }),
    }
}

fn panic_at(time: i64, message: &str) -> Panic {
    Panic::new(
        message,
        "crates/ryn-ui/src/reader/layout.rs:120:17".to_owned(),
        "main".to_owned(),
        time,
        Backtrace::disabled(),
    )
}

/// 2026-11-17 12:00:00 UTC.
const NOON: i64 = 1_794_916_800;

#[test]
fn an_abort_writes_the_panic_of_its_own_thread_soon_after_it() {
    assert!(abort_follows(7, 100, 7, 100));
    assert!(abort_follows(7, 100, 7, 100 + ABORT_WINDOW));
    assert!(!abort_follows(7, 100, 8, 100), "another thread aborts");
    // The panic did not close the process: a `catch_unwind` caught it, or it ended only
    // its own thread.
    assert!(!abort_follows(7, 100, 7, 101 + ABORT_WINDOW));
    assert!(!abort_follows(7, 100, 7, 99), "a clock that goes back");
}

#[test]
fn the_report_gives_the_panic_the_version_and_what_atos_needs() {
    let text = report_text(&about(), &[&panic_at(NOON, "index out of bounds")]);
    for line in [
        "Readwyn closed unexpectedly.",
        "Process: app",
        "Version: 0.1.0 (2026.11.171200)",
        "Load address: 0x102804000",
        "UUID: 0B1F2A3B-4C5D-6E7F-8091-A2B3C4D5E6F7",
        "Time: 2026-11-17T12:00:00Z",
        "Thread: main",
        "Location: crates/ryn-ui/src/reader/layout.rs:120:17",
        "Message: index out of bounds",
        "Backtrace:",
    ] {
        assert!(text.contains(line), "{line:?} is missing from:\n{text}");
    }
    assert!(text.contains(&format!("Architecture: {}", std::env::consts::ARCH)));
}

#[test]
fn a_report_without_a_bundle_or_an_image_says_so() {
    let about = About {
        build: None,
        image: None,
        ..about()
    };
    let text = report_text(&about, &[&panic_at(NOON, "boom")]);
    assert!(text.contains("Version: 0.1.0\n"), "{text}");
    assert!(text.contains("Load address: unknown"), "{text}");
    assert!(text.contains("UUID: unknown"), "{text}");
}

#[test]
fn the_report_gives_an_earlier_panic_of_the_thread_first() {
    let first = panic_at(NOON, "the first one");
    let second = panic_at(NOON + 1, "panic in a function that cannot unwind");
    let text = report_text(&about(), &[&first, &second]);
    let one = text.find("Message: the first one").unwrap();
    let two = text
        .find("Message: panic in a function that cannot unwind")
        .unwrap();
    assert!(one < two, "{text}");
    assert!(text.contains("Time: 2026-11-17T12:00:01Z"), "{text}");
}

#[test]
fn a_long_message_stays_within_its_limit() {
    let long = "é".repeat(MESSAGE_LIMIT);
    let panic = panic_at(NOON, &long);
    assert!(panic.message.len() <= MESSAGE_LIMIT);
    assert!(panic.message.ends_with('…'), "the cut is marked");
    let text = report_text(&about(), &[&panic]);
    assert!(text.len() < MESSAGE_LIMIT + 2048, "{}", text.len());
}

/// A value whose text never ends before the writer stops it.
struct Endless;

impl fmt::Display for Endless {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for _ in 0..1_000_000 {
            f.write_str("frame ")?;
        }
        Ok(())
    }
}

#[test]
fn a_long_text_stops_at_its_limit_and_says_so() {
    let text = bounded(&Endless, 100);
    assert!(text.len() <= 100 + "\n[cut]".len(), "{}", text.len());
    assert!(text.starts_with("frame frame"));
    assert!(text.ends_with("\n[cut]"));
    assert_eq!(bounded(&"short", 100), "short");
}

#[test]
fn a_cut_keeps_whole_characters() {
    let text = bounded(&"ab€", 4);
    assert_eq!(text, "ab\n[cut]");
}

#[test]
fn report_names_sort_by_time() {
    let name = report_name("app", NOON, 4321);
    assert_eq!(name, "readwyn-2026-11-17-120000-app-4321.txt");
    assert!(is_report_name(&name));
    assert!(report_name("server", NOON + 1, 1) > report_name("app", NOON, 99_999));
    assert!(!is_report_name("dismissed"));
    assert!(!is_report_name(".DS_Store"));
    assert!(!is_report_name("readwyn-notes.md"));
}

#[test]
fn write_report_makes_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("Crash Reports");
    write_report(&folder, "readwyn-2026-11-17-120000-app-1.txt", "text");
    assert_eq!(
        fs::read_to_string(folder.join("readwyn-2026-11-17-120000-app-1.txt")).unwrap(),
        "text"
    );
}

#[test]
fn without_a_folder_no_report_is_pending() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    assert_eq!(pending(&paths).unwrap(), None);
}

#[test]
fn the_newest_report_is_pending_until_it_is_dismissed() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    let older = report_name("server", NOON, 10);
    let newer = report_name("app", NOON + 60, 11);
    write_report(&folder, &older, "older");
    write_report(&folder, &newer, "newer");
    fs::write(folder.join(".DS_Store"), "").unwrap();

    let report = pending(&paths).unwrap().unwrap();
    assert_eq!(report.path, folder.join(&newer));

    dismiss(&paths, &report).unwrap();
    assert_eq!(
        pending(&paths).unwrap(),
        None,
        "the older one is dismissed too"
    );
    // The reports stay on disk for the user.
    assert!(folder.join(&older).exists());
    assert!(folder.join(&newer).exists());

    let later = report_name("app", NOON + 120, 12);
    write_report(&folder, &later, "later");
    assert_eq!(pending(&paths).unwrap().unwrap().path, folder.join(&later));
}

#[test]
fn dismissing_an_older_report_keeps_a_newer_one_pending() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    let older = report_name("app", NOON, 1);
    let newer = report_name("app", NOON + 5, 2);
    write_report(&folder, &newer, "newer");
    dismiss(
        &paths,
        &CrashReport {
            path: folder.join(&newer),
        },
    )
    .unwrap();
    // A report that showed before cannot become pending again.
    write_report(&folder, &older, "older");
    assert_eq!(pending(&paths).unwrap(), None);
    let newest = report_name("app", NOON + 9, 3);
    write_report(&folder, &newest, "newest");
    dismiss(
        &paths,
        &CrashReport {
            path: folder.join(&older),
        },
    )
    .unwrap();
    assert_eq!(pending(&paths).unwrap().unwrap().path, folder.join(&newest));
}

#[test]
fn a_dismissal_keeps_only_the_newest_reports() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let folder = paths.crash_reports_folder();
    for i in 0..KEPT_REPORTS + 5 {
        write_report(&folder, &report_name("app", NOON + i as i64, 1), "r");
    }
    fs::write(folder.join("notes.txt"), "the user's own file").unwrap();
    let report = pending(&paths).unwrap().unwrap();
    dismiss(&paths, &report).unwrap();
    let mut left: Vec<String> = fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| is_report_name(name))
        .collect();
    left.sort();
    assert_eq!(left.len(), KEPT_REPORTS);
    assert_eq!(left[0], report_name("app", NOON + 5, 1));
    assert!(folder.join("notes.txt").exists());
}

#[test]
fn a_report_outside_the_folder_is_not_dismissed() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let error = dismiss(
        &paths,
        &CrashReport {
            path: dir.path().join("elsewhere.txt"),
        },
    )
    .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
}

#[cfg(target_os = "macos")]
#[test]
fn the_main_image_has_a_load_address_and_a_uuid() {
    let image = main_image().unwrap();
    assert!(
        image.load_address >= 0x1_0000_0000,
        "{:#x}",
        image.load_address
    );
    assert!(image.uuid.is_some());
}

// The hook itself: each test runs `child` in a new process of this test binary, because
// the hook is global and a panic that closes the process ends the child.

const CHILD: &str = "RYN_CRASH_TEST_CHILD";
const CHILD_HOME: &str = "RYN_CRASH_TEST_HOME";

fn run_child(case: &str) -> (tempfile::TempDir, Paths, std::process::Output) {
    let dir = tempfile::tempdir().unwrap();
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "crash::tests::child", "--nocapture"])
        .env(CHILD, case)
        .env(CHILD_HOME, dir.path())
        .output()
        .unwrap();
    let paths = Paths::for_home(dir.path());
    (dir, paths, output)
}

fn reports(paths: &Paths) -> Vec<String> {
    // Windows keeps the report of an abort as a pending file until the next start.
    #[cfg(windows)]
    super::abort::promote(&paths.crash_reports_folder());
    report_names(&paths.crash_reports_folder()).unwrap()
}

extern "C" fn callback_of_the_system() {
    panic!("a panic in a callback");
}

/// The body of each child process.
#[test]
fn child() {
    let (Some(case), Some(home)) = (std::env::var_os(CHILD), std::env::var_os(CHILD_HOME)) else {
        return;
    };
    // `install` takes the thread that calls it as the main thread.
    install(&Paths::for_home(Path::new(&home)), about());
    match case.to_str().unwrap() {
        "main" => panic!("a panic on the main thread"),
        "caught" => {
            let caught = std::thread::spawn(|| {
                std::panic::catch_unwind(|| panic!("a panic that a catch_unwind catches")).is_err()
            });
            assert!(caught.join().unwrap());
            let ended = std::thread::spawn(|| panic!("a panic that ends its thread"));
            assert!(ended.join().is_err());
        }
        "cannot-unwind" => {
            let thread = std::thread::Builder::new()
                .name("background".to_owned())
                .spawn(|| callback_of_the_system())
                .unwrap();
            let _ = thread.join();
        }
        #[cfg(target_os = "macos")]
        "dispatch" => {
            unsafe extern "C" {
                fn dispatch_get_global_queue(identifier: isize, flags: usize) -> *mut libc::c_void;
                fn dispatch_async_f(
                    queue: *mut libc::c_void,
                    context: *mut libc::c_void,
                    work: extern "C" fn(*mut libc::c_void),
                );
            }
            extern "C" fn work(_: *mut libc::c_void) {
                panic!("a panic on a queue of the system")
            }
            // SAFETY: the global queue exists for the life of the process, and `work` takes
            // no context.
            unsafe {
                dispatch_async_f(dispatch_get_global_queue(0, 0), std::ptr::null_mut(), work)
            };
            // The abort ends the process first.
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
        #[cfg(unix)]
        "system-thread" => {
            extern "C" fn start(_: *mut libc::c_void) -> *mut libc::c_void {
                panic!("a panic on a thread of the system")
            }
            let mut thread: libc::pthread_t = unsafe { std::mem::zeroed() };
            // SAFETY: `start` takes no argument and never returns.
            let started = unsafe {
                libc::pthread_create(&mut thread, std::ptr::null(), start, std::ptr::null_mut())
            };
            assert_eq!(started, 0);
            // SAFETY: the thread exists; the abort ends the process first.
            unsafe { libc::pthread_join(thread, std::ptr::null_mut()) };
        }
        other => panic!("no case {other}"),
    }
}

#[test]
fn a_panic_on_the_main_thread_writes_a_report_and_keeps_the_output() {
    let (_dir, paths, output) = run_child("main");
    assert!(!output.status.success());
    let names = reports(&paths);
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].contains("-app-"), "{names:?}");
    let text = fs::read_to_string(paths.crash_reports_folder().join(&names[0])).unwrap();
    assert!(
        text.contains("Message: a panic on the main thread"),
        "{text}"
    );
    // The location is the path that the compiler took: `file!()` gives the same path. A
    // build for Windows on Linux writes it with `/`, a build on Windows with `\`.
    assert!(text.contains(&format!("Location: {}:", file!())), "{text}");
    assert!(
        text.contains("crash::tests::child"),
        "the backtrace names the function:\n{text}"
    );
    // The earlier hook still prints the panic.
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("a panic on the main thread"), "{stderr}");
    assert_eq!(
        pending(&paths).unwrap().unwrap().path,
        paths.crash_reports_folder().join(&names[0])
    );
}

#[test]
fn a_panic_that_the_process_survives_writes_no_report() {
    let (_dir, paths, output) = run_child("caught");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(reports(&paths).is_empty());
    assert_eq!(pending(&paths).unwrap(), None);
}

#[test]
fn a_panic_that_cannot_unwind_writes_a_report() {
    let (_dir, paths, output) = run_child("cannot-unwind");
    assert!(!output.status.success());
    let names = reports(&paths);
    assert_eq!(names.len(), 1, "{names:?}");
    let text = fs::read_to_string(paths.crash_reports_folder().join(&names[0])).unwrap();
    let first = text.find("Message: a panic in a callback").expect(&text);
    let then = text
        .find("Message: panic in a function that cannot unwind")
        .expect(&text);
    assert!(first < then, "{text}");
    assert!(text.contains("Thread: background"), "{text}");
}

/// A thread without a frame that catches a panic, as a thread of the background executor
/// of GPUI: the runtime cannot unwind, and aborts at once, without a second panic.
#[cfg(unix)]
#[test]
fn a_panic_on_a_thread_of_the_system_writes_a_report() {
    let (_dir, paths, output) = run_child("system-thread");
    assert!(!output.status.success());
    let names = reports(&paths);
    assert_eq!(names.len(), 1, "{names:?}");
    let text = fs::read_to_string(paths.crash_reports_folder().join(&names[0])).unwrap();
    assert!(
        text.contains("Message: a panic on a thread of the system"),
        "{text}"
    );
    assert_eq!(
        pending(&paths).unwrap().unwrap().path,
        paths.crash_reports_folder().join(&names[0])
    );
}

/// A queue of libdispatch, as the background executor of GPUI uses. In the app the runtime
/// found no frame that catches the panic, and aborted with "failed to initiate panic" without
/// a second panic (in the VM on 2026-11-17); here it gives the second panic. The abort writes
/// the report in both ways.
#[cfg(target_os = "macos")]
#[test]
fn a_panic_on_a_queue_of_the_system_writes_a_report() {
    let (_dir, paths, output) = run_child("dispatch");
    assert!(!output.status.success());
    let names = reports(&paths);
    assert_eq!(names.len(), 1, "{names:?}");
    let text = fs::read_to_string(paths.crash_reports_folder().join(&names[0])).unwrap();
    assert!(
        text.contains("Message: a panic on a queue of the system"),
        "{text}"
    );
}

/// `atos` needs the address of each frame: a build of the profile dist has no names.
#[test]
fn the_backtrace_gives_the_address_of_each_frame() {
    let panic = Panic::new(
        "boom",
        "here".to_owned(),
        "main".to_owned(),
        NOON,
        Backtrace::force_capture(),
    );
    let text = report_text(&about(), &[&panic]);
    let frames = text.split("Backtrace:\n").nth(1).unwrap();
    let first = frames.lines().next().unwrap();
    let (_, address) = first.split_once(':').unwrap();
    assert!(address.trim_start().starts_with("0x"), "{first}");
}
