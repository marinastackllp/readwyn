use super::*;

fn drive(incus: &Incus) -> Drive<'_> {
    Drive {
        incus,
        vm: "readwyn-linux-desktop-2".into(),
        device: "ereader".into(),
        volume: "readwyn-kobo".into(),
        clone: "readwyn-linux-desktop-2-ereader".into(),
    }
}

#[test]
fn a_drive_is_a_clone_of_the_image_volume_plugged_in_as_a_usb_disk() {
    let incus = Incus::named("remote-a");
    let drive = drive(&incus);
    assert_eq!(
        drive.copy_words(),
        [
            "storage",
            "volume",
            "copy",
            "remote-a:default/readwyn-kobo",
            "remote-a:default/readwyn-linux-desktop-2-ereader"
        ]
    );
    assert_eq!(
        drive.plug_words(),
        [
            "config",
            "device",
            "add",
            "remote-a:readwyn-linux-desktop-2",
            "ereader",
            "disk",
            "pool=default",
            "source=readwyn-linux-desktop-2-ereader",
            "io.bus=usb"
        ]
    );
}

#[test]
fn a_removal_unplugs_the_disk_and_deletes_the_clone_but_never_the_image_or_the_vm() {
    let incus = Incus::named("remote-a");
    let drive = drive(&incus);
    assert_eq!(
        drive.unplug_words(),
        [
            "config",
            "device",
            "remove",
            "remote-a:readwyn-linux-desktop-2",
            "ereader"
        ]
    );
    let delete = drive.delete_words();
    assert_eq!(
        delete,
        [
            "storage",
            "volume",
            "delete",
            "remote-a:default",
            "readwyn-linux-desktop-2-ereader"
        ]
    );
    assert!(!delete.contains(&"readwyn-kobo".to_owned()));
    assert!(!delete.contains(&"readwyn-linux-desktop-2".to_owned()));
}

#[test]
fn only_an_answer_not_found_means_that_a_volume_is_gone() {
    assert!(not_found("Error: Storage pool volume not found"));
    assert!(!not_found(r#"Error: Get "https://x:8443/1.0": EOF"#));
    assert!(!not_found("read tcp 1.2.3.4:5->6.7.8.9:8443: i/o timeout"));
}

#[test]
fn a_step_that_already_happened_does_not_run_again() {
    let runs = std::cell::Cell::new(0);
    again(
        "a step",
        || true,
        || {
            runs.set(runs.get() + 1);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(runs.get(), 0);
    again(
        "a step",
        || runs.get() > 0,
        || {
            runs.set(runs.get() + 1);
            Ok(())
        },
    )
    .unwrap();
    assert_eq!(runs.get(), 1);
}

#[test]
fn a_clone_with_the_name_of_the_image_volume_is_never_deleted() {
    let incus = Incus::named("remote-a");
    let mut image = drive(&incus);
    image.clone = image.volume.clone();
    assert!(image.deletes_no_image().is_err());
    let removed = image.remove();
    assert!(
        removed
            .as_ref()
            .is_err_and(|e| e.contains("name of the image volume")),
        "{removed:?}"
    );
    assert!(drive(&incus).deletes_no_image().is_ok());
}

#[cfg(unix)]
#[test]
fn a_removal_after_a_dropped_question_unplugs_the_disk_before_the_delete() {
    const FOLDER: &str = "FAKE_INCUS_FOLDER";
    if std::env::var_os(FOLDER).is_some() {
        crate::skip_pauses();
        let incus = Incus::named("fake");
        assert_eq!(drive(&incus).remove(), Ok(()));
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    for state in ["plugged", "clone"] {
        std::fs::write(dir.path().join(state), "").unwrap();
    }
    ryn_test_rules::script::write(
        &dir.path().join("incus"),
        r#"#!/bin/sh
cd "$FAKE_INCUS_FOLDER" || exit 9
case "$1 $2 $3" in
"config device show")
    [ -e asked ] || { : > asked; echo 'Error: Get "https://server": EOF' >&2; exit 1; }
    [ ! -e plugged ] || printf 'ereader:\n  type: disk\n' ;;
"config device remove") rm plugged ;;
"storage volume show") [ -e clone ] || { echo "Error: Storage volume not found" >&2; exit 1; } ;;
"storage volume delete") [ ! -e plugged ] && rm clone ;;
esac
"#,
    );
    let path = std::env::var("PATH").unwrap();
    let out = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "drive::tests::a_removal_after_a_dropped_question_unplugs_the_disk_before_the_delete",
        ])
        .env(FOLDER, dir.path())
        .env("PATH", format!("{}:{path}", dir.path().display()))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
    assert!(!dir.path().join("plugged").exists());
    assert!(!dir.path().join("clone").exists());
}
