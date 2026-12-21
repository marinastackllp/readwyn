use super::*;
use crate::device::IMAGES;

#[test]
fn each_run_on_linux_gets_a_new_clone_of_the_image_volume_as_a_usb_disk() {
    let incus = Incus::named("remote-a");
    let drive = linux_drive(&incus, "readwyn-linux-desktop-2", &IMAGES[0]);
    assert_eq!(drive.volume, "readwyn-kobo");
    assert_eq!(drive.clone, "readwyn-linux-desktop-2-ereader");
    assert!(drive.plug_words().contains(&"io.bus=usb".to_owned()));
    // The delete names the clone, never the image volume.
    assert!(!drive.delete_words().contains(&"readwyn-kobo".to_owned()));
    assert!(LINUX_DEVICE.len() <= ryn_incus::drive::DEVICE_NAME_LIMIT);
}

#[test]
fn each_run_on_macos_gets_an_apfs_clone_and_never_writes_the_image_file() {
    let script = mac_script(&IMAGES[1]);
    assert!(script.contains(r#"cp -c "$master" "$work""#), "{script}");
    assert!(script.contains(r#"master="$HOME/journeys-images/kindle-classic.img""#));
    assert!(script.contains(r#"work="$HOME/journeys-images/run/kindle-classic.img""#));
    // Only copies in the folder of the runs are detached and deleted.
    for line in script.lines().filter(|l| l.contains("rm ")) {
        assert_eq!(line.trim(), r#"rm -f "$image""#);
    }
    // No glob: zsh, the shell of `orchard ssh`, fails a glob without a match.
    assert!(script.contains(r#"find "$HOME/journeys-images/run" -type f -name '*.img'"#));
    assert!(!script.contains("/*.img"), "{script}");
}

#[test]
fn a_stage_on_another_system_or_of_another_image_is_an_error() {
    let section = Section {
        image: "kobo-libra-colour".into(),
    };
    assert!(stage("windows", "vm", &section, STAGE_LIMIT).is_err());
    let unknown = Section {
        image: "kobo-libra-2".into(),
    };
    assert!(
        stage("linux", "vm", &unknown, STAGE_LIMIT)
            .unwrap_err()
            .contains("kobo-libra-colour, kindle-classic")
    );
}

#[test]
fn an_error_of_the_stage_is_one_line_for_the_runner() {
    assert_eq!(
        one_line("no image\n\n  Process exited with status 3\n"),
        "no image; Process exited with status 3"
    );
}

#[test]
fn the_removal_on_macos_deletes_only_the_copies_of_the_runs() {
    let script = mac_unstage_script();
    assert!(script.contains(r#"find "$HOME/journeys-images/run" -type f -name '*.img'"#));
    assert!(script.contains("hdiutil detach -force"), "{script}");
    assert!(!script.contains("cp -c"), "{script}");
    for line in script.lines().filter(|l| l.contains("rm ")) {
        assert_eq!(line.trim(), r#"rm -f "$image""#);
    }
    assert!(unstage("windows", "vm", STAGE_LIMIT).is_err());
}

#[test]
fn a_call_after_a_call_past_its_limit_waits_for_its_thread() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ENDED: AtomicBool = AtomicBool::new(false);
    static STARTED: AtomicBool = AtomicBool::new(false);
    let slow = with_deadline("slow", Duration::from_millis(20), || {
        std::thread::sleep(Duration::from_millis(400));
        ENDED.store(true, Ordering::SeqCst);
        Ok(())
    });
    assert!(slow.unwrap_err().contains("no end in"));
    // The thread of the slow call runs longer than the limit of this call: no start.
    let early = with_deadline("early", Duration::from_millis(20), || {
        STARTED.store(true, Ordering::SeqCst);
        Ok(())
    });
    assert!(early.unwrap_err().contains("the call before still runs"));
    assert!(!STARTED.load(Ordering::SeqCst));
    // With time, the next call starts only after the end of the slow thread.
    let next = with_deadline("next", Duration::from_secs(5), || {
        if ENDED.load(Ordering::SeqCst) {
            Ok(())
        } else {
            Err("the thread of the slow call still ran".to_owned())
        }
    });
    assert_eq!(next, Ok(()));
}

/// A fake drive: the calls in order, and the clone that the instance has.
#[derive(Default)]
struct FakePlug {
    calls: std::cell::RefCell<Vec<&'static str>>,
    clone: std::cell::Cell<bool>,
    removal_fails: bool,
}

impl Plug for FakePlug {
    fn has_volume(&self) -> bool {
        true
    }

    fn remove(&self) -> Result<()> {
        self.calls.borrow_mut().push("remove");
        if self.removal_fails {
            return Err("the delete of the clone: refused".to_owned());
        }
        self.clone.set(false);
        Ok(())
    }

    fn insert(&self) -> Result<()> {
        self.calls.borrow_mut().push("insert");
        assert!(!self.clone.get(), "the orphan clone is still there");
        self.clone.set(true);
        Ok(())
    }
}

#[test]
fn a_stage_removes_an_orphan_clone_of_its_instance_first() {
    // A run before stopped by a panic or a signal: its clone stays.
    let orphan = FakePlug::default();
    orphan.clone.set(true);
    stage_drive(&orphan, &super::super::IMAGES[0]).unwrap();
    assert_eq!(*orphan.calls.borrow(), ["remove", "insert"]);
    assert!(orphan.clone.get());
    // A removal that fails puts no clone in.
    let stuck = FakePlug {
        removal_fails: true,
        ..FakePlug::default()
    };
    stuck.clone.set(true);
    assert!(stage_drive(&stuck, &super::super::IMAGES[0]).is_err());
    assert_eq!(*stuck.calls.borrow(), ["remove"]);
}
