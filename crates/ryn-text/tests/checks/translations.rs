//! Read the list of the stale and the missing messages with `cargo test -p ryn-text --test checks
//! the_list_of_due_messages -- --ignored --nocapture`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use fluent_syntax::ast;
use intl_pluralrules::{PluralCategory, PluralRuleType, PluralRules};
use ryn_text::{DEFAULT_LANGUAGE, SYSTEM_ARGUMENT};
use unic_langid::LanguageIdentifier;

type Messages<'a> = BTreeMap<String, ast::Message<&'a str>>;

fn messages<'a>(files: &[(&'a str, &'a str)]) -> Messages<'a> {
    let mut all = BTreeMap::new();
    for (_, source) in files {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(resource) | Err((resource, _)) => resource,
        };
        for entry in resource.body {
            if let ast::Entry::Message(message) = entry {
                all.insert(message.id.name.to_owned(), message);
            }
        }
    }
    all
}

fn terms(files: &[(&str, &str)]) -> BTreeSet<String> {
    let mut all = BTreeSet::new();
    for (_, source) in files {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(resource) | Err((resource, _)) => resource,
        };
        for entry in resource.body {
            if let ast::Entry::Term(term) = entry {
                all.insert(term.id.name.to_owned());
            }
        }
    }
    all
}

#[derive(Default, Debug)]
struct Uses {
    shown: BTreeSet<String>,
    variables: BTreeSet<String>,
    terms: BTreeSet<String>,
    selectors: Vec<(String, BTreeSet<String>, String)>,
}

fn uses_of(message: &ast::Message<&str>) -> Uses {
    let mut uses = Uses::default();
    if let Some(value) = &message.value {
        pattern_uses(value, &mut uses);
    }
    uses
}

fn pattern_uses(pattern: &ast::Pattern<&str>, uses: &mut Uses) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            match expression {
                ast::Expression::Inline(inline) => inline_uses(inline, uses, true),
                ast::Expression::Select { selector, variants } => {
                    inline_uses(selector, uses, false);
                    if let ast::InlineExpression::VariableReference { id } = selector {
                        let key = |variant: &ast::Variant<&str>| match &variant.key {
                            ast::VariantKey::Identifier { name } => (*name).to_owned(),
                            ast::VariantKey::NumberLiteral { value } => (*value).to_owned(),
                        };
                        let keys = variants.iter().map(key).collect();
                        let default = variants.iter().find(|v| v.default).map(key);
                        uses.selectors.push((
                            id.name.to_owned(),
                            keys,
                            default.unwrap_or_default(),
                        ));
                    }
                    for variant in variants {
                        pattern_uses(&variant.value, uses);
                    }
                }
            }
        }
    }
}

fn inline_uses(inline: &ast::InlineExpression<&str>, uses: &mut Uses, shown: bool) {
    match inline {
        ast::InlineExpression::VariableReference { id } => {
            uses.variables.insert(id.name.to_owned());
            if shown {
                uses.shown.insert(id.name.to_owned());
            }
        }
        ast::InlineExpression::TermReference { id, .. } => {
            uses.terms.insert(id.name.to_owned());
        }
        ast::InlineExpression::Placeable { expression } => match &**expression {
            ast::Expression::Inline(inline) => inline_uses(inline, uses, shown),
            ast::Expression::Select { .. } => {
                let pattern = ast::Pattern {
                    elements: vec![ast::PatternElement::Placeable {
                        expression: (**expression).clone(),
                    }],
                };
                pattern_uses(&pattern, uses);
            }
        },
        ast::InlineExpression::FunctionReference { arguments, .. } => {
            for argument in &arguments.positional {
                inline_uses(argument, uses, shown);
            }
        }
        _ => {}
    }
}

/// `intl_pluralrules` 7 lacks the `many` of a million of newer CLDR rules: Fluent never chooses the
/// variant, and `*[other]` must have the words of a million too.
fn newer_category(language: &str, key: &str) -> bool {
    key == "many" && matches!(language, "fr" | "es" | "it" | "pt-BR")
}

fn plural_categories(language: &str) -> BTreeSet<&'static str> {
    let id: LanguageIdentifier = language.parse().unwrap_or_default();
    let rules = PluralRules::create(id.clone(), PluralRuleType::CARDINAL)
        .or_else(|_| {
            let primary: LanguageIdentifier = id.language.as_str().parse().unwrap_or_default();
            PluralRules::create(primary, PluralRuleType::CARDINAL)
        })
        .expect("the plural rules know each language of the app");
    let name = |category| match category {
        PluralCategory::ZERO => "zero",
        PluralCategory::ONE => "one",
        PluralCategory::TWO => "two",
        PluralCategory::FEW => "few",
        PluralCategory::MANY => "many",
        PluralCategory::OTHER => "other",
    };
    (0..1000u64)
        .chain([1_000_000, 2_000_000])
        .filter_map(|n| rules.select(n).ok())
        .map(name)
        .chain(["other"])
        .collect()
}

/// `other` is also the default of other selectors (`$system`), so it does not count.
const PLURAL_KEYS: [&str; 5] = ["zero", "one", "two", "few", "many"];

fn faults_of(language: &str, english: &[(&str, &str)], translated: &[(&str, &str)]) -> Vec<String> {
    let mut faults = Vec::new();
    for (file, source) in translated {
        if let Err((_, errors)) = fluent_syntax::parser::parse(*source) {
            for error in errors {
                faults.push(format!("{language}/{file}: syntax: {error:?}"));
            }
        }
    }
    let english_messages = messages(english);
    let translated_messages = messages(translated);
    let known_terms: BTreeSet<String> = terms(english).union(&terms(translated)).cloned().collect();
    let categories = plural_categories(language);
    for (id, message) in &translated_messages {
        let Some(original) = english_messages.get(id) else {
            faults.push(format!("{language}: {id}: English has no such message"));
            continue;
        };
        let ours = uses_of(message);
        let theirs = uses_of(original);
        for variable in ours.variables.difference(&theirs.variables) {
            faults.push(format!(
                "{language}: {id}: English has no variable ${variable}"
            ));
        }
        let plural_selected: BTreeSet<&String> = theirs
            .selectors
            .iter()
            .filter(|(_, keys, _)| keys.iter().any(|k| PLURAL_KEYS.contains(&k.as_str())))
            .map(|(variable, _, _)| variable)
            .collect();
        for variable in theirs.shown.difference(&ours.variables) {
            if !plural_selected.contains(variable) {
                faults.push(format!(
                    "{language}: {id}: the variable ${variable} is missing"
                ));
            }
        }
        if ours.terms != theirs.terms {
            faults.push(format!(
                "{language}: {id}: the terms {:?} differ from the English {:?}",
                ours.terms, theirs.terms
            ));
        }
        for term in &ours.terms {
            if !known_terms.contains(term) {
                faults.push(format!("{language}: {id}: no term -{term}"));
            }
        }
        let system = |uses: &Uses| {
            uses.selectors
                .iter()
                .filter(|(variable, _, _)| variable == SYSTEM_ARGUMENT)
                .map(|(_, keys, default)| (keys.clone(), default.clone()))
                .collect::<std::collections::BTreeSet<_>>()
        };
        if system(&ours) != system(&theirs) {
            faults.push(format!(
                "{language}: {id}: the variants of ${SYSTEM_ARGUMENT} {:?} differ from the English {:?}",
                system(&ours),
                system(&theirs)
            ));
        }
        for (variable, keys, default) in &ours.selectors {
            if !plural_selected.contains(variable) {
                continue;
            }
            let words: BTreeSet<&str> = keys
                .iter()
                .map(String::as_str)
                .filter(|k| k.parse::<f64>().is_err())
                .collect();
            for key in &words {
                if !categories.contains(key) && !newer_category(language, key) {
                    faults.push(format!(
                        "{language}: {id}: ${variable} has the variant [{key}], which {language} does not have"
                    ));
                }
            }
            for category in &categories {
                if !words.contains(category) && default != category {
                    faults.push(format!(
                        "{language}: {id}: ${variable} has no variant [{category}]"
                    ));
                }
            }
            if default != "other" {
                faults.push(format!(
                    "{language}: {id}: the default variant of ${variable} is not *[other]"
                ));
            }
        }
    }
    faults
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Due {
    Missing(String),
    Stale(String),
}

fn due(
    english: &[(&str, &str)],
    translated: &[(&str, &str)],
    recorded: &[(&str, &str)],
) -> Vec<Due> {
    let english = messages(english);
    let translated = messages(translated);
    let recorded = messages(recorded);
    let mut due = Vec::new();
    for (id, message) in &english {
        if id.starts_with("languages-name-") {
            continue;
        }
        if !translated.contains_key(id) {
            due.push(Due::Missing(id.clone()));
            continue;
        }
        let same = recorded
            .get(id)
            .is_some_and(|r| r.value == message.value && r.attributes == message.attributes);
        if !same {
            due.push(Due::Stale(id.clone()));
        }
    }
    due
}

fn locales() -> Option<PathBuf> {
    Some(ryn_test_rules::tree::source_tree()?.join("locales"))
}

fn read_folder(folder: &Path) -> Vec<(String, String)> {
    let mut files: Vec<(String, String)> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|e| e.to_str()) == Some("ftl"))
        .filter_map(|path| {
            let name = path.file_name()?.to_str()?.to_owned();
            Some((name, std::fs::read_to_string(&path).ok()?))
        })
        .collect();
    files.sort();
    files
}

fn borrowed(files: &[(String, String)]) -> Vec<(&str, &str)> {
    files
        .iter()
        .map(|(n, s)| (n.as_str(), s.as_str()))
        .collect()
}

#[test]
fn each_translation_keeps_the_syntax_ids_plurals_variables_terms_and_system_variants() {
    let english = ryn_text::files(DEFAULT_LANGUAGE);
    let mut faults = Vec::new();
    for language in ryn_text::languages() {
        if language == DEFAULT_LANGUAGE {
            continue;
        }
        faults.extend(faults_of(language, english, ryn_text::files(language)));
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

/// A stale message does not fail: the English changes while a translation waits.
#[test]
#[ignore = "on request, a translation: prints the due messages and fails if one is missing"]
fn the_list_of_due_messages_of_each_language() {
    let Some(root) = locales() else { return };
    let english = read_folder(&root.join(DEFAULT_LANGUAGE));
    let mut incomplete = Vec::new();
    for language in ryn_text::languages() {
        if language == DEFAULT_LANGUAGE {
            continue;
        }
        let translated = read_folder(&root.join(language));
        let recorded = read_folder(&root.join(language).join("source"));
        let list = due(
            &borrowed(&english),
            &borrowed(&translated),
            &borrowed(&recorded),
        );
        let stale: Vec<&String> = list
            .iter()
            .filter_map(|d| match d {
                Due::Stale(id) => Some(id),
                Due::Missing(_) => None,
            })
            .collect();
        let missing = list.len() - stale.len();
        println!("{language}: {} stale, {missing} missing", stale.len());
        for id in stale {
            println!("  stale: {id}");
        }
        for due in &list {
            if let Due::Missing(id) = due {
                println!("  missing: {id}");
            }
        }
        if missing > 0 {
            incomplete.push(language);
        }
    }
    assert!(incomplete.is_empty(), "messages missing in {incomplete:?}");
}

const ENGLISH: &str = "\
-brand-name = Readwyn
about-title = About { -brand-name }
library-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
about-where = { $system ->
    [mac] on this Mac
   *[other] on this computer
}
reader-chapter = Chapter { $title }
";

#[test]
fn the_names_of_the_languages_are_never_due() {
    let english = "\
languages-name-ta = தமிழ்
about-title = About
";
    let german = "about-title = Über\n";
    assert_eq!(
        due(
            &[("languages.ftl", english)],
            &[("languages.ftl", german)],
            &[("languages.ftl", "about-title = About\n")],
        ),
        Vec::<Due>::new()
    );
}

#[test]
fn a_system_selector_in_each_plural_variant_keeps_the_variants_of_english() {
    let english = "\
macs = { $count ->
    [one] { $system ->
        [mac] 1 Mac
       *[other] 1 computer
    }
   *[other] { $system ->
        [mac] { $count } Macs
       *[other] { $count } computers
    }
}
";
    let polish = "\
macs = { $count ->
    [one] { $system ->
        [mac] 1 Mac
       *[other] 1 komputer
    }
    [few] { $system ->
        [mac] { $count } Maki
       *[other] { $count } komputery
    }
    [many] { $system ->
        [mac] { $count } Maków
       *[other] { $count } komputerów
    }
   *[other] { $system ->
        [mac] { $count } Maka
       *[other] { $count } komputera
    }
}
";
    let faults = faults_of("pl", &[("m.ftl", english)], &[("m.ftl", polish)]);
    assert!(faults.is_empty(), "{faults:?}");
    let wrong = polish.replace("[mac] { $count } Maki", "[windows] { $count } Maki");
    let faults = faults_of("pl", &[("m.ftl", english)], &[("m.ftl", &wrong)]);
    assert!(
        faults.iter().any(|f| f.contains("the variants of $system")),
        "{faults:?}"
    );
}

#[test]
fn a_changed_english_text_makes_its_translation_stale() {
    let german = "\
about-title = Über { -brand-name }
reader-chapter = Kapitel { $title }
";
    let recorded = "\
about-title = About { -brand-name }
reader-chapter = Chapter { $title }
";
    let english = [("a.ftl", ENGLISH)];
    assert_eq!(
        due(&english, &[("a.ftl", german)], &[("a.ftl", recorded)]),
        vec![
            Due::Missing("about-where".to_owned()),
            Due::Missing("library-books".to_owned()),
        ]
    );
    let changed = ENGLISH.replace("Chapter { $title }", "Part { $title }");
    assert_eq!(
        due(
            &[("a.ftl", &changed)],
            &[("a.ftl", german)],
            &[("a.ftl", recorded)]
        ),
        vec![
            Due::Missing("about-where".to_owned()),
            Due::Missing("library-books".to_owned()),
            Due::Stale("reader-chapter".to_owned()),
        ]
    );
    assert!(
        due(&english, &[("a.ftl", german)], &[]).contains(&Due::Stale("about-title".to_owned()))
    );
}

#[test]
fn the_checks_find_each_kind_of_fault() {
    let english = [("a.ftl", ENGLISH)];
    let good_polish = "\
about-title = O { -brand-name }
library-books = { $count ->
    [one] 1 książka
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
}
about-where = { $system ->
    [mac] na tym Macu
   *[other] na tym komputerze
}
reader-chapter = Rozdział { $title }
";
    assert_eq!(
        faults_of("pl", &english, &[("a.ftl", good_polish)]),
        Vec::<String>::new()
    );
    let japanese = "library-books = { $count } 冊\n";
    assert_eq!(
        faults_of("ja", &english, &[("a.ftl", japanese)]),
        Vec::<String>::new()
    );
    let bad = "\
about-title = O Readwyn
library-books = { $count ->
    [one] 1 książka
   *[other] { $count } książki
}
about-where = na tym komputerze
reader-chapter = Rozdział { $name }
no-such = Nic
broken = { $
";
    let faults = faults_of("pl", &english, &[("a.ftl", bad)]).join("\n");
    for expected in [
        "syntax",
        "no-such: English has no such message",
        "reader-chapter: English has no variable $name",
        "reader-chapter: the variable $title is missing",
        "about-title: the terms",
        "about-where: the variants of $system",
        "library-books: $count has no variant [few]",
        "library-books: $count has no variant [many]",
    ] {
        assert!(faults.contains(expected), "{expected} not in:\n{faults}");
    }
    let wrong_key = "library-books = { $count ->\n    [one] 一冊\n   *[other] { $count } 冊\n}\n";
    let faults = faults_of("ja", &english, &[("a.ftl", wrong_key)]).join("\n");
    assert!(faults.contains("[one], which ja does not have"), "{faults}");
}

fn ids_in_order(source: &str) -> Vec<String> {
    let resource = match fluent_syntax::parser::parse(source) {
        Ok(resource) | Err((resource, _)) => resource,
    };
    resource
        .body
        .iter()
        .filter_map(|entry| match entry {
            ast::Entry::Message(m) => Some(m.id.name.to_owned()),
            ast::Entry::Term(t) => Some(format!("-{}", t.id.name)),
            _ => None,
        })
        .collect()
}

fn keeps_the_order(translated: &[String], english: &[String]) -> bool {
    let mut rest = english.iter();
    translated.iter().all(|id| rest.any(|e| e == id))
}

#[test]
fn a_translated_file_keeps_the_order_of_the_ids_of_its_english_file() {
    let english = ryn_text::files(DEFAULT_LANGUAGE);
    let mut faults = Vec::new();
    for language in ryn_text::languages() {
        for (name, source) in ryn_text::files(language) {
            let Some((_, english_source)) = english.iter().find(|(n, _)| n == name) else {
                continue;
            };
            if !keeps_the_order(&ids_in_order(source), &ids_in_order(english_source)) {
                faults.push(format!("locales/{language}/{name}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a translated file has the messages of its English file in the same order: {faults:?}"
    );
}

#[test]
fn the_order_check_finds_a_swap() {
    let english: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
    assert!(keeps_the_order(&["a".into(), "c".into()], &english));
    assert!(!keeps_the_order(&["c".into(), "a".into()], &english));
}

fn comment_lines(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| line.starts_with('#'))
        .map(|(n, _)| n + 1)
        .collect()
}

#[test]
fn a_translation_has_no_comment() {
    let Some(root) = locales() else { return };
    let mut faults = Vec::new();
    for language in ryn_text::languages() {
        if language == DEFAULT_LANGUAGE {
            continue;
        }
        for folder in [root.join(language), root.join(language).join("source")] {
            for (name, source) in read_folder(&folder) {
                if let Some(line) = comment_lines(&source).first() {
                    faults.push(format!("{}:{line}", folder.join(name).display()));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "the comments of the messages have one home, locales/en/: a translation and its \
         source/ have none. Delete each line that starts with `#`:\n{}",
        faults.join("\n")
    );
}

#[test]
fn a_number_sign_inside_a_text_is_no_comment() {
    assert_eq!(comment_lines("# a\nb = c # d\n    # e\n## f\n"), [1, 4]);
}

#[test]
fn no_message_has_attributes_and_each_english_file_names_its_screens() {
    let mut faults = Vec::new();
    for language in ryn_text::languages() {
        for (name, source) in ryn_text::files(language) {
            let resource = match fluent_syntax::parser::parse(*source) {
                Ok(resource) | Err((resource, _)) => resource,
            };
            for entry in &resource.body {
                if let ast::Entry::Message(m) = entry
                    && !m.attributes.is_empty()
                {
                    faults.push(format!(
                        "locales/{language}/{name}: {} has attributes; a text that a screen \
                         reader speaks is a message of its own",
                        m.id.name
                    ));
                }
            }
            if language == DEFAULT_LANGUAGE && !source.starts_with("## ") {
                faults.push(format!(
                    "locales/en/{name} starts with a comment `##` that names its screens and boards"
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

#[test]
fn no_text_writes_an_ellipsis_with_three_full_stops() {
    let mut faults = Vec::new();
    for language in ryn_text::languages() {
        for (name, source) in ryn_text::files(language) {
            for (n, line) in source.lines().enumerate() {
                if !line.trim_start().starts_with('#') && line.contains("...") {
                    faults.push(format!("locales/{language}/{name}:{}", n + 1));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a text writes the ellipsis \"…\" (or the ellipsis of its language), never \
         three full stops: {faults:?}"
    );
}

fn string_literals(pattern: &ast::Pattern<&str>, found: &mut BTreeSet<String>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable { expression } = element {
            expression_literals(expression, found);
        }
    }
}

fn expression_literals(expression: &ast::Expression<&str>, found: &mut BTreeSet<String>) {
    match expression {
        ast::Expression::Inline(ast::InlineExpression::StringLiteral { value }) => {
            found.insert((*value).to_owned());
        }
        ast::Expression::Inline(ast::InlineExpression::Placeable { expression }) => {
            expression_literals(expression, found);
        }
        ast::Expression::Select { variants, .. } => {
            for variant in variants {
                string_literals(&variant.value, found);
            }
        }
        ast::Expression::Inline(_) => {}
    }
}

#[test]
fn a_translation_keeps_each_string_placeable_of_the_english() {
    let english = messages(ryn_text::files(DEFAULT_LANGUAGE));
    let mut faults = Vec::new();
    for language in ryn_text::languages() {
        if language == DEFAULT_LANGUAGE {
            continue;
        }
        for (id, message) in messages(ryn_text::files(language)) {
            let (Some(theirs), Some(ours)) = (
                message.value.as_ref(),
                english.get(&id).and_then(|m| m.value.as_ref()),
            ) else {
                continue;
            };
            let (mut wanted, mut kept) = (BTreeSet::new(), BTreeSet::new());
            string_literals(ours, &mut wanted);
            string_literals(theirs, &mut kept);
            // The no-break space is a choice of the typography of each language.
            let lost: Vec<&String> = wanted
                .difference(&kept)
                .filter(|l| *l != "\\u00A0")
                .collect();
            if !lost.is_empty() {
                faults.push(format!("{language} {id}: {lost:?}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a translation keeps each string placeable of the English message: {faults:?}"
    );
}

const RULED_OUT: [(&str, &str, &str); 9] = [
    ("es", "ratón", "the word of Spain only; write \"mouse\""),
    ("es", "ícono", "write \"icono\", without an accent"),
    ("es", "vídeo", "write \"video\", without an accent"),
    (
        "es",
        "lengua de signos",
        "the word of Spain only; write \"lengua de señas\"",
    ),
    (
        "es",
        "color de acento",
        "a calque; write \"color de énfasis\"",
    ),
    (
        "es",
        "todavía",
        "one adverb for \"still\" and \"yet\": \"aún\"",
    ),
    (
        "es",
        "EE. UU.",
        "\"EE.\" and \"UU.\" have a no-break space between them",
    ),
    ("nl", "\u{0133}", "write \"ij\" as the two letters i and j"),
    ("zh-Hant", "您", "address the user with 你"),
];

#[test]
fn a_translation_uses_no_word_that_its_glossary_rules_out() {
    let mut faults = Vec::new();
    for (language, word, reason) in RULED_OUT {
        for (name, source) in ryn_text::files(language) {
            for (n, line) in source.lines().enumerate() {
                if !line.trim_start().starts_with('#') && line.contains(word) {
                    faults.push(format!(
                        "locales/{language}/{name}:{}: {word}: {reason}",
                        n + 1
                    ));
                }
            }
        }
    }
    for (name, source) in ryn_text::files("ta") {
        for (n, line) in source.lines().enumerate() {
            if !line.trim_start().starts_with('#') && line.contains(|c| ('௦'..='௯').contains(&c))
            {
                faults.push(format!(
                    "locales/ta/{name}:{}: write the digits 0 to 9, never the Tamil digits",
                    n + 1
                ));
            }
        }
    }
    assert!(faults.is_empty(), "{}", faults.join("\n"));
}

const PLACEABLE: char = '\u{FFFC}';

fn runs(pattern: &ast::Pattern<&str>, found: &mut Vec<String>) {
    let mut run = String::new();
    for element in &pattern.elements {
        match element {
            ast::PatternElement::TextElement { value } => run.push_str(value),
            ast::PatternElement::Placeable { expression } => {
                run.push(PLACEABLE);
                if let ast::Expression::Select { variants, .. } = expression {
                    for variant in variants {
                        runs(&variant.value, found);
                    }
                }
            }
        }
    }
    found.push(run);
}

fn shown_runs(language: &str) -> Vec<(String, String)> {
    shown_runs_of(language, |_| true)
}

/// Only of the files with a source that `can_have` the fault: the parse of a file takes time.
fn shown_runs_of(language: &str, can_have: impl Fn(&str) -> bool) -> Vec<(String, String)> {
    let mut all = Vec::new();
    let sources = ryn_text::files(language).iter().map(|(_, source)| source);
    for source in sources.filter(|source| can_have(source)) {
        let resource = match fluent_syntax::parser::parse(*source) {
            Ok(resource) | Err((resource, _)) => resource,
        };
        for entry in &resource.body {
            let (id, value, attributes) = match entry {
                ast::Entry::Message(m) => (m.id.name, m.value.as_ref(), &m.attributes),
                ast::Entry::Term(t) => (t.id.name, Some(&t.value), &t.attributes),
                _ => continue,
            };
            let mut found = Vec::new();
            for pattern in value.into_iter().chain(attributes.iter().map(|a| &a.value)) {
                runs(pattern, &mut found);
            }
            all.extend(found.into_iter().map(|run| (id.to_owned(), run)));
        }
    }
    all
}

type Rule = fn(Option<char>, char, Option<char>) -> bool;

fn letter_or_placeable(c: Option<char>) -> bool {
    c.is_some_and(|c| c.is_alphanumeric() || c == PLACEABLE)
}

const FRENCH: [(Rule, &str); 4] = [
    (
        |_, c, after| c == ' ' && after.is_some_and(|a| ":;?!»".contains(a)),
        "a no-break space (U+00A0) before \":;?!»\", never a plain space",
    ),
    (
        |before, c, _| letter_or_placeable(before) && ";?!»".contains(c),
        "a no-break space (U+00A0) before \";?!»\"",
    ),
    (
        |_, c, after| c == '«' && after != Some('\u{A0}'),
        "a no-break space (U+00A0) after \"«\"",
    ),
    (
        |before, c, after| {
            c == '~'
                && letter_or_placeable(before)
                && after.is_some_and(|a| a.is_alphanumeric() || ":;?!%".contains(a))
        },
        "the sign \"~\" is no no-break space",
    ),
];

const PERCENT_AFTER_A_SPACE: (Rule, &str) = (
    |before, c, _| c == '%' && before != Some('\u{A0}'),
    "a no-break space (U+00A0) before \"%\"",
);

const PERCENT_AFTER_THE_NUMBER: (Rule, &str) = (
    |before, c, _| c == '%' && matches!(before, Some(' ' | '\u{A0}')),
    "\"%\" directly after the number, without a space",
);

const ELLIPSIS_AFTER_A_SPACE: (Rule, &str) = (
    |before, c, _| c == '…' && (before == Some(' ') || letter_or_placeable(before)),
    "a no-break space (U+00A0) before \"…\"",
);

const NO_SPACE_BEFORE_PUNCTUATION: (Rule, &str) = (
    |before, c, after| {
        matches!(before, Some(' ' | '\u{A0}'))
            && ".,:;?!".contains(c)
            && !after.is_some_and(char::is_alphanumeric)
    },
    "no space before \".,:;?!\"",
);

const CHARACTERS_RULED_OUT: [(&str, &str); 2] = [
    ("ta", "\u{200C}\u{200D}"),
    ("zh-Hant", "\u{200B}\u{200C}\u{200D}…"),
];

const QUOTES_RULED_OUT: [(&str, &str); 12] = [
    ("de", "\"”«»"),
    ("es", "\"«»"),
    ("fr", "\""),
    ("it", "\"«»"),
    ("ja", "\"“”"),
    ("ko", "\"'「」『』"),
    ("nl", "\"'„"),
    ("pl", "\"“«»"),
    ("pt-BR", "\"«»"),
    ("ta", "\""),
    ("zh-Hans", "\"「」『』"),
    ("zh-Hant", "\"“”‘’"),
];

const NOT_PROSE: [&str; 1] = ["package-keywords"];

const SHORT_UNITS: [&str; 9] = ["h", "min", "s", "ms", "KB", "MB", "GB", "px", "pt"];

fn is_number(c: char) -> bool {
    c.is_ascii_digit() || c == PLACEABLE
}

const VERSIONED_FORMATS: [&str; 2] = ["EPUB", "MOBI"];

#[test]
fn a_format_name_keeps_its_version_number_on_its_line() {
    let mut faults = Vec::new();
    let versioned = VERSIONED_FORMATS.map(|name| format!("{name} "));
    let languages = QUOTES_RULED_OUT.iter().map(|(l, _)| *l).chain(["en"]);
    for language in languages {
        for (id, run) in shown_runs_of(language, |source| {
            versioned.iter().any(|name| source.contains(name))
        }) {
            for plain in &versioned {
                for (at, _) in run.match_indices(plain) {
                    if run[at + plain.len()..].starts_with(|c: char| c.is_ascii_digit()) {
                        faults.push(format!("{language} {id}: a plain space in \"{plain}\""));
                    }
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a no-break space joins a format name to its version number: {faults:?}"
    );
}

const NAMES_IN_SENTENCES: [&str; 1] = ["Export Library"];

#[test]
fn a_name_in_a_sentence_keeps_its_words_on_one_line() {
    let mut faults = Vec::new();
    let languages = QUOTES_RULED_OUT.iter().map(|(l, _)| *l).chain(["en"]);
    for language in languages {
        for (id, run) in shown_runs_of(language, |source| {
            NAMES_IN_SENTENCES.iter().any(|name| source.contains(name))
        }) {
            for name in NAMES_IN_SENTENCES {
                if run.contains(name) && run.trim() != name {
                    faults.push(format!("{language} {id}: a plain space in {name}"));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a no-break space joins the words of a name in a sentence: {faults:?}"
    );
}

fn has_a_leading_hyphen(source: &str) -> bool {
    source.match_indices('-').any(|(at, _)| {
        let before = &source[..at];
        let in_a_line = before.ends_with(|c: char| c.is_whitespace() && c != '\n');
        let is_a_term = before.trim_end().ends_with('{');
        in_a_line && !is_a_term && source[at + 1..].starts_with(char::is_alphabetic)
    })
}

#[test]
fn a_hyphen_that_starts_a_word_keeps_the_word() {
    let mut faults = Vec::new();
    let languages = QUOTES_RULED_OUT.iter().map(|(l, _)| *l).chain(["en"]);
    for language in languages {
        for (id, run) in shown_runs_of(language, has_a_leading_hyphen) {
            let chars: Vec<char> = run.chars().collect();
            for i in 1..chars.len().saturating_sub(1) {
                if chars[i] == '-' && chars[i - 1].is_whitespace() && chars[i + 1].is_alphabetic() {
                    faults.push(format!(
                        "{language} {id}: no word joiner after a leading hyphen"
                    ));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a word joiner (U+2060) follows a hyphen that starts a word: {faults:?}"
    );
}

#[test]
fn a_translation_keeps_the_punctuation_of_its_glossary() {
    let mut faults = Vec::new();
    for (language, quotes) in QUOTES_RULED_OUT {
        let mut rules: Vec<(Rule, &str)> = Vec::new();
        if language == "fr" {
            rules.extend(FRENCH);
        }
        if ["fr", "es", "de"].contains(&language) {
            rules.push(PERCENT_AFTER_A_SPACE);
        }
        if [
            "it", "pt-BR", "ja", "ko", "zh-Hans", "zh-Hant", "nl", "pl", "ta",
        ]
        .contains(&language)
        {
            rules.push(PERCENT_AFTER_THE_NUMBER);
        }
        if language == "de" {
            rules.push(ELLIPSIS_AFTER_A_SPACE);
        }
        if language == "pt-BR" {
            rules.push(NO_SPACE_BEFORE_PUNCTUATION);
        }
        let characters = CHARACTERS_RULED_OUT
            .iter()
            .find(|(l, _)| *l == language)
            .map_or("", |(_, c)| c);
        for (id, run) in shown_runs(language) {
            if NOT_PROSE.contains(&id.as_str()) {
                continue;
            }
            let chars: Vec<char> = run.chars().collect();
            for (i, &c) in chars.iter().enumerate() {
                let before = i.checked_sub(1).map(|b| chars[b]);
                let after = chars.get(i + 1).copied();
                if quotes.contains(c) {
                    faults.push(format!("{language} {id}: never the quotation mark {c}"));
                }
                if characters.contains(c) {
                    faults.push(format!(
                        "{language} {id}: never the character U+{:04X}",
                        c as u32
                    ));
                }
                if language == "zh-Hant" && c == '⋯' && after == Some('⋯') {
                    faults.push(format!("{language} {id}: one \"⋯\", never two"));
                }
                if language == "pt-BR" && c == ' ' && before.is_some_and(is_number) {
                    let word: String = chars[i + 1..]
                        .iter()
                        .take_while(|c| c.is_alphabetic())
                        .collect();
                    if SHORT_UNITS.contains(&word.as_str()) {
                        faults.push(format!(
                            "{language} {id}: a no-break space between a number and \"{word}\""
                        ));
                    }
                }
                for (rule, reason) in &rules {
                    if rule(before, c, after) {
                        faults.push(format!("{language} {id}: {reason}"));
                    }
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a translation keeps the punctuation of its language: {faults:?}"
    );
}

fn selector_keys(pattern: &ast::Pattern<&str>, found: &mut Vec<Vec<String>>) {
    for element in &pattern.elements {
        if let ast::PatternElement::Placeable {
            expression: ast::Expression::Select { variants, .. },
        } = element
        {
            found.push(
                variants
                    .iter()
                    .map(|v| match &v.key {
                        ast::VariantKey::Identifier { name } => (*name).to_owned(),
                        ast::VariantKey::NumberLiteral { value } => (*value).to_owned(),
                    })
                    .collect(),
            );
            for variant in variants {
                selector_keys(&variant.value, found);
            }
        }
    }
}

#[test]
fn each_plural_selector_of_french_has_the_variant_many() {
    let mut faults = Vec::new();
    for (id, message) in messages(ryn_text::files("fr")) {
        let mut found = Vec::new();
        for pattern in message
            .value
            .iter()
            .chain(message.attributes.iter().map(|a| &a.value))
        {
            selector_keys(pattern, &mut found);
        }
        for keys in found {
            if keys.iter().any(|k| k == "one") && !keys.iter().any(|k| k == "many") {
                faults.push(id.clone());
            }
        }
    }
    assert!(
        faults.is_empty(),
        "each plural selector of French has [one], [many], and *[other]: CLDR gives French \
         the category many (\"1 million de livres\"): {faults:?}"
    );
}

type Term = (
    &'static str,
    &'static [&'static str],
    &'static [(&'static str, &'static str)],
);

const TERMS: [Term; 4] = [
    (
        "progress",
        &["progress"],
        &[
            ("fr", "progression"),
            ("de", "fortschritt"),
            ("es", "progreso"),
            ("it", "avanzamento"),
            ("ja", "進捗"),
            ("ko", "진행률"),
            ("nl", "voortgang"),
            ("pl", "postęp"),
            ("pt-BR", "progresso"),
            ("ta", "முன்னேற்ற"),
            ("zh-Hans", "进度"),
            ("zh-Hant", "進度"),
        ],
    ),
    (
        "sync",
        &["sync", "synced", "syncs", "syncing"],
        &[
            ("fr", "synchronis"),
            ("de", "synchronis"),
            ("es", "sincroni"),
            ("it", "sincronizz"),
            ("ja", "同期"),
            ("ko", "동기화"),
            ("nl", "synchronis"),
            ("pl", "synchroniz"),
            ("pt-BR", "sincroniz"),
            ("ta", "ஒத்திசை"),
            ("zh-Hans", "同步"),
            ("zh-Hant", "同步"),
        ],
    ),
    (
        "status",
        &["status"],
        &[
            ("fr", "statut"),
            ("de", "status"),
            ("es", "estado"),
            ("it", "stato"),
            ("ja", "ステータス"),
            ("ko", "상태"),
            ("nl", "status"),
            ("pl", "status"),
            ("pt-BR", "status"),
            ("ta", "நிலை"),
            ("zh-Hans", "状态"),
            ("zh-Hant", "狀態"),
        ],
    ),
    (
        "tick",
        &["tick", "ticked", "ticks"],
        &[
            ("fr", "coch"),
            ("de", "hak"),
            ("es", "marca"),
            ("it", "spunt"),
            ("ja", "チェック"),
            ("ko", "체크"),
            ("nl", "vink"),
            ("pl", "zaznacz"),
            ("pt-BR", "marca|marque"),
            ("ta", "குறியி"),
            ("zh-Hans", "勾选"),
            ("zh-Hant", "勾選"),
        ],
    ),
];

const NOT_TERMS: [(&str, &str); 1] = [("progress", "in progress")];

fn shown_texts(files: &[(&str, &str)]) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for (id, message) in messages(files) {
        let mut found = Vec::new();
        for pattern in message
            .value
            .iter()
            .chain(message.attributes.iter().map(|a| &a.value))
        {
            runs(pattern, &mut found);
        }
        out.insert(id, found.join(" "));
    }
    out
}

fn words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn current(language: &str) -> Vec<(String, String, String)> {
    let root = locales().expect("the caller checked the source tree");
    let english = read_folder(&root.join(DEFAULT_LANGUAGE));
    let translated = read_folder(&root.join(language));
    let recorded = read_folder(&root.join(language).join("source"));
    let english_messages = messages(&borrowed(&english));
    let recorded = messages(&borrowed(&recorded));
    let english_texts = shown_texts(&borrowed(&english));
    let mut out = Vec::new();
    for (id, text) in shown_texts(&borrowed(&translated)) {
        let fresh = english_messages.get(&id).is_some_and(|e| {
            recorded
                .get(&id)
                .is_some_and(|r| r.value == e.value && r.attributes == e.attributes)
        });
        if let (true, Some(english)) = (fresh, english_texts.get(&id)) {
            out.push((id, english.clone(), text));
        }
    }
    out
}

#[test]
fn a_current_translation_uses_the_terms_of_its_glossary() {
    if locales().is_none() {
        return;
    }
    let mut faults = Vec::new();
    let languages = ryn_text::languages();
    for language in languages.into_iter().filter(|l| *l != DEFAULT_LANGUAGE) {
        let stems = TERMS.map(|(term, _, stems)| {
            let stem = stems.iter().find(|(l, _)| *l == language);
            stem.unwrap_or_else(|| panic!("{language}: no word for \"{term}\""))
                .1
        });
        for (id, english, text) in current(language) {
            let english_of_message = words(&english);
            let (lower_english, lower) = (english.to_lowercase(), text.to_lowercase());
            for ((term, english_words, _), stem) in TERMS.iter().zip(stems) {
                let has_term = english_of_message
                    .iter()
                    .any(|w| english_words.contains(&w.as_str()))
                    && !NOT_TERMS
                        .iter()
                        .any(|(t, phrase)| t == term && lower_english.contains(phrase));
                if has_term && !stem.split('|').any(|s| lower.contains(s)) {
                    faults.push(format!(
                        "{language} {id}: \"{term}\" is \"{stem}…\": {text}"
                    ));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "{} faults:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

/// "Sie" at the start of a sentence can be "they", and the Dutch "2 u" is two hours.
const ADDRESS_RULED_OUT: [(&str, &[&str]); 8] = [
    (
        "fr",
        &["tu", "ton", "ta", "tes", "toi", "te", "tien", "tienne"],
    ),
    (
        "de",
        &[
            "Sie", "Ihr", "Ihre", "Ihrem", "Ihren", "Ihrer", "Ihres", "Ihnen",
        ],
    ),
    ("es", &["usted", "vosotros", "vos", "vuestro", "vuestra"]),
    ("it", &["Lei", "Suo", "Sua", "voi", "vostro", "vostra"]),
    ("nl", &["u", "uw"]),
    ("pl", &["Pan", "Pani", "Państwo", "wy"]),
    (
        "pt-BR",
        &["tu", "teu", "tua", "teus", "tuas", "senhor", "senhora"],
    ),
    ("ta", &["நீ", "உன்"]),
];

fn words_with_start(text: &str) -> Vec<(&str, bool, bool)> {
    let mut out = Vec::new();
    let mut start = true;
    let mut word_start = None;
    for (i, c) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        if c.is_alphanumeric() || (word_start.is_some() && c == '\u{0BCD}') {
            word_start.get_or_insert(i);
            continue;
        }
        if let Some(from) = word_start.take() {
            let before = text[..from].trim_end().chars().last();
            let after_number = before.is_some_and(|b| b == PLACEABLE || b.is_ascii_digit());
            out.push((&text[from..i], start, after_number));
            start = false;
        }
        if matches!(c, '.' | '!' | '?' | ':' | PLACEABLE) {
            start = true;
        }
    }
    out
}

#[test]
fn a_translation_addresses_the_user_in_the_form_of_its_glossary() {
    let mut faults = Vec::new();
    for (language, ruled_out) in ADDRESS_RULED_OUT {
        for (id, run) in shown_runs(language) {
            for (word, starts, after_number) in words_with_start(&run) {
                if after_number {
                    continue;
                }
                let hit = ruled_out.iter().any(|r| {
                    if r.chars().next().is_some_and(char::is_uppercase) {
                        *r == word && !starts
                    } else {
                        r.eq_ignore_ascii_case(word)
                    }
                });
                if hit {
                    faults.push(format!("{language} {id}: \"{word}\": {run}"));
                }
            }
        }
    }
    assert!(
        faults.is_empty(),
        "{} faults:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

#[test]
fn each_translated_message_has_its_record_of_the_english() {
    let Some(root) = locales() else { return };
    let mut faults = Vec::new();
    for language in ryn_text::languages() {
        if language == DEFAULT_LANGUAGE {
            continue;
        }
        let translated = read_folder(&root.join(language));
        let recorded = read_folder(&root.join(language).join("source"));
        let recorded = messages(&borrowed(&recorded));
        for id in messages(&borrowed(&translated)).keys() {
            if !recorded.contains_key(id) {
                faults.push(format!("locales/{language}/source/: no record of {id}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "a translator who translates a message writes its English text into source/:\n{}",
        faults.join("\n")
    );
}
