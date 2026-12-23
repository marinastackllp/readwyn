use std::cmp::Ordering;

pub use ryn_search::loose::fold;
pub(crate) use ryn_search::loose::fold_char;

pub fn collation_key(text: &str) -> String {
    let folded = fold(text);
    let mut key = String::with_capacity(folded.len());
    let mut space = false;
    for c in folded.chars() {
        if c == '\'' {
            continue;
        }
        // The decomposition splits off the voiced-sound marks of kana. They stay.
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
