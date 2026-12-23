use std::cmp::Ordering;

const PAGE_EXTENSIONS: [&str; 5] = [".jpg", ".jpeg", ".png", ".gif", ".webp"];

pub fn is_page_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    PAGE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext)) && !is_junk_path(name)
}

pub(crate) fn is_junk_path(name: &str) -> bool {
    name.split(['/', '\\'])
        .any(|part| part.starts_with('.') && part != "." || part == "__MACOSX")
}

/// Drops a name with a `..` part, so that a copy never writes a path outside its folder.
pub(crate) fn normalize_entry_name(raw: &str) -> Option<String> {
    let clean = ryn_parse::clean::clean_text(raw).replace('\\', "/");
    let mut name = clean.as_str();
    loop {
        let before = name.len();
        name = name.trim_start_matches('/');
        name = name.strip_prefix("./").unwrap_or(name);
        let bytes = name.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            name = &name[2..];
        }
        if name.len() == before {
            break;
        }
    }
    if name.is_empty() || name.split('/').any(|part| part == "..") {
        return None;
    }
    Some(name.to_owned())
}

pub(crate) fn is_comic_info_name(name: &str) -> bool {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    file.eq_ignore_ascii_case("ComicInfo.xml") && !is_junk_path(name)
}

pub(crate) fn choose_comic_info<S: AsRef<str>>(names: &[S]) -> Option<usize> {
    names
        .iter()
        .enumerate()
        .min_by_key(|&(_, name)| comic_info_rank(name.as_ref()))
        .map(|(index, _)| index)
}

pub(crate) fn comic_info_before(name: &str, best: &str) -> bool {
    comic_info_rank(name) < comic_info_rank(best)
}

fn comic_info_rank(name: &str) -> (usize, NaturalKey, &str) {
    let depth = name.trim_start_matches("./").matches(['/', '\\']).count();
    (depth, NaturalKey::new(name), name)
}

pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    NaturalKey::new(a)
        .cmp(&NaturalKey::new(b))
        .then_with(|| a.cmp(b))
}

pub(crate) fn natural_order<T>(items: &[T], name: impl Fn(&T) -> &str) -> Vec<usize> {
    let keys: Vec<NaturalKey> = items
        .iter()
        .map(|item| NaturalKey::new(name(item)))
        .collect();
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        keys[a]
            .cmp(&keys[b])
            .then_with(|| name(&items[a]).cmp(name(&items[b])))
    });
    order
}

/// Before every other token: the pages of a folder come before those of a folder whose name adds a
/// suffix.
const SEPARATOR: [u8; 2] = [0, 0];

/// The UTF-8 of U+0000 (one zero byte) would be the start of [`SEPARATOR`].
const NUL: [u8; 2] = [0, 1];

/// `order` holds a token for each character and each run of digits. The byte order of the tokens is
/// the natural order, and no token is the start of another.
/// A run of digits starts with the count of its digits as a byte from `0` to `9`: a run sorts where
/// a digit does, and a longer number comes later.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct NaturalKey {
    order: Vec<u8>,
    zeros: Vec<u8>,
}

impl NaturalKey {
    pub(crate) fn new(name: &str) -> NaturalKey {
        let mut order = Vec::with_capacity(name.len());
        let mut zeros = Vec::new();
        let bytes = name.as_bytes();
        let mut at = 0;
        while at < bytes.len() {
            if bytes[at].is_ascii_digit() {
                let end = bytes[at..]
                    .iter()
                    .position(|b| !b.is_ascii_digit())
                    .map_or(bytes.len(), |n| at + n);
                let run = &bytes[at..end];
                let leading = run.iter().take_while(|&&b| b == b'0').count();
                let leading = leading.min(run.len() - 1);
                let digits = &run[leading..];
                match u8::try_from(digits.len()) {
                    Ok(count @ 1..=9) => order.push(b'0' + count - 1),
                    _ => {
                        order.push(b'9');
                        push_count(&mut order, digits.len() as u64);
                    }
                }
                order.extend(digits.iter().map(|d| d - b'0'));
                push_count(&mut zeros, leading as u64);
                at = end;
                continue;
            }
            let Some(c) = name.get(at..).and_then(|rest| rest.chars().next()) else {
                break;
            };
            match c {
                '/' | '\\' => order.extend_from_slice(&SEPARATOR),
                '\0' => order.extend_from_slice(&NUL),
                _ => {
                    let mut utf8 = [0; 4];
                    order.extend_from_slice(lower(c).encode_utf8(&mut utf8).as_bytes());
                }
            }
            at += c.len_utf8();
        }
        NaturalKey { order, zeros }
    }
}

/// The byte order of the encoding is the order of the counts, and no count is the start of another.
fn push_count(out: &mut Vec<u8>, count: u64) {
    match u8::try_from(count) {
        Ok(byte) if byte < 0xF0 => out.push(byte),
        _ => {
            let bytes = count.to_be_bytes();
            let skip = bytes.iter().take_while(|&&b| b == 0).count();
            out.push(0xF0 + (8 - skip) as u8);
            out.extend_from_slice(&bytes[skip..]);
        }
    }
}

fn lower(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

#[cfg(test)]
#[path = "order_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "order_names_tests.rs"]
mod names_tests;

#[cfg(test)]
#[path = "order_sort_keys_tests.rs"]
mod sort_keys_tests;
