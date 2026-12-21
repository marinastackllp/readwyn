use super::*;

#[test]
fn only_the_two_identities_of_an_e_reader_have_a_maker() {
    assert_eq!(Maker::of(KINDLE), Some(Maker::Kindle));
    assert_eq!(Maker::of(ANDROID_TOLINO), Some(Maker::Tolino));
    // The identity of each registered virtual device of mtp-rs, and of a phone.
    for other in [(0xFFFF, 0x0001), (0x18D1, 0x4EE1), (0x1949, 0x0004)] {
        let id = UsbId {
            vendor: other.0,
            product: other.1,
        };
        assert_eq!(Maker::of(id), None, "{id:?}");
    }
}

#[test]
fn the_mirror_of_a_device_is_named_like_its_volume() {
    assert_eq!(Maker::Kindle.volume_name(), "Kindle");
    assert_eq!(Maker::Tolino.volume_name(), "tolino");
}

#[test]
fn a_band_hides_a_folder_with_everything_under_it_and_nothing_beside_it() {
    let rules = testing::Rules::new(&["system", ".kss"], &["aax"]);
    assert!(rules.hides("system"));
    assert!(rules.hides("system/version.txt"));
    assert!(!rules.hides("systems"));
    assert!(!rules.hides("documents/system"));
    // The storage keeps the letter case: `System` is another folder.
    assert!(!rules.hides("System"));
    assert!(rules.hides(".kss/x"));
}

#[test]
fn a_time_limit_grows_with_the_size_of_a_transfer() {
    let limits = Limits::default();
    assert!(limits.transfer(0) > limits.call);
    assert!(limits.transfer(100 << 20) > limits.transfer(1 << 20));
    assert_eq!(limits.transfer(u64::MAX), limits.transfer(u64::MAX - 1));
}
