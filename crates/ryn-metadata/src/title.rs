//! The comparison of the title of a query with the title that a source gives.

use unicode_normalization::UnicodeNormalization;

/// `title` in the form that a title search compares: lowercase, with single spaces, in one
/// Unicode form (NFC), with plain apostrophes, quotation marks, and hyphens, and without a
/// series suffix in parentheses, for example `" (Dune Chronicles, #1)"`.
pub(crate) fn normalize_title(title: &str) -> String {
    let title: String = title
        .nfc()
        .map(|c| match c {
            '‘' | '’' | 'ʼ' => '\'',
            '“' | '”' | '„' => '"',
            '\u{2010}' | '\u{2011}' | '–' | '—' => '-',
            c => c,
        })
        .collect();
    let mut title = title.trim();
    if title.ends_with(')')
        && let Some(open) = title.rfind('(')
        && open > 0
    {
        title = title[..open].trim_end();
    }
    title
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
