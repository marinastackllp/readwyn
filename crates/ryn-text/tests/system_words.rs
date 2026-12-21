//! The words of each system (`docs/ui/text.md`, "Arguments"). A message that names the computer
//! chooses its words by `$system`: `[mac]` for macOS, `[windows]` only where Windows has
//! words of its own, and the default variant `*[other]` for Linux and every other system.
//!
//! The tests read the embedded files of `locales/en/`, so they run on each system.

use std::collections::BTreeSet;

use fluent_syntax::ast;
use ryn_text::{Arg, DEFAULT_LANGUAGE, SYSTEM_ARGUMENT, Texts};

/// The values of `$system`.
const SYSTEMS: [&str; 3] = ["mac", "windows", "linux"];

/// The keys that a selector on `$system` can have.
const KEYS: [&str; 3] = ["mac", "windows", "other"];

/// What a message uses: its variables, and the variant keys of each selector on `$system`,
/// each with the key of its default variant.
#[derive(Default)]
struct Uses {
    variables: BTreeSet<String>,
    selectors: Vec<(Vec<String>, Option<String>)>,
}

fn pattern_uses(pattern: &ast::Pattern<&str>, uses: &mut Uses) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_uses(expression, uses);
        }
    }
}

fn expression_uses(expression: &ast::Expression<&str>, uses: &mut Uses) {
    match expression {
        ast::Expression::Inline(inline) => inline_uses(inline, uses),
        ast::Expression::Select { selector, variants } => {
            inline_uses(selector, uses);
            if let ast::InlineExpression::VariableReference { id } = selector
                && id.name == SYSTEM_ARGUMENT
            {
                let key = |variant: &ast::Variant<&str>| match &variant.key {
                    ast::VariantKey::Identifier { name } => (*name).to_owned(),
                    ast::VariantKey::NumberLiteral { value } => (*value).to_owned(),
                };
                let keys = variants.iter().map(key).collect();
                let default = variants.iter().find(|v| v.default).map(key);
                uses.selectors.push((keys, default));
            }
            for variant in variants {
                pattern_uses(&variant.value, uses);
            }
        }
    }
}

fn inline_uses(inline: &ast::InlineExpression<&str>, uses: &mut Uses) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            uses.variables.insert(id.name.to_owned());
        }
        ast::InlineExpression::FunctionReference { arguments, .. }
        | ast::InlineExpression::TermReference {
            arguments: Some(arguments),
            ..
        } => {
            for positional in &arguments.positional {
                inline_uses(positional, uses);
            }
            for named in &arguments.named {
                inline_uses(&named.value, uses);
            }
        }
        ast::InlineExpression::Placeable { expression } => expression_uses(expression, uses),
        _ => {}
    }
}

/// Each English message that has a selector on `$system`, with what it uses.
fn system_messages() -> Vec<(String, String, Uses)> {
    let mut out = Vec::new();
    for (file, source) in ryn_text::files(DEFAULT_LANGUAGE) {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(resource) | Err((resource, _)) => resource,
        };
        for entry in resource.body {
            let ast::Entry::Message(message) = entry else {
                continue;
            };
            let mut uses = Uses::default();
            if let Some(value) = &message.value {
                pattern_uses(value, &mut uses);
            }
            if !uses.selectors.is_empty() {
                out.push(((*file).to_owned(), message.id.name.to_owned(), uses));
            }
        }
    }
    out
}

#[test]
fn english_has_messages_that_choose_by_the_system() {
    let messages = system_messages();
    assert!(messages.len() > 50, "{} messages", messages.len());
    let ids: Vec<&str> = messages.iter().map(|(_, id, _)| id.as_str()).collect();
    for id in [
        "about-tagline",
        "settings-state-tray-section",
        "agent-hidden-title",
    ] {
        assert!(ids.contains(&id), "{id}");
    }
}

#[test]
fn each_selector_on_the_system_has_the_default_variant_other_and_known_keys() {
    let mut failures = Vec::new();
    for (file, id, uses) in system_messages() {
        for (keys, default) in &uses.selectors {
            if default.as_deref() != Some("other") {
                failures.push(format!(
                    "locales/en/{file}: {id}: the default variant is {default:?}, not *[other]"
                ));
            }
            for key in keys {
                if !KEYS.contains(&key.as_str()) {
                    failures.push(format!(
                        "locales/en/{file}: {id}: the variant [{key}] is not one of {KEYS:?}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn each_message_that_chooses_by_the_system_formats_on_each_system() {
    let texts = Texts::from_sources(
        &[(DEFAULT_LANGUAGE, ryn_text::files(DEFAULT_LANGUAGE))],
        &[DEFAULT_LANGUAGE],
    );
    assert!(texts.errors().is_empty(), "{:?}", texts.errors());
    let mut failures = Vec::new();
    for (file, id, uses) in system_messages() {
        for system in SYSTEMS {
            let mut args: Vec<(&str, Arg<'_>)> = vec![(SYSTEM_ARGUMENT, system.into())];
            for variable in &uses.variables {
                if variable != SYSTEM_ARGUMENT {
                    args.push((variable.as_str(), "x".into()));
                }
            }
            let text = texts.message_with(&id, &args);
            if text == id || text.trim().is_empty() {
                failures.push(format!(
                    "locales/en/{file}: {id} does not format for system = {system}"
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The messages that only macOS shows: the sandbox of the Mac App Store and the permission
/// of macOS for a removable volume.
const MAC_ONLY: [&str; 2] = [
    "import-sandbox-note",
    "sync-screen-finder-window-opens-at-device",
];

/// Linux and Windows have no Finder: no message names it there. A message that shows a file
/// in the file manager says "Folder" on them (`docs/ui/accessibility.md`, "The robots").
#[test]
fn no_message_names_the_finder_on_linux_or_windows() {
    let texts = Texts::from_sources(
        &[(DEFAULT_LANGUAGE, ryn_text::files(DEFAULT_LANGUAGE))],
        &[DEFAULT_LANGUAGE],
    );
    let mut failures = Vec::new();
    for (file, source) in ryn_text::files(DEFAULT_LANGUAGE) {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(resource) | Err((resource, _)) => resource,
        };
        for entry in resource.body {
            let ast::Entry::Message(message) = entry else {
                continue;
            };
            let id = message.id.name;
            if MAC_ONLY.contains(&id) {
                continue;
            }
            let mut uses = Uses::default();
            if let Some(value) = &message.value {
                pattern_uses(value, &mut uses);
            }
            for system in ["windows", "linux"] {
                let mut args: Vec<(&str, Arg<'_>)> = vec![(SYSTEM_ARGUMENT, system.into())];
                for variable in &uses.variables {
                    if variable != SYSTEM_ARGUMENT {
                        args.push((variable.as_str(), "x".into()));
                    }
                }
                if texts.message_with(id, &args).contains("Finder") {
                    failures.push(format!(
                        "locales/en/{file}: {id} names the Finder on {system}"
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The messages of the file manager and of this computer that every system shows have the
/// words of each system: no "Finder" and no "Mac" on Windows and Linux.
#[test]
fn the_file_manager_and_this_computer_have_the_words_of_each_system() {
    let texts = Texts::from_sources(
        &[(DEFAULT_LANGUAGE, ryn_text::files(DEFAULT_LANGUAGE))],
        &[DEFAULT_LANGUAGE],
    );
    let mut failures = Vec::new();
    for id in [
        "book-show-in-finder",
        "book-file-show-in-finder",
        "settings-libraries-show-in-finder",
        "settings-ereaders-show-backups-in-finder",
        "settings-reader-apps-other-names-note",
    ] {
        for system in ["windows", "linux"] {
            let text = texts.message_with(id, &[(SYSTEM_ARGUMENT, system.into())]);
            if text.contains("Finder") || text.contains("Mac") {
                failures.push(format!("{id} on {system}: {text}"));
            }
        }
        let mac = texts.message_with(id, &[(SYSTEM_ARGUMENT, "mac".into())]);
        if !mac.contains("Finder") && !mac.contains("Mac") {
            failures.push(format!("{id} on mac: {mac}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The key that opens the chosen result of the library search has one name on each system:
/// "Return" on a Mac, and on Windows and Linux the name that the keyboard and the window
/// "Keyboard shortcuts" give it (`ui-key-enter`, "Enter").
#[test]
fn the_key_of_the_library_search_has_the_name_of_each_system() {
    let texts = Texts::from_sources(
        &[(DEFAULT_LANGUAGE, ryn_text::files(DEFAULT_LANGUAGE))],
        &[DEFAULT_LANGUAGE],
    );
    let mut failures = Vec::new();
    for id in ["library-search-hint", "library-key-return"] {
        for system in ["windows", "linux"] {
            let enter = texts.message_with("ui-key-enter", &[(SYSTEM_ARGUMENT, system.into())]);
            let text = texts.message_with(id, &[(SYSTEM_ARGUMENT, system.into())]);
            if text.contains("Return") || !text.contains(enter.as_str()) {
                failures.push(format!("{id} on {system}: {text}"));
            }
        }
        let mac = texts.message_with(id, &[(SYSTEM_ARGUMENT, "mac".into())]);
        if !mac.contains("Return") {
            failures.push(format!("{id} on mac: {mac}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The key that takes out a book in the 3D library, in the caption of the shelves and in
/// the search, has the same name as in the library search: "Return" on a Mac, and on
/// Windows and Linux the name of `ui-key-enter` ("Enter").
#[test]
fn the_key_of_the_3d_library_has_the_name_of_each_system() {
    let texts = Texts::from_sources(
        &[(DEFAULT_LANGUAGE, ryn_text::files(DEFAULT_LANGUAGE))],
        &[DEFAULT_LANGUAGE],
    );
    let mut failures = Vec::new();
    for id in ["library3d-search-hint", "library3d-key-return"] {
        for system in ["windows", "linux"] {
            let enter = texts.message_with("ui-key-enter", &[(SYSTEM_ARGUMENT, system.into())]);
            let text = texts.message_with(id, &[(SYSTEM_ARGUMENT, system.into())]);
            if text.contains("Return") || !text.contains(enter.as_str()) {
                failures.push(format!("{id} on {system}: {text}"));
            }
        }
        let mac = texts.message_with(id, &[(SYSTEM_ARGUMENT, "mac".into())]);
        if !mac.contains("Return") {
            failures.push(format!("{id} on mac: {mac}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
