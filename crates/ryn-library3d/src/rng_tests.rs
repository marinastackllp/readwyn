use super::*;

#[test]
fn values_stay_in_their_range_and_spread() {
    let mut rng = Rng::new(1);
    let mut sum = 0.0;
    let mut sq = 0.0;
    let n = 20_000;
    for _ in 0..n {
        let x = rng.range(-1.0, 1.0);
        assert!((-1.0..1.0).contains(&x));
        let z = rng.normal(0.0, 1.0);
        sum += z;
        sq += z * z;
    }
    let mean = sum / n as f64;
    let sd = (sq / n as f64 - mean * mean).sqrt();
    assert!(mean.abs() < 0.03, "{mean}");
    assert!((sd - 1.0).abs() < 0.03, "{sd}");
}

/// The place of each book stays the same across versions.
#[test]
fn the_values_of_a_book_come_from_the_fnv1a_of_its_id_and_salt() {
    let mut rng = Rng::for_book(BookId(7), "size");
    assert_eq!(rng.state, 0xd8ec_b1f9_9e5e_78b2);
    assert_eq!(
        [rng.next_u64(), rng.next_u64()],
        [0xb23c_1bda_5ad5_60e9, 0x670e_83b2_4e45_6398]
    );
}
