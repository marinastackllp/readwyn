//! The text of the UI.
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource};
use unic_langid::LanguageIdentifier;

pub use fluent_bundle::FluentValue as Arg;

include!(concat!(env!("OUT_DIR"), "/locales.rs"));

pub mod keys;
mod languages;
pub mod line_break;
pub use languages::{
    Decision, Script, decide, draws_before_font, group_digits_in, language_of_system,
    writes_italics,
};

pub const DEFAULT_LANGUAGE: &str = "en";

pub const SYSTEM_ARGUMENT: &str = "system";

pub const SYSTEM: &str = if cfg!(target_os = "macos") {
    "mac"
} else if cfg!(windows) {
    "windows"
} else {
    "linux"
};

pub struct Texts {
    language: String,
    chain: Vec<Arc<Messages>>,
}

struct Messages {
    bundle: FluentBundle<FluentResource>,
    /// Each message with a value. `None`: the message has no text without arguments.
    plain: HashMap<String, OnceLock<Option<String>>>,
    errors: Vec<String>,
}

impl Messages {
    fn read(language: &str, files: &[(&str, &str)]) -> Messages {
        let mut errors = Vec::new();
        let mut plain = HashMap::new();
        let id: LanguageIdentifier = language.parse().unwrap_or_default();
        let mut bundle = FluentBundle::new_concurrent(vec![id]);
        bundle.set_use_isolating(false);
        for (file, source) in files {
            let resource = match FluentResource::try_new((*source).to_owned()) {
                Ok(resource) => resource,
                Err((resource, found)) => {
                    for error in found {
                        errors.push(format!("{language}/{file}: {error:?}"));
                    }
                    resource
                }
            };
            for id in ids_with_a_value(&resource) {
                plain.entry(id.to_owned()).or_insert_with(OnceLock::new);
            }
            if let Err(found) = bundle.add_resource(resource) {
                for error in found {
                    errors.push(format!("{language}/{file}: {error:?}"));
                }
            }
        }
        Messages {
            bundle,
            plain,
            errors,
        }
    }

    /// Each chain ends with English, so the texts of two languages share its messages.
    fn of_app(language: &'static str) -> Arc<Messages> {
        static READ: Mutex<Vec<(&str, Arc<Messages>)>> = Mutex::new(Vec::new());
        let mut read = READ.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, messages)) = read.iter().find(|(l, _)| *l == language) {
            return messages.clone();
        }
        let messages = Arc::new(Messages::read(language, files(language)));
        read.push((language, messages.clone()));
        messages
    }

    /// The outer `None`: this language has no value for `id`. The inner `None`: the value does not
    /// format with `args`.
    fn format(&self, id: &str, args: &[(&str, Arg<'_>)]) -> Option<Option<String>> {
        let pattern = self.bundle.get_message(id)?.value()?;
        let mut fluent_args = FluentArgs::new();
        fluent_args.set(SYSTEM_ARGUMENT, SYSTEM);
        for (name, value) in args {
            fluent_args.set(*name, value.clone());
        }
        let mut errors = Vec::new();
        let text = self
            .bundle
            .format_pattern(pattern, Some(&fluent_args), &mut errors);
        Some(errors.is_empty().then(|| text.into_owned()))
    }
}

impl Texts {
    pub fn from_sources(sources: &[(&str, &[(&str, &str)])], chain: &[&str]) -> Texts {
        let read = |language: &&str| {
            let (_, files) = sources.iter().find(|(name, _)| name == language)?;
            Some(Arc::new(Messages::read(language, files)))
        };
        Texts::of_chain(chain, chain.iter().filter_map(read).collect())
    }

    fn of_app(chosen: &str) -> Texts {
        let chain = language_chain(Some(chosen), &languages());
        let messages = chain.iter().map(|language| Messages::of_app(language));
        Texts::of_chain(&chain, messages.collect())
    }

    fn of_chain(languages: &[&str], chain: Vec<Arc<Messages>>) -> Texts {
        let language = languages.first().copied().unwrap_or(DEFAULT_LANGUAGE);
        Texts {
            language: language.to_owned(),
            chain,
        }
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn message<'a>(&'a self, id: &'a str) -> &'a str {
        let text = self.chain.iter().find_map(|messages| {
            let text = messages.plain.get(id)?;
            Some(text.get_or_init(|| messages.format(id, &[]).flatten()))
        });
        text.and_then(Option::as_deref).unwrap_or(id)
    }

    pub fn message_with(&self, id: &str, args: &[(&str, Arg<'_>)]) -> String {
        let text = self.chain.iter().find_map(|m| m.format(id, args)).flatten();
        text.unwrap_or_else(|| id.to_owned())
    }

    pub fn has(&self, id: &str) -> bool {
        self.chain.iter().any(|m| m.bundle.has_message(id))
    }

    pub fn errors(&self) -> Vec<String> {
        let errors = self.chain.iter().flat_map(|m| &m.errors);
        errors.cloned().collect()
    }
}

fn ids_with_a_value(resource: &FluentResource) -> impl Iterator<Item = &str> {
    resource.entries().filter_map(|entry| match entry {
        fluent_syntax::ast::Entry::Message(message) => {
            message.value.as_ref().map(|_| message.id.name)
        }
        _ => None,
    })
}

pub fn chars_before_font(script: Script) -> std::collections::BTreeSet<char> {
    chars_before_font_in(LOCALES, script)
}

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

pub fn languages() -> Vec<&'static str> {
    LOCALES.iter().map(|(language, _)| *language).collect()
}

pub fn files(language: &str) -> &'static [(&'static str, &'static str)] {
    LOCALES
        .iter()
        .find(|(name, _)| *name == language)
        .map_or(&[], |(_, files)| *files)
}

/// Only the messages of one file, for a check of each language: [`texts_of`] reads every file.
pub fn texts_of_file(language: &str, file: &str) -> Texts {
    let files: Vec<_> = files(language)
        .iter()
        .copied()
        .filter(|(name, _)| *name == file)
        .collect();
    Texts::from_sources(&[(language, &files)], &[language])
}

static DECISION: OnceLock<Decision> = OnceLock::new();

static TEXTS: OnceLock<&Texts> = OnceLock::new();

/// Each process calls it at its start, before its core, its window, and its first [`text!`]: a text
/// that is made before this call is in English for the life of the process.
pub fn set_language(decision: Decision) -> bool {
    TEXTS.get().is_none() && DECISION.set(decision).is_ok()
}

pub fn wanted_language() -> &'static str {
    DECISION
        .get()
        .map_or_else(language, |decision| decision.wanted.as_str())
}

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

pub fn texts() -> &'static Texts {
    TEXTS.get_or_init(|| texts_of(language()))
}

pub fn texts_of(language: &str) -> &'static Texts {
    static MADE: Mutex<Vec<(String, &'static Texts)>> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, texts)) = made.iter().find(|(l, _)| l == language) {
        return texts;
    }
    let texts: &'static Texts = Box::leak(Box::new(Texts::of_app(language)));
    made.push((language.to_owned(), texts));
    texts
}

/// A number argument of a message has no group separator. A count that the UI shows with one gives
/// two arguments: `count = n, shown = grouped(n)`.
pub fn group_digits(n: u64) -> String {
    group_digits_in(language(), n)
}

pub fn list_separator() -> &'static str {
    static SEPARATOR: OnceLock<String> = OnceLock::new();
    SEPARATOR.get_or_init(|| crate::text!("shared-list-join", list = "", item = ""))
}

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

pub fn sentence_separator() -> &'static str {
    static SEPARATOR: OnceLock<String> = OnceLock::new();
    SEPARATOR.get_or_init(|| crate::text!("shared-sentence-join", text = "", sentence = ""))
}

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

pub fn quoted(text: &str) -> String {
    crate::text!("shared-quoted", text = text)
}

pub fn percent(number: impl std::fmt::Display) -> String {
    crate::text!("shared-percent", percent = number.to_string())
}

pub fn message(id: &'static str) -> &'static str {
    texts().message(id)
}

pub fn message_with(id: &str, args: &[(&str, Arg<'_>)]) -> String {
    texts().message_with(id, args)
}

/// Give a number with a fraction as a string (`size = size.to_string()`): Fluent formats an `f32`
/// through `f64`, and 17.3 shows as 17.299999237060547.
#[macro_export]
macro_rules! text {
    ($id:literal) => {
        $crate::message($id)
    };
    ($id:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::message_with($id, &[$((stringify!($name), $crate::Arg::from($value))),+])
    };
}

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
