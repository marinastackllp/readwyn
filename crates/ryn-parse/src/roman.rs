//! The value of a Roman numeral.

/// The value of `word` as a Roman numeral in capitals ("XIV" is 14), from 1 to 3999, in
/// the standard form only: "IIII" and "IL" are no numerals.
pub fn roman(word: &str) -> Option<u64> {
    if word.is_empty() || word.len() > 15 {
        return None;
    }
    let values: Vec<i64> = word
        .chars()
        .map(|c| match c {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => 0,
        })
        .collect();
    if values.contains(&0) {
        return None;
    }
    let mut n = 0i64;
    for (i, &v) in values.iter().enumerate() {
        if values.get(i + 1).is_some_and(|&next| next > v) {
            n -= v;
        } else {
            n += v;
        }
    }
    let n = u64::try_from(n).ok().filter(|n| (1..4000).contains(n))?;
    (to_roman(n) == word).then_some(n)
}

/// The standard form of `n` as a Roman numeral.
fn to_roman(mut n: u64) -> String {
    const PARTS: [(u64, &str); 13] = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (value, letters) in PARTS {
        while n >= value {
            out.push_str(letters);
            n -= value;
        }
    }
    out
}

#[cfg(test)]
#[path = "roman_tests.rs"]
mod tests;
