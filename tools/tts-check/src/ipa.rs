pub fn normalize(ipa: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let mut out = String::with_capacity(ipa.len());
    let mut in_switch = false;
    for c in ipa.nfd() {
        match c {
            '(' => in_switch = true,
            ')' => in_switch = false,
            _ if in_switch => {}
            'ˈ' | 'ˌ' | 'ː' | 'ˑ' | '\u{0361}' | '\u{035C}' | '‿' | '-' => {}
            'g' => out.push('ɡ'),
            c if c.is_whitespace() => {}
            c if c.is_ascii_punctuation() => {}
            '¡' | '¿' | '«' | '»' | '“' | '”' | '…' | '—' | '–' => {}
            c => out.push(c),
        }
    }
    out
}

pub fn units(ipa: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in ipa.chars() {
        let diacritic = ('\u{0300}'..='\u{036F}').contains(&c);
        match out.last_mut() {
            Some(last) if diacritic => last.push(c),
            _ => out.push(c.to_string()),
        }
    }
    out
}

pub fn distance(a: &str, b: &str) -> usize {
    let (a, b) = (units(a), units(b));
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.iter().enumerate() {
        let mut row = vec![i + 1; b.len() + 1];
        for (j, y) in b.iter().enumerate() {
            row[j + 1] = (prev[j] + usize::from(x != y))
                .min(prev[j + 1] + 1)
                .min(row[j] + 1);
        }
        prev = row;
    }
    prev[b.len()]
}

#[cfg(test)]
#[path = "ipa_tests.rs"]
mod tests;
