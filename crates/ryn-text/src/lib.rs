//! The text of the UI (`docs/ui/text.md`). Each text that the app shows or speaks is a message
//! of the Fluent files in `locales/<language>/`. The build embeds every language folder in
//! the binary, so the app reads no file at run time.
//!
//! Use the macro [`text!`]: `text!("about-title")` gives a `&'static str`, and
//! `text!("library-books", count = 3)` gives a `String`. A missing message shows its id and
//! never panics; the tests of `tests/ui_text.rs` fail for it.
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::HashMap;
use std::sync::OnceLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use unic_langid::LanguageIdentifier;

/// The value of an argument of a message: a string or a number.
pub use fluent_bundle::FluentValue as Arg;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

pub mod keys;
mod languages;
pub mod line_break;
pub use languages::{
    Decision, Script, decide, draws_before_font, group_digits_in, language_of_system,
    writes_italics,
};

/// The language of the app, and the language of each message that a translation does not
/// have.
pub const DEFAULT_LANGUAGE: &str = "en";

/// The name of the argument that each message gets without the caller: `mac` on macOS,
/// `windows` on Windows, and `linux` on Linux ([`SYSTEM`], also `ryn_api::system::NAME`).
/// A message that names the computer chooses by it. The variant `[mac]` says "this Mac",
/// and the default variant `*[other]` says "this computer": the words of Linux and of every
/// other system. Only a message whose words differ on Windows has a variant `[windows]`:
///
/// ```text
/// about-tagline = { $system ->
///     [mac] Your ebook library, reader and Kobo companion for the Mac.
///     [windows] Your ebook library, reader and Kobo companion for Windows.
///    *[other] Your ebook library, reader and Kobo companion for Linux.
/// }
/// ```
///
/// A caller can give another value, for example in a test of each system. A function of
/// `ryn-view` whose words differ on Windows takes `system: &str`, the value of `$system`,
/// and the UI gives it `ryn_api::system::NAME`. A function whose words are the same on
/// Windows and on Linux takes `mac: bool`, and the UI gives it `ryn_api::system::MAC`.
pub const SYSTEM_ARGUMENT: &str = "system";

/// The value of [`SYSTEM_ARGUMENT`] on this system.
pub const SYSTEM: &str = if cfg!(target_os = "macos") {
    "mac"
} else if cfg!(windows) {
    "windows"
} else {
    "linux"
};

/// The messages of a chain of languages. The first language that has a message gives it.
pub struct Texts {
    /// The first language of the chain.
    language: String,
    bundles: Vec<FluentBundle<FluentResource>>,
    /// The text of each message that needs no argument from the caller.
    plain: HashMap<String, String>,
    errors: Vec<String>,
}

impl Texts {
    /// The messages of `chain`, in order, from `sources`: each language with its files.
    /// The Unicode isolation marks of Fluent (U+2068 and U+2069 around each argument) are
    /// off: the text that the UI draws and that a screen reader speaks has no stray marks.
    /// The plural rules of each language come from Fluent (`intl_pluralrules`), by the
    /// folder name of the language: `zh-Hans` and `pt-BR` take the rules of `zh` and `pt`.
    pub fn from_sources(sources: &[(&str, &[(&str, &str)])], chain: &[&str]) -> Texts {
        let mut bundles = Vec::new();
        let mut errors = Vec::new();
        for language in chain {
            let Some((_, files)) = sources.iter().find(|(name, _)| name == language) else {
                continue;
            };
            // The plural rules of Fluent come from this id.
            let id: LanguageIdentifier = language.parse().unwrap_or_default();
            let mut bundle = FluentBundle::new_concurrent(vec![id]);
            // The text that the UI draws and speaks has no Unicode isolation marks.
            bundle.set_use_isolating(false);
            for (file, source) in *files {
                let resource = match FluentResource::try_new((*source).to_owned()) {
                    Ok(resource) => resource,
                    Err((resource, found)) => {
                        for error in found {
                            errors.push(format!("{language}/{file}: {error:?}"));
                        }
                        resource
                    }
                };
                if let Err(found) = bundle.add_resource(resource) {
                    for error in found {
                        errors.push(format!("{language}/{file}: {error:?}"));
                    }
                }
            }
            bundles.push(bundle);
        }
        let mut texts = Texts {
            language: chain
                .first()
                .copied()
                .unwrap_or(DEFAULT_LANGUAGE)
                .to_owned(),
            bundles,
            plain: HashMap::new(),
            errors,
        };
        let ids: Vec<String> = sources
            .iter()
            .filter(|(name, _)| chain.contains(name))
            .flat_map(|(_, files)| files.iter())
            .flat_map(|(_, source)| message_ids(source))
            .collect();
        for id in ids {
            if texts.plain.contains_key(&id) {
                continue;
            }
            if let Some(text) = texts.format(&id, &[]) {
                texts.plain.insert(id, text);
            }
        }
        texts
    }

    /// The first language of the chain of the messages: a folder of `locales/`.
    pub fn language(&self) -> &str {
        &self.language
    }

    /// The text of message `id`, which takes no argument. The id if no language has the
    /// message, or if the message needs an argument.
    pub fn message<'a>(&'a self, id: &'a str) -> &'a str {
        self.plain.get(id).map_or(id, String::as_str)
    }

    /// The text of message `id` with `args`. The id if no language has the message, or if
    /// an argument of the message is missing.
    pub fn message_with(&self, id: &str, args: &[(&str, Arg<'_>)]) -> String {
        self.format(id, args).unwrap_or_else(|| id.to_owned())
    }

    /// True if a language of the chain has message `id`.
    pub fn has(&self, id: &str) -> bool {
        self.bundles.iter().any(|bundle| bundle.has_message(id))
    }

    /// The syntax errors and the duplicate ids of the files, each with its file.
    pub fn errors(&self) -> Vec<String> {
        self.errors.clone()
    }

    fn format(&self, id: &str, args: &[(&str, Arg<'_>)]) -> Option<String> {
        let (bundle, pattern) = self.bundles.iter().find_map(|bundle| {
            let pattern = bundle.get_message(id)?.value()?;
            Some((bundle, pattern))
        })?;
        let mut fluent_args = FluentArgs::new();
        fluent_args.set(SYSTEM_ARGUMENT, SYSTEM);
        for (name, value) in args {
            fluent_args.set(*name, value.clone());
        }
        let mut errors = Vec::new();
        let text = bundle.format_pattern(pattern, Some(&fluent_args), &mut errors);
        errors.is_empty().then(|| text.into_owned())
    }
}

/// The id of each message of Fluent `source`. A term (`-brand-name`) is not a message.
fn message_ids(source: &str) -> Vec<String> {
    let resource = match FluentResource::try_new(source.to_owned()) {
        Ok(resource) | Err((resource, _)) => resource,
    };
    resource
        .entries()
        .filter_map(|entry| match entry {
            fluent_syntax::ast::Entry::Message(message) => Some(message.id.name.to_owned()),
            _ => None,
        })
        .collect()
}

/// The characters of `script` that the app draws before a font of the script is on this
/// computer ([`languages::draws_before_font`]): the name of the language of the script in
/// `locales/en/`, and the names and the offers of each folder of `locales/` whose language
/// is written in the script. `ryn-make-fonts scripts` (`tools/make-fonts`) makes the small
/// font of each script from them (`docs/ui/design-assets.md`, "The fonts of the scripts").
pub fn chars_before_font(script: Script) -> std::collections::BTreeSet<char> {
    chars_before_font_in(LOCALES, script)
}

/// [`chars_before_font`] of the languages of `sources`.
pub fn chars_before_font_in(
    sources: &[(&str, &[(&str, &str)])],
    script: Script,
) -> std::collections::BTreeSet<char> {
    let own_name = format!("languages-name-{}", script.language().to_ascii_lowercase());
    let mut chars = std::collections::BTreeSet::new();
    for (language, files) in sources {
        let in_script = Script::of_language(language) == Some(script);
        let counts = |id: &str| {
            if in_script {
                languages::draws_before_font(id)
            } else {
                *language == DEFAULT_LANGUAGE && id == own_name
            }
        };
        for (_, source) in *files {
            let resource = match FluentResource::try_new((*source).to_owned()) {
                Ok(resource) | Err((resource, _)) => resource,
            };
            for entry in resource.entries() {
                if let fluent_syntax::ast::Entry::Message(message) = entry
                    && counts(message.id.name)
                {
                    let mut text = String::new();
                    if let Some(pattern) = &message.value {
                        pattern_text(pattern, &mut text);
                    }
                    for attribute in &message.attributes {
                        pattern_text(&attribute.value, &mut text);
                    }
                    chars.extend(text.chars().filter(|c| script.has_char(*c)));
                }
            }
        }
    }
    chars
}

/// The text of each element and each variant of `pattern`, appended to `out`.
fn pattern_text(pattern: &fluent_syntax::ast::Pattern<&str>, out: &mut String) {
    use fluent_syntax::ast::{Expression, InlineExpression, PatternElement};
    fn inline(expression: &InlineExpression<&str>, out: &mut String) {
        match expression {
            InlineExpression::StringLiteral { value } => out.push_str(value),
            InlineExpression::Placeable { expression } => any(expression, out),
            _ => {}
        }
    }
    fn any(expression: &Expression<&str>, out: &mut String) {
        match expression {
            Expression::Inline(expression) => inline(expression, out),
            Expression::Select { variants, .. } => {
                for variant in variants {
                    pattern_text(&variant.value, out);
                }
            }
        }
    }
    for element in &pattern.elements {
        match element {
            PatternElement::TextElement { value } => out.push_str(value),
            PatternElement::Placeable { expression } => any(expression, out),
        }
    }
}

/// The languages of the app, in order: `chosen` if `available` has it, then
/// [`DEFAULT_LANGUAGE`].
pub fn language_chain<'a>(chosen: Option<&str>, available: &[&'a str]) -> Vec<&'a str> {
    let mut chain: Vec<&'a str> = available
        .iter()
        .copied()
        .filter(|language| Some(*language) == chosen && *language != DEFAULT_LANGUAGE)
        .collect();
    chain.extend(
        available
            .iter()
            .copied()
            .filter(|language| *language == DEFAULT_LANGUAGE),
    );
    chain
}

/// The names of the embedded languages: the folders of `locales/`.
pub fn languages() -> Vec<&'static str> {
    LOCALES.iter().map(|(language, _)| *language).collect()
}

/// The embedded Fluent files of `language`, each with its name.
pub fn files(language: &str) -> &'static [(&'static str, &'static str)] {
    LOCALES
        .iter()
        .find(|(name, _)| *name == language)
        .map_or(&[], |(_, files)| *files)
}

/// The decision of the start of the process ([`set_language`]).
static DECISION: OnceLock<Decision> = OnceLock::new();

/// The messages of the app, once they are made.
static TEXTS: OnceLock<Texts> = OnceLock::new();

/// Sets the language of the app with the decision of [`decide`]. Each process calls it at
/// its start, before its core, its window, and its first [`text!`]. False if the texts were
/// already made, or the language was already set: the app then stays in the earlier
/// language. A text that a process makes before this call is thus in English for the life
/// of the process.
pub fn set_language(decision: Decision) -> bool {
    TEXTS.get().is_none() && DECISION.set(decision).is_ok()
}

/// The language that the user wants: the language of the choice or of the system, also if
/// its script has no font and the app is in English ([`Decision::wanted`]).
pub fn wanted_language() -> &'static str {
    DECISION
        .get()
        .map_or_else(language, |decision| decision.wanted.as_str())
}

/// The language of the app: the language of [`set_language`], else the language of
/// the knob [`ryn_knobs::LANGUAGE`], else English. A language that `locales/` does not have is
/// English.
pub fn language() -> &'static str {
    static USED: OnceLock<&'static str> = OnceLock::new();
    USED.get_or_init(|| {
        let variable = ryn_knobs::LANGUAGE.var();
        let chosen = DECISION
            .get()
            .map(|decision| decision.language.as_str())
            .or(variable.as_deref());
        language_chain(chosen, &languages())
            .first()
            .copied()
            .unwrap_or(DEFAULT_LANGUAGE)
    })
}

/// The messages of the app: the language of [`language`], then English. They are made
/// once, at the first text.
pub fn texts() -> &'static Texts {
    TEXTS.get_or_init(|| {
        let chain = language_chain(Some(language()), &languages());
        Texts::from_sources(LOCALES, &chain)
    })
}

/// The messages of `language`, then English, for a text in another language than the
/// language of the app: the offer of a language (`docs/ui/text.md`, "The language of the
/// app"). Each language is made once.
pub fn texts_of(language: &str) -> &'static Texts {
    use std::sync::Mutex;
    static MADE: Mutex<Vec<(String, &'static Texts)>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, texts)) = made.iter().find(|(l, _)| l == language) {
        return texts;
    }
    let chain = language_chain(Some(language), &languages());
    let texts: &'static Texts = Box::leak(Box::new(Texts::from_sources(LOCALES, &chain)));
    made.push((language.to_owned(), texts));
    texts
}

/// `n` with its digits in groups, as the language of the app writes them ("1,204",
/// "1.204"). A number argument of a message has no group separator: 1234 shows as "1234".
/// A count that the UI shows with a separator ("1,204 books") gives two arguments: the
/// number for the selector, and this text for the UI, for example
/// `count = n, shown = grouped(n)` (`grouped` is `ryn_api::group_digits`):
///
/// ```text
/// health-panel-books = { $count ->
///     [one] 1 book
///    *[other] { $shown } books
/// }
/// ```
pub fn group_digits(n: u64) -> String {
    group_digits_in(language(), n)
}

/// The separator of the items of a list in UI text, in the language of the app: ", " in
/// English, "、" in Chinese and Japanese. The message `shared-list-join` holds it between two
/// arguments, so that Fluent keeps its space.
pub fn list_separator() -> &'static str {
    static SEPARATOR: OnceLock<String> = OnceLock::new();
    SEPARATOR.get_or_init(|| crate::text!("shared-list-join", list = "", item = ""))
}

/// The items of a list in UI text, joined with [`list_separator`]: "Kazuo Ishiguro, Susanna
/// Clarke". Each list of names, months, formats, shelves, or facts of a spoken text that
/// the UI shows or speaks joins with it, never with `join(", ")`. A text that names the last
/// item with "and" (`book-list-and`, `stats-list-and`) joins the items before the last with
/// it. [`list_separator`] gives the separator alone, for code that finds a place in the
/// joined text (`ryn_view::library3d::state::search_rows`). A list that a text field shows
/// and reads back keeps the commas that the field reads (`ReaderAppsState::names_text`).
/// `crates/ryn-view/tests/texts_in_chinese.rs` checks the lists in Chinese.
pub fn join_list<I>(items: I) -> String
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let mut joined = String::new();
    for (i, item) in items.into_iter().enumerate() {
        if i > 0 {
            joined.push_str(list_separator());
        }
        joined.push_str(item.as_ref());
    }
    joined
}

/// What stands between two sentences of UI text, in the language of the app: a space in
/// English, nothing in Chinese and Japanese, which write no space after "。". The message
/// `shared-sentence-join` holds it between two arguments, so that Fluent keeps its space.
pub fn sentence_separator() -> &'static str {
    static SEPARATOR: OnceLock<String> = OnceLock::new();
    SEPARATOR.get_or_init(|| crate::text!("shared-sentence-join", text = "", sentence = ""))
}

/// The sentences of one text of the UI, joined with [`sentence_separator`]: "2 changes.
/// Your Kobo keeps the old details until you send the book again." Code that puts a
/// sentence after another sentence joins them with it, never with `push(' ')` or
/// `format!("{a} {b}")`. [`sentence_separator`] gives the separator alone, for code that
/// pushes a sentence onto a text.
pub fn join_sentences<I>(sentences: I) -> String
where
    I: IntoIterator,
    I::Item: AsRef<str>,
{
    let mut joined = String::new();
    for (i, sentence) in sentences.into_iter().enumerate() {
        if i > 0 {
            joined.push_str(sentence_separator());
        }
        joined.push_str(sentence.as_ref());
    }
    joined
}

/// `text` in the quotation marks of the language of the app: "“Persuasion”" in English,
/// "„Persuasion“" in German, "「Persuasion」" in Japanese (the message `shared-quoted`).
/// Each text in quotation marks takes it: do not write `format!("“{title}”")`.
pub fn quoted(text: &str) -> String {
    crate::text!("shared-quoted", text = text)
}

/// A percent in the form of the language of the app: "22%" in English, "22 %" with a
/// no-break space in German, French, and Spanish (the message `shared-percent`). `number`
/// is the number as the UI shows it: "22", "12.5". Each percent that the code makes takes
/// it: do not write `format!("{n}%")`. A message that puts "%" after its own `$percent`
/// writes the form of its language itself.
pub fn percent(number: impl std::fmt::Display) -> String {
    crate::text!("shared-percent", percent = number.to_string())
}

/// The text of message `id` of the app. Use [`text!`].
pub fn message(id: &'static str) -> &'static str {
    texts().message(id)
}

/// The text of message `id` of the app with `args`. Use [`text!`].
pub fn message_with(id: &str, args: &[(&str, Arg<'_>)]) -> String {
    texts().message_with(id, args)
}

/// The text of a message of `locales/`: `text!("about-title")` gives a `&'static str`, and
/// `text!("library-books", count = n)` gives a `String`. The id is a literal, so that the
/// tests can find it (`docs/ui/text.md`).
///
/// `text!` without arguments gives the id for a message that needs an argument: give the
/// arguments, or the test of the messages fails. Give a number with a fraction as a string
/// (`size = size.to_string()`): Fluent formats an `f32` through `f64`, and 17.3 shows as
/// 17.299999237060547. `text!` is not a `const fn`: a `const` or a `static` of UI text
/// becomes a function (`ryn_api::details::pubdate_help`,
/// `ryn_view::settings::state::materials_note`, `ryn_server::server::interrupted_upload`,
/// `ryn_core::libraries::first_library`, `ryn_kindle::collections::restart_title`). A
/// `const` table of data whose field is a message takes a function in that field
/// (`downloads::Words::gone`) or a key.
#[macro_export]
macro_rules! text {
    ($id:literal) => {
        $crate::message($id)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::message_with($id, &[$((stringify!($name), $crate::Arg::from($value))),+])
    };
}

/// The text of a message of `locales/` in `language` (a folder of `locales/`), then in
/// English: the offer of a language shows in that language (`docs/ui/text.md`, "The language of
/// the app"). `text_in!(language, "languages-offer-download")` gives a `&'static str`, and
/// `text_in!(language, "languages-offer", size = s)` gives a `String`. The id is a literal,
/// as in [`text!`].
#[macro_export]
macro_rules! text_in {
    ($language:expr, $id:literal) => {
        $crate::texts_of($language).message($id)
    };
    ($language:expr, $id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::texts_of($language)
            .message_with($id, &[$((stringify!($name), $crate::Arg::from($value))),+])
    };
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
