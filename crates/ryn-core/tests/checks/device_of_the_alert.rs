//! "Send to device again", "Remove from device", and "Restore" change only the e-reader that
//! the alert names. If another e-reader connects or takes its place while the alert is open or while
//! the sync first runs, that other e-reader keeps its copy of the book, with the reading
//! that the library does not have (`docs/process.md`, "The data of the user").

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{BookId, ErrorKind, LibraryId, SyncDirection};
use ryn_fixtures::kobo::{CalibreDeviceEntry, KoboBook, write_calibre_device_files, write_device};
use ryn_view::book::state::BookTarget;
use ryn_view::book::sync_first::{DeviceCopy, DeviceCopyRequest, remove_copy, send_again};
use ryn_view::settings::backups::{RestoreRequest, RestoreTarget, restore};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_KEPUB: &str = "Frank Herbert/Dune - Frank Herbert.kepub.epub";

/// A library, and two Kobos with Dune that synced with it. The other Kobo comes first in
/// the order of the mount points. Neither is connected: each is a folder of `away`.
struct TwoKobos {
    env: Env,
    lib: LibraryId,
    away: PathBuf,
}

impl TwoKobos {
    fn new() -> TwoKobos {
        let env = Env::new();
        let lib = env.imported();
        let away = env.paths.home.join("away");
        fs::create_dir_all(&away).unwrap();
        let kobos = TwoKobos { env, lib, away };
        for name in ["mine", "other"] {
            let mount = kobos.env.kobo();
            write_kobo_with_dune(&mount);
            kobos
                .env
                .sync_at(&kobos.lib, &mount, SyncDirection::FromDevice);
            kobos.disconnect(&mount, name);
        }
        kobos
    }

    fn connect(&self, name: &str, mount: &Path) {
        fs::rename(self.away.join(name), mount).unwrap();
    }

    fn disconnect(&self, mount: &Path, name: &str) {
        fs::rename(mount, self.away.join(name)).unwrap();
    }

    /// A mount point before the mount point of `Env::kobo`.
    fn first_mount(&self) -> PathBuf {
        self.env.paths.mount_roots[0].join("A Kobo")
    }

    /// The request of the alert for the Kobo that is connected now.
    fn request(&self, sync_first: bool) -> DeviceCopyRequest {
        let device = self.env.core.detect_device().unwrap().unwrap();
        assert!(device.key.is_some(), "the Kobo synced: {device:?}");
        DeviceCopyRequest {
            copy: DeviceCopy {
                target: BookTarget {
                    library: self.lib.clone(),
                    book: DUNE,
                },
                device_name: "my Kobo".into(),
                mount: device.mount_point,
                key: device.key,
            },
            sync_first,
        }
    }
}

fn write_kobo_with_dune(mount: &Path) {
    let spec = ryn_fixtures::calibre::standard_books().remove(0).spec;
    let mut dune = KoboBook::new(DUNE_KEPUB, "Dune", "Frank Herbert");
    dune.opf_folder = Some("OEBPS".into());
    dune.file = Some(ryn_fixtures::books::kepub(&spec, "OEBPS"));
    dune.chapters = vec![("text/chapter1.xhtml".into(), Some("One".into()))];
    write_device(mount, &[dune]);
    let entry = CalibreDeviceEntry {
        lpath: DUNE_KEPUB.into(),
        uuid: Some("00000000-0000-4000-8000-000000000001".into()),
        application_id: Some(1),
        title: "Dune".into(),
        authors: vec![],
    };
    write_calibre_device_files(mount, "main", &[entry]);
}

/// The bytes of the copy of Dune on the Kobo at `mount`.
fn dune_at(mount: &Path) -> Vec<u8> {
    fs::read(mount.join(DUNE_KEPUB)).unwrap()
}

/// The other Kobo connects after the alert named my Kobo, at a mount point that comes
/// first: the send still goes to my Kobo.
#[test]
fn send_again_goes_to_the_named_kobo_if_another_one_comes_first() {
    for sync_first in [true, false] {
        let kobos = TwoKobos::new();
        let (mine, other) = (kobos.env.kobo(), kobos.first_mount());
        kobos.connect("mine", &mine);
        let request = kobos.request(sync_first);
        kobos.connect("other", &other);
        let (mine_before, other_before) = (dune_at(&mine), dune_at(&other));

        let sent = send_again(&kobos.env.core, &request);
        assert!(
            dune_at(&other) == other_before,
            "the send replaced the book on the other Kobo (sync_first: {sync_first}): {sent:?}"
        );
        assert_eq!(sent.unwrap().copied, [DUNE]);
        assert!(dune_at(&mine) != mine_before, "my Kobo has the new copy");
    }
}

/// My Kobo leaves while the alert is open: nothing goes to the Kobo that stays.
#[test]
fn send_again_stops_if_the_named_kobo_left() {
    for sync_first in [true, false] {
        let kobos = TwoKobos::new();
        let (mine, other) = (kobos.env.kobo(), kobos.first_mount());
        kobos.connect("mine", &mine);
        let request = kobos.request(sync_first);
        kobos.connect("other", &other);
        kobos.disconnect(&mine, "mine");
        let before = dune_at(&other);

        let sent = send_again(&kobos.env.core, &request);
        assert!(
            dune_at(&other) == before,
            "the send replaced the book on the other Kobo (sync_first: {sync_first}): {sent:?}"
        );
        assert_eq!(sent.map_err(|e| e.kind), Err(ErrorKind::NotConnected));
    }
}

/// Each Kobo has the volume name `KOBOeReader`, so another Kobo can take the mount point of
/// the named one: the send and the removal stop.
#[test]
fn another_kobo_at_the_same_mount_point_keeps_its_copy() {
    for sync_first in [true, false] {
        let kobos = TwoKobos::new();
        let mount = kobos.env.kobo();
        kobos.connect("mine", &mount);
        let request = kobos.request(sync_first);
        kobos.disconnect(&mount, "mine");
        kobos.connect("other", &mount);
        let before = dune_at(&mount);

        let sent = send_again(&kobos.env.core, &request);
        assert!(
            dune_at(&mount) == before,
            "the send replaced the book on the other Kobo (sync_first: {sync_first}): {sent:?}"
        );
        assert_eq!(sent.map_err(|e| e.kind), Err(ErrorKind::NotConnected));
        let removed = remove_copy(&kobos.env.core, &request);
        assert!(
            mount.join(DUNE_KEPUB).is_file(),
            "the removal took the book off the other Kobo (sync_first: {sync_first}): {removed:?}"
        );
        assert_eq!(removed.map_err(|e| e.kind), Err(ErrorKind::NotConnected));
    }
}

/// A backup that names no e-reader: the core cannot tell that it is not of the other Kobo.
#[test]
fn a_restore_leaves_another_kobo_at_the_same_mount_point_as_it_is() {
    const DATABASE: &str = ".kobo/KoboReader.sqlite";
    const BACKUP: &str = "2026-09-02T10-00-00Z";
    for sync_first in [true, false] {
        let kobos = TwoKobos::new();
        let mount = kobos.env.kobo();
        kobos.connect("mine", &mount);
        let folder = kobos.env.core.device_backups_folder().unwrap().join(BACKUP);
        fs::create_dir_all(&folder).unwrap();
        fs::copy(mount.join(DATABASE), folder.join("KoboReader.sqlite")).unwrap();
        let copy = kobos.request(sync_first).copy;
        let request = RestoreRequest {
            backup: BACKUP.into(),
            time: "2 Sep, 10:00".into(),
            target: RestoreTarget {
                name: copy.device_name,
                mount: copy.mount,
                key: copy.key,
            },
            sync_first: sync_first.then(|| kobos.lib.clone()),
        };
        kobos.disconnect(&mount, "mine");
        kobos.connect("other", &mount);

        let restored = restore(&kobos.env.core, &request);
        assert_eq!(
            restored.map_err(|e| e.kind),
            Err(ErrorKind::NotConnected),
            "the restore went to the other Kobo (sync_first: {sync_first})"
        );
    }
}
