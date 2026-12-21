//! The desktop of the Linux desktop VM: the app in the paths of the deb, AT-SPI, XTEST
//! keys, and the X11 screen. The guest runs as the desktop user in the session.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use ryn_ax_probe::Node;
use ryn_ax_probe::linux::{App, enable};
use ryn_ax_probe::x11::Display;

use super::{CliAnswer, Desktop, Folders, linux_locale, run_cli};
use crate::journey::Result;
use crate::wait::{POLL, STEP_LIMIT, until};

/// The program of the app, where the deb puts it.
const APP: &str = "/usr/bin/readwyn";
/// The command-line program, where the deb puts it.
const CLI: &str = "/usr/bin/readwyn-cli";

/// The time of a call of `readwyn-cli` that `clear` makes.
const CLEAR_CLI_LIMIT: Duration = Duration::from_secs(30);

/// The programs that show the open dialog of the system for an app: the portal of the
/// desktop (`org.freedesktop.portal.FileChooser`).
const PORTALS: [&str; 2] = ["xdg-desktop-portal-gnome", "xdg-desktop-portal-gtk"];

/// The keyring daemon of the desktop.
const KEYRING_DAEMON: &str = "/usr/bin/gnome-keyring-daemon";
/// The script that stops the keyring daemons of the units of the session. Auto-login leaves
/// the login keyring of the VM locked, and the Secret Service then asks for its password in
/// a dialog of the shell that takes the focus from the app.
const KEYRING_STOP: &str = "systemctl --user stop journeys-keyring.service \
     gnome-keyring-daemon.socket gnome-keyring-daemon.service 2>/dev/null; true";
/// The script that gives the user a new login keyring, unlocked, as a login with a password
/// does, in the unit `journeys-keyring` of the session.
const KEYRING_START: &str = r#"set -u
rm -f "$HOME/.local/share/keyrings/login.keyring"
systemd-run --user --quiet --unit=journeys-keyring --collect sh -c \
    "printf journeys | exec /usr/bin/gnome-keyring-daemon --unlock --components=secrets,pkcs11 --control-directory=$XDG_RUNTIME_DIR/keyring --foreground"
"#;
/// The tries of [`new_keyring`].
const KEYRING_TRIES: u32 = 3;

/// Gives the user a new login keyring, unlocked ([`KEYRING_START`]). D-Bus can also start
/// the keyring daemon by itself (the `Exec` of
/// `/usr/share/dbus-1/services/org.freedesktop.secrets.service`), outside each unit: if a
/// program asks for the Secret Service between the stop and the start, that daemon loads
/// the old login keyring locked, owns the Secret Service, and outlives each later stop of
/// the units. On 2026-12-18 such a daemon showed the dialog "Authentication required" in
/// each journey of a batch after its 8th. So the guest ends each keyring daemon of the
/// user before the start, and after the start it checks that the owner of the Secret
/// Service runs in `journeys-keyring` and that the login keyring is unlocked. It tries
/// [`KEYRING_TRIES`] times. It deletes the login keyring of the user, so it runs only in a
/// journeys VM ([`crate::vm::guard`]).
fn new_keyring() -> Result<()> {
    crate::vm::guard()?;
    let mut last = String::new();
    for _ in 0..KEYRING_TRIES {
        run("bash", &["-c", KEYRING_STOP])?;
        for pid in processes_of(Path::new(KEYRING_DAEMON), &[]) {
            let _ = run("kill", &["-KILL", &pid.to_string()]);
        }
        until(STEP_LIMIT, POLL, || {
            let left = processes_of(Path::new(KEYRING_DAEMON), &[]);
            if left.is_empty() {
                Ok(())
            } else {
                Err(format!("the keyring daemons {left:?} still run"))
            }
        })?;
        run("bash", &["-c", KEYRING_START])?;
        match until(STEP_LIMIT, POLL, keyring_ready) {
            Ok(()) => return Ok(()),
            Err(error) => last = error,
        }
    }
    Err(format!(
        "no unlocked login keyring of journeys-keyring after {KEYRING_TRIES} tries: {last}"
    ))
}

/// Ok if the owner of the Secret Service runs in the unit `journeys-keyring` and its login
/// keyring is unlocked.
fn keyring_ready() -> Result<()> {
    let name = "org.freedesktop.secrets";
    let owner = busctl(
        &["call", "org.freedesktop.DBus", "/org/freedesktop/DBus"],
        &["org.freedesktop.DBus", "GetNameOwner", "s", name],
    )?;
    let owner = owner
        .strip_prefix("s ")
        .map(|o| o.trim_matches('"'))
        .ok_or_else(|| format!("the Secret Service has no owner on the session bus: {owner}"))?;
    let pid = busctl(
        &["call", "org.freedesktop.DBus", "/org/freedesktop/DBus"],
        &[
            "org.freedesktop.DBus",
            "GetConnectionUnixProcessID",
            "s",
            owner,
        ],
    )?;
    let pid = pid
        .strip_prefix("u ")
        .ok_or_else(|| format!("no process of the owner {owner}: {pid}"))?;
    let cgroup = std::fs::read_to_string(format!("/proc/{pid}/cgroup")).unwrap_or_default();
    if !cgroup.contains("journeys-keyring.service") {
        return Err(format!(
            "the owner of the Secret Service (process {pid}) is not in journeys-keyring: {}",
            cgroup.trim()
        ));
    }
    let locked = busctl(
        &[
            "get-property",
            name,
            "/org/freedesktop/secrets/collection/login",
        ],
        &["org.freedesktop.Secret.Collection", "Locked"],
    )?;
    if locked == "b false" {
        Ok(())
    } else {
        Err(format!(
            "the login keyring is not unlocked: Locked is {locked}"
        ))
    }
}

/// The output of `busctl --user` with `head` and `tail`, trimmed.
fn busctl(head: &[&str], tail: &[&str]) -> Result<String> {
    let output = Command::new("busctl")
        .arg("--user")
        .args(head)
        .args(tail)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("busctl: {e}"))?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout).trim(),
        String::from_utf8_lossy(&output.stderr).trim()
    ))
}

/// [`super::screen_draws`] for the screen of this session.
pub fn session_draws() -> Result<()> {
    let image = Display::open()?.screen()?;
    super::screen_draws(image.width, image.height, image.rgb)
}

pub struct System {
    folders: Folders,
    child: Option<Child>,
    app: Option<App>,
    /// The locale of the session of a user of the language of the journey (`LANG`).
    locale: &'static str,
}

fn home() -> Result<PathBuf> {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "no HOME".to_owned())
}

impl System {
    /// The desktop of the session of this user, for a user of `language`.
    pub fn new(language: &str) -> Result<System> {
        let home = home()?;
        Ok(System {
            folders: Folders {
                app: home.join(".local/share/readwyn"),
                cache: home.join(".cache/readwyn"),
                downloads: home.join("Downloads"),
            },
            child: None,
            app: None,
            locale: linux_locale(language)?,
        })
    }

    fn app(&mut self) -> Result<&App> {
        if self.app.is_none() {
            let pid = self
                .child
                .as_ref()
                .map(Child::id)
                .ok_or_else(|| "the app does not run".to_owned())?;
            self.app = Some(App::connect(pid)?);
        }
        self.app.as_ref().ok_or_else(|| "no app".to_owned())
    }

    /// A program of the app with the locale of the user: the session of a user of the
    /// language sets `LANG`, and no other variable of the locale. `languages_of_environment`
    /// of `ryn-core` reads `LANGUAGE` only if `LC_ALL`, `LC_MESSAGES`, or `LANG` names a
    /// locale other than C. Under `incus exec`, `LANG` is `C.UTF-8`, so `LANGUAGE` alone
    /// left the app in English.
    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .env("LANG", self.locale)
            .env_remove("LANGUAGE")
            .env_remove("LC_ALL")
            .env_remove("LC_MESSAGES");
        command
    }
}

/// The process IDs of the processes of this user whose program is `program`, or whose
/// program has a file name of `names`.
fn processes_of(program: &Path, names: &[&str]) -> Vec<u32> {
    let me = std::fs::metadata("/proc/self").map(|m| std::os::unix::fs::MetadataExt::uid(&m));
    let Ok(list) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    list.flatten()
        .filter_map(|entry| {
            let pid: u32 = entry.file_name().to_str()?.parse().ok()?;
            let owner =
                std::fs::metadata(entry.path()).map(|m| std::os::unix::fs::MetadataExt::uid(&m));
            let exe = std::fs::read_link(entry.path().join("exe")).ok()?;
            let named = exe
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| names.contains(&n));
            (owner.as_ref().ok() == me.as_ref().ok() && (exe == program || named)).then_some(pid)
        })
        .collect()
}

fn run(program: &str, args: &[&str]) -> Result<()> {
    let status = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .map_err(|e| format!("{program}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} {}: {status}", args.join(" ")))
    }
}

impl Desktop for System {
    fn folders(&self) -> &Folders {
        &self.folders
    }

    fn primary(&self) -> &'static str {
        "ctrl"
    }

    /// The empty home. The snapshot `clean` of the desktop VM holds an app folder of an
    /// earlier session (a library with a Tamil name): the clear removes it too.
    fn clear(&mut self) -> Result<()> {
        session_draws()?;
        if Path::new(CLI).exists() {
            self.cli(&["host".to_owned(), "stop".to_owned()], CLEAR_CLI_LIMIT)?;
        }
        // The processes of this user only, each by its checked program file.
        for pid in processes_of(Path::new(APP), &[]) {
            let _ = run("kill", &["-KILL", &pid.to_string()]);
        }
        until(STEP_LIMIT, POLL, || {
            let left = processes_of(Path::new(APP), &[]);
            if left.is_empty() {
                Ok(())
            } else {
                Err(format!("the processes {left:?} of the app still run"))
            }
        })?;
        new_keyring()?;
        for folder in [&self.folders.app, &self.folders.cache] {
            if folder.exists() {
                std::fs::remove_dir_all(folder)
                    .map_err(|e| format!("{}: {e}", folder.display()))?;
            }
        }
        // The app builds its tree only while the accessibility of the session is on.
        enable()
    }

    fn start(&mut self, log: &Path) -> Result<()> {
        let log = File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
        let child = self
            .command(APP)
            .env("READWYN_LOG", "debug")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(log)
            .spawn()
            .map_err(|e| format!("{APP}: {e}"))?;
        self.child = Some(child);
        self.app = None;
        Ok(())
    }

    fn pid(&self) -> Option<u32> {
        self.child.as_ref().map(Child::id)
    }

    fn running(&mut self) -> bool {
        self.child
            .as_mut()
            .is_some_and(|c| matches!(c.try_wait(), Ok(None)))
    }

    fn kill(&mut self) -> Result<()> {
        match self.child.as_mut() {
            Some(child) => child
                .kill()
                .map_err(|e| format!("the kill of the app: {e}")),
            None => Err("the app does not run".to_owned()),
        }
    }

    fn snapshot(&mut self) -> Result<Node> {
        let tree = self.app().and_then(App::snapshot);
        if tree.is_err() {
            // The app may serve its tree later, or again: connect anew at the next read.
            self.app = None;
        }
        tree
    }

    fn press(&mut self, id: usize) -> Result<()> {
        self.app()?.press(id)
    }

    fn click(&mut self, id: usize) -> Result<()> {
        self.app()?.click(id)
    }

    fn focus(&mut self, id: usize) -> Result<()> {
        self.app()?.focus(id)
    }

    fn selected_text(&mut self, id: usize) -> Result<String> {
        self.app()?.selected_text(id)
    }

    fn key(&mut self, spec: &str) -> Result<()> {
        self.app()?.key(spec)
    }

    fn type_text(&mut self, text: &str) -> Result<()> {
        self.app()?.type_text(text)
    }

    /// The portal shows the dialog in its own process: the guest reads the tree of that
    /// process, opens the location field with Ctrl+L, types the path, and presses Return.
    fn open_file(&mut self, path: &Path, limit: Duration) -> Result<()> {
        let dialog = until(limit, POLL, || {
            let pids = processes_of(Path::new("/nonexistent"), &PORTALS);
            for pid in pids {
                let Ok(portal) = App::connect(pid) else {
                    continue;
                };
                let Ok(tree) = portal.snapshot() else {
                    continue;
                };
                if super::shown_dialog(&tree) {
                    return Ok(portal);
                }
            }
            Err(format!(
                "no open dialog of the system ({})",
                PORTALS.join(", ")
            ))
        })?;
        // The dialog of GTK 4 drops a key that comes before its focus is in place: Ctrl+L
        // before a control of the dialog has the focus, and the path before the location
        // field has it (2026-12-18).
        let focus = |ready: fn(&Node) -> bool, what: &str| {
            until(limit, POLL, || match dialog.snapshot() {
                Ok(tree) if ready(&tree) => Ok(()),
                _ => Err(format!("{what} of the open dialog has no focus")),
            })
        };
        focus(super::dialog_takes_keys, "no control")?;
        dialog.key("ctrl-l")?;
        focus(super::location_has_focus, "the location field")?;
        dialog.type_text(&path.display().to_string())?;
        dialog.key("return")?;
        until(limit, POLL, || match dialog.snapshot() {
            Ok(tree) if super::shown_dialog(&tree) => {
                Err("the open dialog is still there".to_owned())
            }
            _ => Ok(()),
        })
    }

    fn screenshot(&mut self, path: &Path) -> Result<()> {
        let image = Display::open()?.screen()?;
        let file = File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut encoder =
            png::Encoder::new(std::io::BufWriter::new(file), image.width, image.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .write_header()
            .and_then(|mut w| w.write_image_data(&image.rgb))
            .map_err(|e| format!("{}: {e}", path.display()))
    }

    fn cli(&mut self, args: &[String], limit: Duration) -> Result<CliAnswer> {
        let mut command = self.command(CLI);
        command.args(args);
        run_cli(command, limit)
    }
}
