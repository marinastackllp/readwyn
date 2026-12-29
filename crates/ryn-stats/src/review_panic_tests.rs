use super::percent_of;

#[test]
fn a_share_rounds_down_and_reaches_100_only_for_the_whole() {
    for (part, whole, share) in [
        (0, 3, 0),
        (1, 3, 33),
        (2, 3, 66),
        (199, 200, 99),
        (3, 3, 100),
        // From these numbers on, 100 times the part passes 32 and 64 bits.
        (42_949_673, 42_949_673, 100),
        (u64::MAX / 2, u64::MAX, 49),
        (u64::MAX, u64::MAX, 100),
    ] {
        assert_eq!(percent_of(part, whole), share, "{part} of {whole}");
    }
}
