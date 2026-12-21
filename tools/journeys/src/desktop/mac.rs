//! The desktop of the macOS VM: the sandboxed build of `tools/make-app --sandbox` in
//! `/Applications`, the AX API, keys posted to the app, and `screencapture`. The guest runs
//! as a launchd job in the session of the user (`gui/501`), with the permissions of TCC.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use ryn_ax_probe::Node;
use ryn_ax_probe::mac::App;

use super::{CliAnswer, Desktop, Folders, run_cli};
use crate::journey::Result;
use crate::wait::{POLL, STEP_LIMIT, until};

/// The program of the installed app.
const APP: &str = "/Applications/Readwyn.app/Contents/MacOS/readwyn";
/// The command-line program of the app: a link to the program of the app, so it runs in
/// the sandbox of the app (`docs/engine/cli.md`, "In the App Sandbox").
const CLI: &str = "/Applications/Readwyn.app/Contents/Helpers/readwyn-cli";
/// The container of the sandbox of the app.
const CONTAINER: &str = "Library/Containers/com.readwyn.Readwyn/Data";

/// The time that the sheet "Go to the folder" of a file panel takes to show and take the
/// focus after ⌘⇧G. Its field has no name to wait for, and it can hold the last path.
const GO_TO_SHOWS: Duration = Duration::from_secs(1);
/// The time of a call of `readwyn-cli` that `clear` makes.
const CLEAR_CLI_LIMIT: Duration = Duration::from_secs(30);

pub struct System {
    folders: Folders,
    child: Option<Child>,
    app: Option<App>,
    /// The language of the system for the journey: the first of `AppleLanguages`.
    language: String,
    /// `AppleLanguages` of the system before the journey (`None` inside if it had none),
    /// given back by `finish`.
    before: Option<Option<String>>,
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
        let data = home.join(CONTAINER);
        Ok(System {
            folders: Folders {
                app: data.join("Library/Application Support/readwyn"),
                cache: data.join("Library/Caches/readwyn"),
                downloads: home.join("Downloads"),
            },
            child: None,
            app: None,
            language: language.to_owned(),
            before: None,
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
}

fn output(program: &str, args: &[&str]) -> Result<String> {
    let out = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{program} {}: {}", args.join(" "), out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// The process IDs of the processes of this user whose program is the program of the app:
/// the app and its command host.
fn app_processes() -> Result<Vec<String>> {
    let uid = output("id", &["-u"])?;
    // `pgrep` ends with 1 when no process matches.
    let list = Command::new("pgrep")
        .args(["-U", uid.trim(), "-x", "readwyn"])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("pgrep: {e}"))?;
    Ok(String::from_utf8_lossy(&list.stdout)
        .lines()
        .map(str::to_owned)
        .collect())
}

/// Sets the preferred languages of the system (System Settings › General › Language &
/// Region): `languages` is an array in the text form of `defaults read`.
fn set_languages(languages: &str) -> Result<()> {
    output("defaults", &["write", "-g", "AppleLanguages", languages]).map(|_| ())
}

impl Desktop for System {
    fn folders(&self) -> &Folders {
        &self.folders
    }

    fn primary(&self) -> &'static str {
        "cmd"
    }

    fn clear(&mut self) -> Result<()> {
        self.cli(&["host".to_owned(), "stop".to_owned()], CLEAR_CLI_LIMIT)?;
        for pid in app_processes()? {
            let _ = output("kill", &["-KILL", &pid]);
        }
        until(STEP_LIMIT, POLL, || {
            let left = app_processes()?;
            if left.is_empty() {
                Ok(())
            } else {
                Err(format!("the processes {left:?} of the app still run"))
            }
        })?;
        // The Keychain items of the app: the key of the libraries and the keys of the
        // servers. One call deletes one item.
        while Command::new("security")
            .args(["delete-generic-password", "-s", "readwyn"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
        {}
        for folder in [&self.folders.app, &self.folders.cache] {
            if folder.exists() {
                std::fs::remove_dir_all(folder)
                    .map_err(|e| format!("{}: {e}", folder.display()))?;
            }
        }
        // The language of the system: the app reads `AppleLanguages` of the global domain
        // at its start (`crates/ryn-platform/src/languages.rs`).
        if self.before.is_none() {
            let old = output("defaults", &["read", "-g", "AppleLanguages"]).ok();
            self.before = Some(old.map(|o| o.trim().to_owned()));
        }
        set_languages(&format!("(\"{}\")", self.language))
    }

    fn finish(&mut self) {
        match self.before.take() {
            Some(Some(before)) => {
                let _ = set_languages(&before);
            }
            Some(None) => {
                let _ = output("defaults", &["delete", "-g", "AppleLanguages"]);
            }
            None => {}
        }
    }

    fn start(&mut self, log: &Path) -> Result<()> {
        let log = File::create(log).map_err(|e| format!("{}: {e}", log.display()))?;
        let child = Command::new(APP)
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

    /// The open panel of a sandboxed app is a remote view in a sheet of its window: keys
    /// that go to the app do not reach it, keys of the system do. ⌘⇧G opens "Go to the
    /// folder", the path and Return choose the file, and Return opens it. The save panel is
    /// a window "Save" with its field "Save As" focused: the name goes into that field, ⌘⇧G
    /// and the folder choose the folder, and Return saves.
    fn open_file(&mut self, path: &Path, limit: Duration) -> Result<()> {
        let dialogs = super::mac_file_panels;
        let before = until(limit, POLL, || {
            let tree = self.snapshot()?;
            match dialogs(&tree) {
                0 => Err("no open dialog".to_owned()),
                n => Ok(n),
            }
        })?;
        // A text field holds the typed path while "Go to the folder" shows. The count of
        // the fields says nothing: the panel lists each file of a folder as a field.
        let holds = super::field_holds;
        let save = super::location_has_focus(&self.snapshot()?);
        let go_to = match (save, path.parent(), path.file_name()) {
            (true, Some(folder), Some(name)) => {
                self.app()?.system_key("cmd-a")?;
                self.app()?.system_type(&name.to_string_lossy())?;
                folder.display().to_string()
            }
            _ => path.display().to_string(),
        };
        self.app()?.system_key("cmd-shift-g")?;
        // The field of Go to the folder takes the focus when its sheet shows: then the
        // typed path goes into it.
        std::thread::sleep(GO_TO_SHOWS);
        self.app()?.system_key("cmd-a")?;
        self.app()?.system_type(&go_to)?;
        until(limit, POLL, || {
            if holds(&self.snapshot()?, go_to.as_str()) {
                Ok(())
            } else {
                Err(format!("no field of Go to the folder holds {go_to}"))
            }
        })?;
        self.app()?.system_key("return")?;
        until(limit, POLL, || {
            if holds(&self.snapshot()?, go_to.as_str()) {
                Err("the field of Go to the folder is still there".to_owned())
            } else {
                Ok(())
            }
        })?;
        self.app()?.system_key("return")?;
        until(limit, POLL, || {
            if dialogs(&self.snapshot()?) < before {
                Ok(())
            } else {
                Err("the open dialog is still there".to_owned())
            }
        })
    }

    fn screenshot(&mut self, path: &Path) -> Result<()> {
        let status = Command::new("screencapture")
            .arg("-x")
            .arg(path)
            .stdin(Stdio::null())
            .status()
            .map_err(|e| format!("screencapture: {e}"))?;
        if status.success() && path.exists() {
            Ok(())
        } else {
            Err(format!("screencapture: {status}"))
        }
    }

    fn cli(&mut self, args: &[String], limit: Duration) -> Result<CliAnswer> {
        let mut command = Command::new(CLI);
        command.args(args);
        run_cli(command, limit)
    }
}
