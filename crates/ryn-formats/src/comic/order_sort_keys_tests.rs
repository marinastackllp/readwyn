//! The natural order by keys made once: the same order as the rules, for every pair.

use super::*;

/// The rules of the natural order, compared character by character: the reference of
/// [`NaturalKey`].
fn reference_cmp(a: &str, b: &str) -> Ordering {
    let mut zeros = Ordering::Equal;
    let (a_chars, b_chars): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let (mut i, mut j) = (0, 0);
    let run = |chars: &[char], start: usize| {
        let end = chars[start..]
            .iter()
            .position(|c| !c.is_ascii_digit())
            .map_or(chars.len(), |n| start + n);
        let leading = chars[start..end]
            .iter()
            .take_while(|&&c| c == '0')
            .count()
            .min(end - start - 1);
        (end, leading)
    };
    while i < a_chars.len() && j < b_chars.len() {
        let (ca, cb) = (a_chars[i], b_chars[j]);
        if ca.is_ascii_digit() && cb.is_ascii_digit() {
            let (a_end, a_zeros) = run(&a_chars, i);
            let (b_end, b_zeros) = run(&b_chars, j);
            let a_digits = &a_chars[i + a_zeros..a_end];
            let b_digits = &b_chars[j + b_zeros..b_end];
            let by_value = a_digits
                .len()
                .cmp(&b_digits.len())
                .then_with(|| a_digits.cmp(b_digits));
            if by_value != Ordering::Equal {
                return by_value;
            }
            if zeros == Ordering::Equal {
                zeros = a_zeros.cmp(&b_zeros);
            }
            (i, j) = (a_end, b_end);
            continue;
        }
        let by_char = char_key(ca).cmp(&char_key(cb));
        if by_char != Ordering::Equal {
            return by_char;
        }
        (i, j) = (i + 1, j + 1);
    }
    (a_chars.len() - i)
        .cmp(&(b_chars.len() - j))
        .then(zeros)
        .then_with(|| a.cmp(b))
}

/// The key of a character in the rules: a folder separator before every other character,
/// then the lowercase form.
fn char_key(c: char) -> (bool, char) {
    if c == '/' || c == '\\' {
        (false, '/')
    } else {
        (true, lower(c))
    }
}

/// Names of up to 12 characters from a small alphabet: digits, letters of both cases,
/// separators, and letters outside ASCII.
fn names(count: usize) -> Vec<String> {
    let alphabet: Vec<char> = "0019aAbZ-/._ éÉİß\u{0}".chars().collect();
    let mut seed: u64 = 2026;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) as usize
    };
    (0..count)
        .map(|_| {
            let mut name = String::new();
            for _ in 0..next() % 13 {
                name.push(alphabet[next() % alphabet.len()]);
            }
            name
        })
        .collect()
}

#[test]
fn the_keys_give_the_order_of_the_rules() {
    let mut names = names(400);
    // Long runs, runs with leading zeros, and runs of more than 9 and 240 digits.
    for name in [
        "p7",
        "p007",
        "p0",
        "p00",
        "p10",
        "p9",
        "p0000000000",
        "p01234567890",
        "p1234567890",
        "p99999999999999999999999",
        "p100000000000000000000000",
    ] {
        names.push(name.to_owned());
    }
    names.push(format!("p{}", "9".repeat(240)));
    names.push(format!("p1{}", "0".repeat(240)));
    names.push(format!("p00{}", "9".repeat(300)));
    for a in &names {
        for b in &names {
            assert_eq!(natural_cmp(a, b), reference_cmp(a, b), "{a:?} {b:?}");
        }
    }
}

#[test]
fn the_order_of_many_names_keeps_equal_names_in_place() {
    let items = [
        ("p10.jpg", 0),
        ("p2.jpg", 1),
        ("P2.jpg", 2),
        ("p2.jpg", 3),
        ("p002.jpg", 4),
        ("a/p1.jpg", 5),
    ];
    let order = natural_order(&items, |item| item.0);
    let sorted: Vec<usize> = order.iter().map(|&i| items[i].1).collect();
    assert_eq!(sorted, [5, 2, 1, 3, 4, 0]);
}

#[test]
fn the_comic_info_before_another_is_the_shallower_then_the_first_in_natural_order() {
    assert!(comic_info_before("ComicInfo.xml", "a/ComicInfo.xml"));
    assert!(comic_info_before("a2/ComicInfo.xml", "a10/ComicInfo.xml"));
    assert!(!comic_info_before("a10/ComicInfo.xml", "a2/ComicInfo.xml"));
    assert!(!comic_info_before("ComicInfo.xml", "ComicInfo.xml"));
}
