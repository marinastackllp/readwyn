//! The languages of the menu entry and of the AppStream metadata of Linux (`docs/platforms/linux.md`,
//! "Packages"). The files of `linux/app/` are templates: a value `@<id>@` is a message of
//! `locales/`. A line with a message gives the English line, then a line for each locale of
//! each language whose folder has the message.

use crate::{Catalog, MESSAGES};

/// The value of `$system` on Linux.
const SYSTEM: &str = "linux";

/// The kind of a file of `linux/app/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A desktop entry: a line `Key=@<id>@` gives `Key[<locale>]=` for each translation.
    Desktop,
    /// AppStream metadata: a line `<tag>@<id>@</tag>` gives `<tag xml:lang="<locale>">`.
    Metainfo,
}

impl Kind {
    /// The kind of the file `name`, by its extension.
    pub fn of_file(name: &str) -> Option<Kind> {
        if name.ends_with(".desktop") {
            Some(Kind::Desktop)
        } else if name.ends_with(".xml") {
            Some(Kind::Metainfo)
        } else {
            None
        }
    }
}

/// `template` with the text of each message in English and in each language of `catalog`
/// whose folder has it. An error for a message that is not in [`MESSAGES`], and for a line
/// of a message that does not have the form of `kind`.
pub fn expand(template: &str, kind: Kind, catalog: &Catalog) -> Result<String, String> {
    let mut out = String::with_capacity(template.len() * 2);
    for line in template.split_inclusive('\n') {
        let (body, end) = match line.strip_suffix('\n') {
            Some(body) => (body, "\n"),
            None => (line, ""),
        };
        let Some((before, id, after)) = placeholder(body) else {
            out.push_str(line);
            continue;
        };
        if !MESSAGES.contains(&id) {
            return Err(format!("{body}: {id} is not a message of the packages"));
        }
        let translations = catalog.translations(id, SYSTEM)?;
        for (n, (language, text)) in translations.iter().enumerate() {
            let value = match kind {
                Kind::Desktop => desktop_value(text),
                Kind::Metainfo => ryn_parse::escape::xml(text),
            };
            // The first is English (`Catalog::translations`): the line without a locale.
            let starts = if n == 0 {
                vec![check(before, after, kind).map_err(|e| format!("{body}: {e}"))?]
            } else {
                locales(language)
                    .iter()
                    .map(|locale| with_locale(before, locale, kind))
                    .collect()
            };
            for start in starts {
                out.push_str(&start);
                out.push_str(&value);
                out.push_str(after);
                out.push_str(end);
            }
        }
    }
    Ok(out)
}

/// The locales of the system that choose the language folder `language` in the app
/// (`ryn_text::language_of_system`). The menu entry and AppStream use them, not the names
/// of the folders: `zh-Hans` gives `zh_CN` and `zh_SG`, `zh-Hant` gives `zh_TW`, `zh_HK`,
/// and `zh_MO`, and `pt-BR` gives `pt`, so that Portuguese of Portugal also gets it, as in
/// the app. Another folder gives its name with `_` for `-`.
pub fn locales(language: &str) -> Vec<String> {
    let fixed: &[&str] = match language {
        "zh-Hans" => &["zh_CN", "zh_SG"],
        "zh-Hant" => &["zh_TW", "zh_HK", "zh_MO"],
        // The app gives each Portuguese the translation of Brazil.
        "pt-BR" => &["pt"],
        _ => &[],
    };
    if fixed.is_empty() {
        vec![language.replace('-', "_")]
    } else {
        fixed.iter().map(|locale| (*locale).to_owned()).collect()
    }
}

/// The text before the first `@<id>@` of `line`, the id, and the text after it.
fn placeholder(line: &str) -> Option<(&str, &str, &str)> {
    let open = line.find('@')?;
    let close = open + 1 + line[open + 1..].find('@')?;
    let id = &line[open + 1..close];
    let is_id = id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    is_id.then(|| (&line[..open], id, &line[close + 1..]))
}

/// `before` if the line of a message has the form of `kind`: `Key=` and nothing after the
/// message, or `<tag>` and `</tag>`.
fn check(before: &str, after: &str, kind: Kind) -> Result<String, String> {
    let fits = match kind {
        Kind::Desktop => {
            before.strip_suffix('=').is_some_and(|key| {
                !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
            }) && after.is_empty()
        }
        Kind::Metainfo => {
            let tag = before.trim_start();
            let name = tag.strip_prefix('<').and_then(|t| t.strip_suffix('>'));
            name.is_some_and(|name| {
                !name.is_empty()
                    && name
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                    && after == format!("</{name}>")
            })
        }
    };
    if fits {
        Ok(before.to_owned())
    } else {
        Err("the message is not the whole value".to_owned())
    }
}

/// The start of the line of a message for `locale`. `before` has the form of `kind`
/// ([`check`]).
fn with_locale(before: &str, locale: &str, kind: Kind) -> String {
    match kind {
        Kind::Desktop => {
            let key = before.strip_suffix('=').unwrap_or(before);
            format!("{key}[{locale}]=")
        }
        Kind::Metainfo => {
            let tag = before.strip_suffix('>').unwrap_or(before);
            format!("{tag} xml:lang=\"{locale}\">")
        }
    }
}

/// `text` as the value of a key of a desktop entry.
fn desktop_value(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
#[path = "linux_tests.rs"]
mod tests;
