use std::path::Path;

use ryn_fixtures::mtp::{self as band_fixtures, Band};

use super::*;
use crate::Maker;
use crate::mirror::Mirror;

fn open(device: &Path, paths: &[&str]) -> MtpResponder {
    let mut config =
        crate::testing::VirtualDevice::new(crate::KINDLE, 1, "Kindle", device.into()).config();
    config.undescribable_objects = paths.iter().map(|path| (*path).to_owned()).collect();
    let opener: Opener = Box::new(move || {
        use futures::FutureExt;
        mtp_rs::MtpDeviceBuilder::new()
            .open_virtual(config.clone())
            .boxed_local()
    });
    MtpResponder::open(opener, Limits::default()).unwrap()
}

const UNDESCRIBED: [&str; 3] = [
    band_fixtures::DUNE_ANNOTATIONS,
    "documents/My Clippings.txt",
    "documents",
];

#[test]
fn a_folder_with_an_object_that_the_device_does_not_describe_is_a_fault() {
    let dir = tempfile::tempdir().unwrap();
    band_fixtures::write_device(Band::Kindle5_16_6, dir.path()).unwrap();
    for path in UNDESCRIBED {
        let (folder, _) = split(path);
        let whole = open(dir.path(), &[]).list(folder).unwrap();
        assert!(whole.len() > 1, "{path}: the folder has other objects");
        let mut responder = open(dir.path(), &[path]);
        for _ in 0..2 {
            let listed = responder.list(folder);
            assert!(
                matches!(listed, Err(MtpError::Other(_))),
                "{path}: {listed:?}"
            );
        }
    }
}

#[test]
fn a_refresh_keeps_the_file_that_the_device_does_not_describe() {
    let dir = tempfile::tempdir().unwrap();
    let device = dir.path().join("device");
    band_fixtures::write_device(Band::Kindle5_16_6, &device).unwrap();
    let mut mirror = Mirror::open(&dir.path().join("mirror"), Maker::Kindle);
    mirror.refresh(&mut open(&device, &[])).unwrap();
    let files = [
        band_fixtures::DUNE_ANNOTATIONS,
        "documents/My Clippings.txt",
    ];
    for path in UNDESCRIBED {
        let refreshed = mirror.refresh(&mut open(&device, &[path]));
        for file in files {
            assert!(
                mirror.volume().join(file).is_file(),
                "{path}: the mirror lost {file}, and the refresh gave {refreshed:?}"
            );
        }
        assert!(
            matches!(refreshed, Err(MtpError::Other(_))),
            "{path}: {refreshed:?}"
        );
    }
    mirror.refresh(&mut open(&device, &[])).unwrap();
}

#[test]
fn an_object_without_a_name_is_a_fault() {
    let mut object = ObjectInfo::default();
    let nameless = described(Ok(ListingItem::Object(object.clone())));
    let fault = nameless.map_err(|e| MtpError::of(e, "documents"));
    assert!(matches!(fault, Err(MtpError::Other(_))), "{fault:?}");
    object.filename = "Dune.mbp1".to_owned();
    let named = described(Ok(ListingItem::Object(object))).unwrap();
    assert_eq!(named.filename, "Dune.mbp1");
}
