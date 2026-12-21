use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use ryn_ax_probe::Node;

use super::*;
use crate::desktop::{CliAnswer, Folders};
use crate::journey::FaultKind;

/// What the fake cable saw, in order.
type Log = Rc<RefCell<Vec<String>>>;

/// A cable that records each call. `state` is the state file: a pull records whether the
/// plug-back script was there first.
struct FakeCable {
    log: Log,
    state: PathBuf,
    pull_fails: bool,
}

impl Cable for FakeCable {
    fn pull_out(&mut self, app: Option<u32>, written: Option<&Path>) -> Result<Pull> {
        if let Some(why) = late(written) {
            self.log.borrow_mut().push("late".into());
            return Ok(Pull::Late(why));
        }
        let script = std::fs::read_to_string(&self.state).unwrap_or_default();
        self.log
            .borrow_mut()
            .push(format!("pull {app:?} after {:?}", script.trim()));
        if self.pull_fails {
            return Err("the system kept the disk".into());
        }
        Ok(Pull::Out(
            "pulled out /dev/sdb (at /media/u/KOBOeReader)".into(),
        ))
    }

    fn plug_back(&mut self) -> Result<String> {
        self.log.borrow_mut().push("plug".into());
        Ok("connected /dev/sdb at /media/u/KOBOeReader".into())
    }

    fn plug_back_script(&self) -> Result<String> {
        Ok("echo plug >> plugged\n".into())
    }
}

/// A desktop whose app shows `shown` after the pull: the text of a toast, or nothing.
struct FakeDesktop {
    folders: Folders,
    log: Log,
    shown: Option<String>,
}

impl Desktop for FakeDesktop {
    fn folders(&self) -> &Folders {
        &self.folders
    }
    fn primary(&self) -> &'static str {
        "ctrl"
    }
    fn clear(&mut self) -> Result<()> {
        Ok(())
    }
    fn start(&mut self, _log: &Path) -> Result<()> {
        Ok(())
    }
    fn running(&mut self) -> bool {
        true
    }
    fn pid(&self) -> Option<u32> {
        Some(4242)
    }
    fn kill(&mut self) -> Result<()> {
        Ok(())
    }
    fn snapshot(&mut self) -> Result<Node> {
        let pulled = self.log.borrow().iter().any(|l| l.starts_with("pull"));
        let mut children = vec![Node {
            role: "status".into(),
            name: "Copied to the Kobo.".into(),
            ..Node::default()
        }];
        if let (true, Some(text)) = (pulled, &self.shown) {
            children.push(Node {
                role: "alert".into(),
                name: text.clone(),
                ..Node::default()
            });
        }
        Ok(Node {
            role: "window".into(),
            name: "Readwyn".into(),
            children,
            ..Node::default()
        })
    }
    fn press(&mut self, _id: usize) -> Result<()> {
        Ok(())
    }
    fn click(&mut self, _id: usize) -> Result<()> {
        Ok(())
    }
    fn focus(&mut self, _id: usize) -> Result<()> {
        Ok(())
    }
    fn selected_text(&mut self, _id: usize) -> Result<String> {
        Ok(String::new())
    }
    fn key(&mut self, _spec: &str) -> Result<()> {
        Ok(())
    }
    fn type_text(&mut self, _text: &str) -> Result<()> {
        Ok(())
    }
    fn open_file(&mut self, _path: &Path, _limit: Duration) -> Result<()> {
        Ok(())
    }
    fn screenshot(&mut self, _path: &Path) -> Result<()> {
        Ok(())
    }
    fn cli(&mut self, _args: &[String], _limit: Duration) -> Result<CliAnswer> {
        Ok(CliAnswer::default())
    }
}

const GONE: &str = "Send failed: The e-reader was disconnected. Connect it again, then try again.";

/// A fault E in a temporary VM: its marker, its state file, its cable, and its desktop.
struct Setup {
    _home: tempfile::TempDir,
    marker: PathBuf,
    state: PathBuf,
    log: Log,
}

impl Setup {
    fn new() -> Setup {
        let home = tempfile::tempdir().unwrap();
        let marker = home.path().join("ryn-journeys-vm");
        std::fs::write(&marker, "a VM").unwrap();
        let state = home.path().join("reader.pulled");
        Setup {
            _home: home,
            marker,
            state,
            log: Rc::default(),
        }
    }

    fn reader(&self, pull_fails: bool) -> Reader<FakeCable> {
        let cable = FakeCable {
            log: self.log.clone(),
            state: self.state.clone(),
            pull_fails,
        };
        Reader::with(
            cable,
            &self.marker,
            &self.state,
            MESSAGES.iter().map(|m| (*m).to_owned()).collect(),
        )
    }

    fn desktop(&self, shown: Option<&str>) -> FakeDesktop {
        FakeDesktop {
            folders: Folders {
                app: "/home/u/.local/share/readwyn".into(),
                cache: "/home/u/.cache/readwyn".into(),
                downloads: "/home/u/Downloads".into(),
            },
            log: self.log.clone(),
            shown: shown.map(str::to_owned),
        }
    }

    fn calls(&self) -> Vec<String> {
        self.log.borrow().clone()
    }
}

#[test]
fn the_fault_writes_the_plug_back_first_pulls_with_the_app_stopped_and_waits_for_the_message() {
    let setup = Setup::new();
    let mut reader = setup.reader(false);
    let mut desktop = setup.desktop(Some(GONE));
    let injected = reader.inject(&mut desktop, None).unwrap();
    assert_eq!(
        setup.calls(),
        [r#"pull Some(4242) after "echo plug >> plugged""#]
    );
    assert!(injected.starts_with("pulled out /dev/sdb"), "{injected}");
    assert!(
        injected.contains(&format!("the app shows {GONE:?}")),
        "{injected}"
    );
    // The e-reader is out: the state names the plug-back for a sentry and the leftovers.
    let left = leftovers_at(&setup.state).unwrap();
    assert_eq!(left.len(), 1);
    assert!(left[0].contains("echo plug >> plugged"), "{left:?}");
}

#[test]
fn a_fault_without_its_message_fails_and_names_what_the_app_showed() {
    let setup = Setup::new();
    let mut reader = setup.reader(false);
    reader.messages = vec!["fault-device-gone".into()];
    let mut desktop = setup.desktop(None);
    // The wait of the message is 60 s: a fake that never shows it would wait that long,
    // so the test asks wait_for_message directly with a short limit.
    let e =
        wait_for_message(&mut desktop, &reader.messages, Duration::from_millis(300)).unwrap_err();
    assert!(e.contains("fault-device-gone"), "{e}");
    assert!(e.contains("status \"Copied to the Kobo.\""), "{e}");
}

#[test]
fn heal_plugs_the_e_reader_back_once_and_removes_the_state() {
    let setup = Setup::new();
    let mut reader = setup.reader(false);
    let mut desktop = setup.desktop(Some(GONE));
    reader.inject(&mut desktop, None).unwrap();
    reader.heal(&mut desktop).unwrap();
    assert!(!setup.state.exists());
    assert!(leftovers_at(&setup.state).unwrap().is_empty());
    // A second heal and the drop plug nothing more.
    reader.heal(&mut desktop).unwrap();
    drop(reader);
    let calls = setup.calls();
    assert_eq!(
        calls.iter().filter(|c| *c == "plug").count(),
        1,
        "{calls:?}"
    );
}

#[test]
fn a_run_that_fails_after_the_pull_plugs_the_e_reader_back_at_the_drop() {
    let setup = Setup::new();
    let mut reader = setup.reader(false);
    let mut desktop = setup.desktop(Some(GONE));
    reader.inject(&mut desktop, None).unwrap();
    drop(reader);
    assert_eq!(setup.calls().last().map(String::as_str), Some("plug"));
    assert!(!setup.state.exists());
}

#[test]
fn a_fault_that_never_pulled_plugs_nothing() {
    let setup = Setup::new();
    let mut reader = setup.reader(false);
    let mut desktop = setup.desktop(Some(GONE));
    reader.heal(&mut desktop).unwrap();
    drop(reader);
    assert!(setup.calls().is_empty(), "{:?}", setup.calls());
}

#[test]
fn a_pull_that_fails_is_an_error_and_the_cable_goes_back_in() {
    let setup = Setup::new();
    let mut reader = setup.reader(true);
    let mut desktop = setup.desktop(Some(GONE));
    let Err(NoFault::Fail(e)) = reader.inject(&mut desktop, None) else {
        panic!("a failed pull is no failure")
    };
    assert!(e.contains("kept the disk"), "{e}");
    drop(reader);
    assert_eq!(setup.calls().last().map(String::as_str), Some("plug"));
}

#[test]
fn the_fault_acts_only_in_a_marked_vm() {
    let setup = Setup::new();
    std::fs::remove_file(&setup.marker).unwrap();
    let mut reader = setup.reader(false);
    let mut desktop = setup.desktop(Some(GONE));
    let Err(NoFault::Fail(e)) = reader.inject(&mut desktop, None) else {
        panic!("a fault outside a VM is no failure")
    };
    assert!(e.contains("no journeys VM"), "{e}");
    let e = reader.prepare(&mut desktop).unwrap_err();
    assert!(e.contains("no journeys VM"), "{e}");
    assert!(setup.calls().is_empty(), "{:?}", setup.calls());
    assert!(!setup.state.exists());
}

#[test]
fn the_teardown_runs_the_plug_back_of_the_state_once_and_removes_it() {
    let setup = Setup::new();
    let folder = setup.state.parent().unwrap();
    std::fs::write(
        &setup.state,
        format!("echo plug >> {}/plugged\n", folder.display()),
    )
    .unwrap();
    let script = teardown_script_at(&setup.state);
    for _ in 0..2 {
        let status = std::process::Command::new("/bin/sh")
            .args(["-c", &script])
            .status()
            .unwrap();
        assert!(status.success());
    }
    assert_eq!(
        std::fs::read_to_string(folder.join("plugged")).unwrap(),
        "plug\n"
    );
    assert!(!setup.state.exists());
    assert!(leftovers_at(&setup.state).unwrap().is_empty());
    assert!(teardown_script().contains(STATE));
}

/// A plug-back that fails (the disk does not come back) keeps the state: the leftovers
/// name the e-reader that is out, and the next teardown tries again.
#[test]
fn a_teardown_whose_plug_back_fails_keeps_the_state() {
    let setup = Setup::new();
    std::fs::write(&setup.state, "echo no disk >&2; exit 1\n").unwrap();
    let script = teardown_script_at(&setup.state);
    let status = std::process::Command::new("/bin/sh")
        .args(["-c", &script])
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(!status.success());
    assert!(
        setup.state.exists(),
        "the teardown removed the state of a failed plug-back"
    );
    let left = leftovers_at(&setup.state).unwrap();
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(left[0].starts_with("the e-reader is out"), "{left:?}");
}

#[test]
fn the_leftovers_of_every_kind_include_the_e_reader() {
    let folders = Folders {
        app: "/home/u/.local/share/readwyn".into(),
        cache: "/home/u/.cache/readwyn".into(),
        downloads: "/home/u/Downloads".into(),
    };
    let all = super::super::teardown_all(&folders);
    assert!(all.contains(&teardown_script()), "{all}");
    assert_eq!(
        super::super::kind_messages(FaultKind::E),
        ["fault-device-gone"]
    );
}

/// The write of the trigger ended before the pause (a send of 3 KB, kindle-sync E): the
/// fault pulls nothing, keeps no state, plugs nothing back, and the run is NOT RUN.
#[test]
fn a_write_that_ended_before_the_pause_is_late_and_pulls_nothing() {
    let setup = Setup::new();
    let gone = setup.state.with_file_name(".book.mobi.42-1.tmp");
    let mut reader = setup.reader(false);
    let mut desktop = setup.desktop(Some(GONE));
    let Err(NoFault::Late(why)) = reader.inject(&mut desktop, Some(&gone)) else {
        panic!("a pull after the write is not late")
    };
    assert!(why.contains("ended before the pause"), "{why}");
    assert!(why.contains(".book.mobi.42-1.tmp"), "{why}");
    assert!(!setup.state.exists());
    assert!(leftovers_at(&setup.state).unwrap().is_empty());
    reader.heal(&mut desktop).unwrap();
    drop(reader);
    assert_eq!(setup.calls(), ["late"]);
}

/// A write that still runs at the pause, or a trigger without a file, pulls the e-reader.
#[test]
fn a_pull_is_late_only_if_the_file_of_the_trigger_is_gone() {
    let setup = Setup::new();
    let running = setup.state.with_file_name(".book.mobi.42-1.tmp");
    std::fs::write(&running, "part of a book").unwrap();
    assert_eq!(late(Some(&running)), None);
    assert_eq!(late(None), None);
    std::fs::remove_file(&running).unwrap();
    assert!(late(Some(&running)).is_some());
    let mut reader = setup.reader(false);
    let mut desktop = setup.desktop(Some(GONE));
    std::fs::write(&running, "part of a book").unwrap();
    reader.inject(&mut desktop, Some(&running)).unwrap();
    assert!(
        setup.calls()[0].starts_with("pull Some(4242)"),
        "{:?}",
        setup.calls()
    );
}
