#![no_main]

use std::cmp::Ordering;

use libfuzzer_sys::fuzz_target;
use ryn_formats::comic::natural_cmp;

const MAX_NAMES: usize = 64;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let mut names: Vec<&str> = text.split('\n').take(MAX_NAMES).collect();
    // The order must be total: antisymmetric, and equal only for equal names.
    for a in &names {
        for b in &names {
            let ab = natural_cmp(a, b);
            assert_eq!(ab, natural_cmp(b, a).reverse(), "{a:?} {b:?}");
            assert_eq!(ab == Ordering::Equal, a == b, "{a:?} {b:?}");
        }
    }
    // The sort of the standard library can panic on an order that is not total.
    names.sort_by(|a, b| natural_cmp(a, b));
    for pair in names.windows(2) {
        assert_ne!(natural_cmp(pair[0], pair[1]), Ordering::Greater, "{pair:?}");
    }
});
