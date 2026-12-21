//! Text without case and accents, for the order of the books ([`crate::order`]) and for
//! search ([`crate::search`]).

use std::cmp::Ordering;

/// The fold of the searches of the library: lower case, without accents, and with the
/// letters that have no decomposition written out. The library search and the offline
/// search fold the same way (`ryn_search::loose`).
pub use ryn_search::loose::fold;
pub(crate) use ryn_search::loose::fold_char;

/// The key that the order of the books compares: the folded text without apostrophes,
/// with each run of other characters that are not letters or digits as one space.
pub fn collation_key(text: &str) -> String {
    let folded = fold(text);
    let mut key = String::with_capacity(folded.len());
    let mut space = false;
    for c in folded.chars() {
        if c == '\'' {
            continue;
        }
        // The voiced-sound marks of kana, which the decomposition splits off, stay.
        if c.is_alphanumeric() || matches!(c, '\u{3099}' | '\u{309a}') {
            if space && !key.is_empty() {
                key.push(' ');
            }
            space = false;
            key.push(c);
        } else {
            space = true;
        }
    }
    key
}

/// Compares two collation keys ([`collation_key`]). A run of digits compares as a
/// number, so "Book 2" comes before "Book 10".
pub fn collate(a: &str, b: &str) -> Ordering {
    let mut a = a.chars().peekable();
    let mut b = b.chars().peekable();
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let da = digits(&mut a);
                let db = digits(&mut b);
                let ord = da.len().cmp(&db.len()).then_with(|| da.cmp(&db));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(x), Some(y)) => {
                if x != y {
                    return x.cmp(&y);
                }
                a.next();
                b.next();
            }
        }
    }
}

/// The digits of a run, without leading zeros.
fn digits(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> String {
    let mut run = String::new();
    while let Some(&c) = chars.peek() {
        if !c.is_ascii_digit() {
            break;
        }
        if !(run.is_empty() && c == '0') {
            run.push(c);
        }
        chars.next();
    }
    run
}

#[cfg(test)]
#[path = "fold_tests.rs"]
mod tests;
