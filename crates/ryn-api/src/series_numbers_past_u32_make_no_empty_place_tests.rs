use super::tests::shown;

#[test]
fn a_number_past_the_last_u32_makes_no_empty_place() {
    for (numbers, places) in [
        (
            [1.0, 4_294_967_295.0],
            &["1", "-2..4294967294", "4294967295"][..],
        ),
        ([1.0, 5_000_000_000.0], &["1", "5000000000"]),
        (
            [5_000_000_000.0, 5_000_000_002.0],
            &["5000000000", "5000000002"],
        ),
    ] {
        assert_eq!(shown(&numbers), places, "{numbers:?}");
    }
}
