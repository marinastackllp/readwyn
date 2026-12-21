//! Which entries of a comic archive are pages, and the order of the pages.

use std::cmp::Ordering;

const PAGE_EXTENSIONS: [&str; 5] = [".jpg", ".jpeg", ".png", ".gif", ".webp"];

/// True if an entry path names a page image: its name ends in `.jpg`, `.jpeg`, `.png`,
/// `.gif`, or `.webp` (without regard to case), and no part of its path is hidden (starts
/// with `.`) or is `__MACOSX`. The caller checks that the entry is a file.
pub fn is_page_name(name: &str) -> bool {
    let lower = name.to_lowercase();
    PAGE_EXTENSIONS.iter().any(|ext| lower.ends_with(ext)) && !is_junk_path(name)
}

/// True if a part of the path starts with `.` or is `__MACOSX`: files that an archiver
/// or an operating system adds, not the comic.
pub(crate) fn is_junk_path(name: &str) -> bool {
    name.split(['/', '\\'])
        .any(|part| part.starts_with('.') && part != "." || part == "__MACOSX")
}

/// The entry path that the reader uses for a name as the archive stores it:
///
/// - The name gets the clean text rule (`ryn_parse::clean`, `docs/security.md`, "Clean
///   text"): the placeholder of a page, a bookmark, and the reading position show it.
/// - A backslash separates folders, as a slash does, and becomes a slash: each file that
///   the app writes (the reading copy) has a slash between the folders of a name.
/// - The path loses leading slashes, `./` parts, and a drive (`C:`) at the start.
///
/// `None` if the path has a `..` part or nothing stays: the reader ignores the entry, so
/// that a copy never writes a path outside its folder. The scan, the copy, and
/// [`super::ZipPages`] use this one rule, so a page keeps its name in each of them.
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

/// True if an entry path names a `ComicInfo.xml` file (without regard to case). An entry
/// in `__MACOSX` or in a hidden folder (a part that starts with `.`, [`is_junk_path`])
/// does not count.
pub(crate) fn is_comic_info_name(name: &str) -> bool {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    file.eq_ignore_ascii_case("ComicInfo.xml") && !is_junk_path(name)
}

/// The `ComicInfo.xml` to read of several: the one at the root first, else the
/// shallowest. Of two at the same depth, the first in natural order wins. Returns an
/// index into `names`. Each name gets its key once.
pub(crate) fn choose_comic_info<S: AsRef<str>>(names: &[S]) -> Option<usize> {
    names
        .iter()
        .enumerate()
        .min_by_key(|&(_, name)| comic_info_rank(name.as_ref()))
        .map(|(index, _)| index)
}

/// True if the `ComicInfo.xml` named `name` comes before the one named `best` by the
/// rule of [`choose_comic_info`]: a reader that meets the candidates one by one keeps
/// only the best so far.
pub(crate) fn comic_info_before(name: &str, best: &str) -> bool {
    comic_info_rank(name) < comic_info_rank(best)
}

/// The rank of a `ComicInfo.xml` candidate: its depth, then its name in natural order.
fn comic_info_rank(name: &str) -> (usize, NaturalKey, &str) {
    let depth = name.trim_start_matches("./").matches(['/', '\\']).count();
    (depth, NaturalKey::new(name), name)
}

/// Compares two entry paths in natural order, without regard to case.
///
/// - A run of digits compares as a number: `page2` comes before `page10`.
/// - A folder separator (`/` or `\`) comes before every other character, so the pages
///   of a folder come before those of a folder whose name adds a suffix:
///   `Chapter 1/01.jpg` before `Chapter 1.5/01.jpg`.
/// - Other characters compare by their lowercase form.
/// - If two paths are equal by these rules, the path with fewer leading zeros at the
///   first run that differs in its zeros comes first (`p7` before `p007`), then the plain
///   byte order decides. The order is total.
///
/// A sort of many paths makes the key of each path once ([`natural_order`]).
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    NaturalKey::new(a)
        .cmp(&NaturalKey::new(b))
        .then_with(|| a.cmp(b))
}

/// The indices of `items` in the natural order of their names ([`natural_cmp`]). Items
/// with the same name keep their order. The key of each name is made once, so a
/// comparison is a comparison of bytes, also for long names with many runs of digits
/// (`docs/security.md`).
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

/// The token of a folder separator in [`NaturalKey`]: before every other token, so the
/// pages of a folder come before those of a folder whose name adds a suffix.
const SEPARATOR: [u8; 2] = [0, 0];

/// The token of U+0000 in [`NaturalKey`]: after [`SEPARATOR`], before every other token.
/// Its UTF-8 (one zero byte) would be the start of [`SEPARATOR`].
const NUL: [u8; 2] = [0, 1];

/// The key of an entry path in natural order, without the last rule (the byte order of
/// the paths). Its derived order is the order of [`natural_cmp`]:
///
/// - `order` holds a token for each character and each run of digits, in an encoding
///   whose byte order is the natural order. A folder separator (`/` or `\`) is
///   [`SEPARATOR`], and U+0000 is [`NUL`]: they come before every other token. Another
///   character is the UTF-8 of its lowercase form. A run of digits is a byte from `0` to `9` (the count of its digits without
///   the leading zeros, 1 to 9, or `9` and the count), then its digits without the leading
///   zeros. So a run sorts among the characters where a digit does, and two runs compare
///   by their count of digits, then by their digits. No token is the start of another.
/// - `zeros` holds the count of the leading zeros of each run, in an encoding whose byte
///   order is the order of the counts.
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

/// Appends `count` in an encoding whose byte order is the order of the counts, and in
/// which no count is the start of another: one byte below 0xF0, else 0xF0 plus the
/// count of its bytes, then its bytes from the highest.
fn push_count(out: &mut Vec<u8>, count: u64) {
    match u8::try_from(count) {
        Ok(byte) if byte < 0xF0 => out.push(byte),
        _ => {
            let bytes = count.to_be_bytes();
            let skip = bytes.iter().take_while(|&&b| b == 0).count();
            // `skip` is at most 7: the count is at least 0xF0.
            out.push(0xF0 + (8 - skip) as u8);
            out.extend_from_slice(&bytes[skip..]);
        }
    }
}

/// The first character of the lowercase form of `c`.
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
