use super::*;

#[test]
fn only_the_two_identities_of_an_e_reader_have_a_maker() {
    for (vendor, product, maker) in [
        (0x1949, 0x9981, Some(Maker::Kindle)),
        (0x4173, 0x8000, Some(Maker::Tolino)),
        (0xFFFF, 0x0001, None),
        (0x18D1, 0x4EE1, None),
        (0x1949, 0x0004, None),
    ] {
        let id = UsbId { vendor, product };
        assert_eq!(Maker::of(id), maker, "{id:?}");
    }
}

#[test]
fn the_mirror_of_a_device_is_named_like_its_volume() {
    assert_eq!(Maker::Kindle.volume_name(), "Kindle");
    assert_eq!(Maker::Tolino.volume_name(), "tolino");
}

#[test]
fn a_time_limit_grows_with_the_size_of_a_transfer() {
    let limits = Limits::default();
    assert!(limits.transfer(0) > limits.call);
    assert!(limits.transfer(100 << 20) > limits.transfer(1 << 20));
    assert_eq!(limits.transfer(u64::MAX), limits.transfer(u64::MAX - 1));
}
