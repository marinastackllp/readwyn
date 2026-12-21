use super::*;

#[test]
fn the_same_book_gives_the_same_values() {
    let values = |id: u64, salt: &str| -> Vec<u64> {
        let mut rng = Rng::for_book(BookId(id), salt);
        (0..4).map(|_| rng.next_u64()).collect()
    };
    let (a, b) = (values(7, "size"), values(7, "size"));
    assert_eq!(a, b);
    assert_ne!(
        Rng::for_book(BookId(7), "size").next_u64(),
        Rng::for_book(BookId(8), "size").next_u64()
    );
    assert_ne!(
        Rng::for_book(BookId(7), "size").next_u64(),
        Rng::for_book(BookId(7), "place").next_u64()
    );
}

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

/// The place of each book stays the same across versions: the seed of a book is the
/// 64-bit FNV-1a of its ID (little-endian), "#", and the salt.
#[test]
fn the_seed_of_a_book_is_the_fnv1a_of_its_id_and_salt() {
    assert_eq!(
        Rng::for_book(BookId(7), "size").state,
        0xd8ec_b1f9_9e5e_78b2
    );
}
