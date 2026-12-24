use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, SystemTime};

use super::{PASSWORD, Setup, colour, start};

const TART: &str = r#"#!/bin/sh
case "$*" in
list*) printf 'local readwyn-vm 1 1 running\nlocal readwyn-linux 1 1 running\n' ;;
"exec -i "*) cat >/dev/null ;;
*"cat /tmp/read-capture.log"*) cat "$HOME/read-capture.log" ;;
*) echo same ;;
esac
"#;

const CARGO: &str = r#"#!/bin/sh
for name in capture read_capture; do
    printf '{"reason":"compiler-artifact","executable":"%s","target":{"name":"%s"}}\n' "$HOME/binary" $name
done
"#;

/// The date is in the future: the `-nt` of the Bash of macOS compares whole seconds.
const CLIENT_WITHOUT_THE_BOOK: &str = r#"#!/bin/sh
shift 4
out=$1
shift
for pair; do
    [ "$pair" = light:book ] || touch -t 209901010000 "$out/$(echo "$pair" | tr : -).png"
done
"#;

struct Host {
    dir: tempfile::TempDir,
}

impl Host {
    fn new(server: &str) -> Option<Host> {
        let tools = ryn_test_rules::tree::source_tree()?.join("tools");
        let host = Host {
            dir: tempfile::tempdir().unwrap(),
        };
        for folder in [
            "home/.local/bin",
            "out",
            "repo/tools",
            "repo/.tools/linux-sysroot/aarch64",
            "repo/target/ryn-convert-cache/runs",
            "tmp/readwyn-vm",
            "tmp/readwyn-linux-readwyn-linux",
        ] {
            fs::create_dir_all(host.path(folder)).unwrap();
        }
        for script in ["readwyn-vm", "readwyn-linux"] {
            ryn_test_rules::script::copy(
                &tools.join(script),
                &host.path(&format!("repo/tools/{script}")),
            );
        }
        for (name, text) in [
            ("tart", TART),
            ("cargo", CARGO),
            ("shasum", "#!/bin/sh\necho same\n"),
            ("sleep", "#!/bin/sh\n"),
            ("client", CLIENT_WITHOUT_THE_BOOK),
        ] {
            ryn_test_rules::script::write(&host.path(&format!("home/.local/bin/{name}")), text);
        }
        fs::write(host.path("home/binary"), "").unwrap();
        fs::write(
            host.path("home/read-capture.log"),
            "DISPLAY 4 3\nREADY 1 book@15 0 0 4 3\nDONE\n",
        )
        .unwrap();
        for state in ["readwyn-vm", "readwyn-linux-readwyn-linux"] {
            fs::write(
                host.path(&format!("tmp/{state}/tart-run.log")),
                format!("vnc://:{PASSWORD}@{server}\n"),
            )
            .unwrap();
        }
        Some(host)
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn add_book(&self) {
        fs::write(self.path("book.epub"), "").unwrap();
        fs::write(
            self.path("repo/target/ryn-convert-cache/runs/book.tsv"),
            format!("book\t{}\n", self.path("book.epub").display()),
        )
        .unwrap();
    }

    fn old_png(&self, name: &str) {
        let path = self.path("out").join(name);
        image::RgbImage::from_pixel(4, 3, image::Rgb([9, 9, 9]))
            .save_with_format(&path, image::ImageFormat::Png)
            .unwrap();
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(SystemTime::now() - Duration::from_secs(3600))
            .unwrap();
    }

    fn command(&self, script: &str, command: &str) -> Command {
        let mut run = Command::new(self.path(&format!("repo/tools/{script}")));
        run.arg(command)
            .env_clear()
            .env("PATH", std::env::var("PATH").unwrap())
            .env("HOME", self.path("home"))
            .env("TMPDIR", self.path("tmp"))
            .env("DC_LEASE_READWYN_MACOS", "readwyn-vm");
        run
    }

    fn run(&self, script: &str, command: &str, client: &Path, screens: &str) -> Output {
        self.command(script, command)
            .arg(self.path("out"))
            .env("VNC_CLIENT", client)
            .env("THEMES", "light")
            .env("SCREENS", screens)
            .output()
            .unwrap()
    }
}

fn assert_fails_without_the_book(script: &str) {
    let Some(host) = Host::new("127.0.0.1:1") else {
        return;
    };
    let client = host.path("home/.local/bin/client");
    host.old_png("light-book.png");

    let output = host.run(script, "capture", &client, "library book");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(host.path("out/light-library.png").exists(), "{stderr}");
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains("no capture of light:book\n"), "{stderr}");

    let output = host.run(script, "capture", &client, "library");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
}

#[test]
fn a_macos_capture_that_leaves_out_a_screen_fails_and_names_it() {
    assert_fails_without_the_book("readwyn-vm");
}

#[test]
fn a_linux_capture_that_leaves_out_a_screen_fails_and_names_it() {
    assert_fails_without_the_book("readwyn-linux");
}

#[test]
fn a_new_read_capture_replaces_the_page_of_an_earlier_run() {
    let (server, _messages) = start(Setup::default());
    let Some(host) = Host::new(&server) else {
        return;
    };
    host.add_book();
    host.old_png("book-15.png");
    host.old_png("earlier-15.png");

    let client = Path::new(env!("CARGO_BIN_EXE_ryn-vnc"));
    let output = host.run("readwyn-vm", "read-capture", client, "");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    let page = image::open(host.path("out/book-15.png")).unwrap().to_rgb8();
    assert_eq!(page.get_pixel(3, 2).0, colour(3, 2, 0), "{stderr}");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(stdout.lines().last().map(str::trim), Some("1"), "{stdout}");
}

#[test]
fn a_later_attempt_of_a_read_capture_keeps_the_pages_of_the_attempts_before() {
    let (server, _messages) = start(Setup::default());
    let Some(host) = Host::new(&server) else {
        return;
    };
    host.old_png("started");
    fs::write(host.path("out/book-15.png"), "a page of this run").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ryn-vnc"))
        .args(["read-capture", "vm", &server, PASSWORD])
        .arg(host.path("out"))
        .arg(host.path("out/started"))
        .env("RYN_VNC_EXEC", host.path("home/.local/bin/tart"))
        .env("HOME", host.path("home"))
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert_eq!(
        fs::read(host.path("out/book-15.png")).unwrap(),
        b"a page of this run"
    );
}

#[test]
fn a_macos_capture_of_the_3d_library_has_its_materials() {
    let Some(host) = Host::new("127.0.0.1:1") else {
        return;
    };
    fs::create_dir_all(host.path("repo/target/library3d-publish/sets/macos")).unwrap();
    let first_line = |script: &str, line: &str| {
        script.replacen("#!/bin/sh\n", &format!("#!/bin/sh\n{line}\n"), 1)
    };
    ryn_test_rules::script::write(
        &host.path("home/.local/bin/tart"),
        &first_line(TART, r#"echo "$*" >>"$HOME/calls""#),
    );
    let client = host.path("home/.local/bin/client");
    ryn_test_rules::script::write(
        &client,
        &first_line(
            CLIENT_WITHOUT_THE_BOOK,
            r#"echo "$RYN_CAPTURE_SETENV" >"$HOME/setenv""#,
        ),
    );
    let output = host.run("readwyn-vm", "capture", &client, "library library-3d-walk");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(0), "{stderr}");
    let setenv = fs::read_to_string(host.path("home/setenv")).unwrap();
    let folder = setenv
        .trim()
        .strip_prefix("READWYN_LIBRARY3D_ASSETS=")
        .unwrap_or_else(|| panic!("no folder of the materials: {setenv}"));
    let calls = fs::read_to_string(host.path("home/calls")).unwrap();
    assert!(calls.contains(&format!("tar -C {folder} -xf -")), "{calls}");
}

#[test]
fn a_relay_that_does_not_start_fails_and_shows_its_message() {
    let Some(host) = Host::new("127.0.0.1:1") else {
        return;
    };
    fs::create_dir_all(host.path("repo/target/release")).unwrap();
    for (name, text) in [
        (
            "home/.local/bin/ifconfig",
            "#!/bin/sh\necho 'inet 192.168.64.1 netmask'\n",
        ),
        (
            "home/.local/bin/sleep",
            "#!/bin/sh\nwhile [ ! -e \"$HOME/started\" ]; do /bin/sleep 0.01; done\n[ ! -e \"$HOME/refuse\" ] || exec /bin/sleep \"$@\"\n",
        ),
        (
            "repo/target/release/ryn-vm-relay",
            "#!/bin/sh\ntouch \"$HOME/started\"\n[ -e \"$HOME/refuse\" ] || exec /bin/sleep 60\necho 'relay: refused' >&2\nexit 1\n",
        ),
    ] {
        ryn_test_rules::script::write(&host.path(name), text);
    }
    let relay = |port: &str| {
        host.command("readwyn-vm", "relay")
            .arg(port)
            .output()
            .unwrap()
    };

    let output = relay("7314");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(stdout.contains("192.168.64.1:7314"), "{output:?}");
    assert!(relay("stop").status.success());

    fs::remove_file(host.path("home/started")).unwrap();
    fs::write(host.path("home/refuse"), "").unwrap();
    let output = relay("7314");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(stderr.contains("relay: refused"), "{output:?}");
}

#[test]
fn a_read_capture_fails_if_no_attempt_reaches_the_end() {
    let Some(host) = Host::new("127.0.0.1:1") else {
        return;
    };
    host.add_book();
    let client = host.path("home/.local/bin/client");
    ryn_test_rules::script::write(
        &client,
        "#!/bin/sh\necho >>\"$HOME/attempts\"\n[ $(wc -l <\"$HOME/attempts\") -gt $(cat \"$HOME/failures\") ]\n",
    );
    for (failures, attempts, status) in [("1", 2, 0), ("9", 5, 1)] {
        let _ = fs::remove_file(host.path("home/attempts"));
        fs::write(host.path("home/failures"), failures).unwrap();
        let output = host.run("readwyn-vm", "read-capture", &client, "");
        assert_eq!(output.status.code(), Some(status), "{output:?}");
        let ran = fs::read_to_string(host.path("home/attempts")).unwrap();
        assert_eq!(ran.lines().count(), attempts, "{output:?}");
    }
}
