use unicode_normalization::UnicodeNormalization;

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
