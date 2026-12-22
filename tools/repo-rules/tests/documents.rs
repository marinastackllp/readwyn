//! The rules of the documents: the references between them, the plans, the boards, the
//! clean-room specifications, and the size of the root instructions.

use std::path::Path;

use ryn_repo_rules::{const_value, map, read, root, tracked_files};

/// The most bytes that `AGENTS.md` can have. It is read at the start of every session: a
/// rule that a check can catch goes into a check (this crate), and a fact of one part of
/// the app goes into the document of that part.
const ROOT_INSTRUCTIONS_BUDGET: usize = 8 * 1024;

#[test]
fn the_root_instructions_are_one_short_file() {
    let Some(root) = root() else { return };
    let link = std::fs::read_link(root.join("CLAUDE.md"));
    assert_eq!(
        link.ok().as_deref(),
        Some(Path::new("AGENTS.md")),
        "CLAUDE.md is a link to AGENTS.md, so that every agent reads the same instructions"
    );
    let size = read(&root, "AGENTS.md").len();
    assert!(
        size <= ROOT_INSTRUCTIONS_BUDGET,
        "AGENTS.md has {size} bytes, more than {ROOT_INSTRUCTIONS_BUDGET}. Turn a rule that a \
         check can catch into a test of tools/repo-rules, and move a fact of one part of the app \
         to the document of that part."
    );
}

/// The most words of the documents of `docs/` without `docs/clean-room/` and without the
/// plans of `docs/plan/`: each run of characters between white space. A plan does not count,
/// because it is deleted when its work is done (`docs/process.md`, "Plans"); the limit of
/// one document holds for a plan. The goal of the north star was 200,000 words. The cut
/// ended with the end of the north-star plan on 2026-12-20, at 197,435 words: this limit is
/// that count, rounded up to the next 1,000. The test fails only if the count is above it. A
/// change that cuts more lowers it to the new count, rounded up to the next 1,000. A fact has
/// one home: git holds the history, and what one function does is its doc comment.
const DOCS_WORD_BUDGET: usize = 198_000;

/// The most words of one document of `docs/`. The largest targets of the cut are 14,500
/// (`docs/storage.md`) and 14,000 (`docs/features.md`). Without this limit, one document can
/// grow to hold what other documents lost.
const DOCUMENT_WORD_BUDGET: usize = 15_000;

/// The documents of `docs/` that had more than 15,000 words when the limit became a check,
/// with their count then. Each one only gets shorter, and a document leaves the list when it
/// has 15,000 words or less.
const LONG_DOCUMENTS: [(&str, usize); 2] = [
    ("docs/storage.md", 15_462),
    ("docs/ui/accessibility.md", 15_700),
];

/// The words of `text`: each run of characters between white space.
fn words_of(text: &str) -> usize {
    text.split_whitespace().count()
}

#[test]
fn the_documents_keep_their_word_budget() {
    let Some(root) = root() else { return };
    let mut total = 0;
    let mut faults = Vec::new();
    for file in tracked_files(&root) {
        if !(file.starts_with("docs/") && file.ends_with(".md"))
            || file.starts_with("docs/clean-room/")
        {
            continue;
        }
        let words = words_of(&read(&root, &file));
        if !file.starts_with("docs/plan/") {
            total += words;
        }
        let limit = LONG_DOCUMENTS
            .iter()
            .find(|(path, _)| *path == file)
            .map_or(DOCUMENT_WORD_BUDGET, |(_, then)| *then);
        if words > limit {
            faults.push(format!("{file}: {words} words, limit {limit}"));
        }
    }
    for (path, then) in LONG_DOCUMENTS {
        let words = std::fs::read_to_string(root.join(path)).map_or(0, |s| words_of(&s));
        if words <= DOCUMENT_WORD_BUDGET {
            faults.push(format!(
                "{path} has {words} words, not more than {DOCUMENT_WORD_BUDGET}: remove it from \
                 LONG_DOCUMENTS"
            ));
        } else if words < then {
            faults.push(format!(
                "{path} has {words} words: lower its entry in LONG_DOCUMENTS from {then}"
            ));
        }
    }
    if total > DOCS_WORD_BUDGET {
        faults.push(format!(
            "docs/ has {total} words, more than {DOCS_WORD_BUDGET}"
        ));
    }
    assert!(
        faults.is_empty(),
        "the documents of docs/ keep their word budget: delete history (git holds it), move what \
         one function does to its doc comment, and keep one home for each fact. {faults:?}"
    );
}

/// The files whose `docs/<path>.md` are not documents of this repository: test data, and the
/// paths of other projects (`docs/COMMERCIAL_USE.md` of piper1-gpl).
const NOT_REFERENCES: [&str; 2] = [
    "crates/ryn-tts/src/catalog.rs",
    // The examples of the forms of a reference.
    "tools/repo-rules/tests/documents.rs",
];

/// A reference to a document: its path, and the name of a part of it if the reference
/// names one (`docs/a.md`, "A part"; `docs/a.md`, section "A part"; `docs/a.md` row "A").
struct Reference<'a> {
    path: &'a str,
    part: Option<&'a str>,
}

/// Each reference in `text` to `AGENTS.md`, `docs/<path>.md`, or `design/<path>.md`. A
/// path starts at the start, or after a space, a quote, a backtick, or a bracket: a URL
/// (`github.com/x/docs/a.md`) has a `/` before it.
fn references(text: &str) -> Vec<Reference<'_>> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let next = ["docs/", "design/", "AGENTS.md"]
            .iter()
            .filter_map(|p| rest.find(p))
            .min();
        let Some(offset) = next else { break };
        let start = at + offset;
        at = start + 1;
        let before = start.checked_sub(1).map(|i| bytes[i]);
        if !matches!(
            before,
            None | Some(b' ' | b'`' | b'"' | b'\'' | b'(' | b'[' | b'\n' | b'\t')
        ) {
            continue;
        }
        let end = text[start..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '-' | '_')))
            .map_or(text.len(), |e| start + e);
        let path = text[start..end].trim_end_matches('.');
        if !path.ends_with(".md") {
            continue;
        }
        at = end;
        found.push(Reference {
            path,
            part: part_name(&text[start + path.len()..]),
        });
    }
    found
}

/// The name of a part after the path of a reference, if the reference names one.
fn part_name(after: &str) -> Option<&str> {
    let after = after.strip_prefix('`').unwrap_or(after);
    let after = after.strip_prefix(',').unwrap_or(after);
    let after = after.strip_prefix(' ')?;
    let after = after
        .strip_prefix("section ")
        .or_else(|| after.strip_prefix("row "))
        .unwrap_or(after);
    let after = after.strip_prefix('"')?;
    let end = after.find('"')?;
    let name = &after[..end];
    ((2..=80).contains(&end) && !name.contains('\n')).then_some(name)
}

/// The names of the parts of a document, in lower case and without backticks: its headings,
/// the name of each row of a table, and each bold label. A name holds the name of a
/// part that a reference gives.
fn parts(document: &str) -> Vec<String> {
    let plain = |s: &str| s.replace('`', "").to_lowercase();
    let mut found = Vec::new();
    for line in document.lines() {
        let line = line.trim_start();
        if let Some(heading) = line.strip_prefix('#') {
            found.push(plain(heading.trim_start_matches('#').trim()));
        } else if let Some(row) = line.strip_prefix('|') {
            // The first cell names its row, or the second one after a number.
            let mut cells = row.split('|').map(str::trim);
            let first = cells.next().unwrap_or_default();
            let name = if first.chars().all(|c| c.is_ascii_digit()) {
                cells.next().unwrap_or_default()
            } else {
                first
            };
            found.push(plain(name));
        }
        let mut rest = line;
        while let Some((_, after)) = rest.split_once("**") {
            let Some((label, next)) = after.split_once("**") else {
                break;
            };
            found.push(plain(label));
            rest = next;
        }
    }
    found
}

/// The first sentence of each item of the lists of a document, in lower case and without
/// backticks and bold: a reference can name an item by words of its first sentence.
fn items(document: &str) -> Vec<String> {
    document
        .lines()
        .map(str::trim_start)
        .filter_map(|line| {
            line.strip_prefix("- ").or_else(|| {
                let digits = line.find(|c: char| !c.is_ascii_digit())?;
                (digits > 0).then(|| line[digits..].strip_prefix(". "))?
            })
        })
        .map(|item| {
            let first = item.split(". ").next().unwrap_or(item);
            first.replace(['`', '*'], "").to_lowercase()
        })
        .collect()
}

/// Whether `document` has a part named `part`: a heading, a row, or a label that holds the
/// name, or an item of a list whose first sentence holds it.
fn has_part(document: &str, part: &str) -> bool {
    let part = part.replace('`', "").to_lowercase();
    parts(document).iter().any(|p| p.contains(&part))
        || items(document).iter().any(|i| i.contains(&part))
}

/// The faults of the references of `files` of `root`: each reference to a document or to a
/// part of it that is gone.
fn broken_references(root: &Path, files: &[String]) -> Vec<String> {
    broken_references_in(files, &|path| std::fs::read_to_string(root.join(path)).ok())
}

/// [`broken_references`] for the tree that `text_of` reads: the text of the file or of the
/// document at a path, or `None` if it is not there.
fn broken_references_in(files: &[String], text_of: &dyn Fn(&str) -> Option<String>) -> Vec<String> {
    let mut broken = Vec::new();
    for file in files {
        let text_file = [".rs", ".md", ".toml", ".json", ".ftl", ".sh"]
            .iter()
            .any(|e| file.ends_with(e))
            || file.starts_with("tools/readwyn-");
        if !text_file
            || file.starts_with("vendor/")
            || file.starts_with("site/")
            // Notes of research on the web: their paths are of other projects.
            || file.starts_with("research_notes/")
            || NOT_REFERENCES.contains(&file.as_str())
        {
            continue;
        }
        let Some(text) = text_of(file) else {
            continue;
        };
        for reference in references(&text) {
            let Some(target) = text_of(reference.path) else {
                broken.push(format!("{file}: {} is gone", reference.path));
                continue;
            };
            if let Some(part) = reference.part
                && !has_part(&target, part)
            {
                broken.push(format!("{file}: {} has no part \"{part}\"", reference.path));
            }
        }
    }
    broken.sort();
    broken.dedup();
    broken
}

#[test]
fn each_reference_to_a_document_finds_it() {
    let Some(root) = root() else { return };
    let broken = broken_references(&root, &tracked_files(&root));
    assert!(
        broken.is_empty(),
        "a reference to a document or to a part of it that is gone: point it at the document \
         and the part that now hold the fact. When the work of a plan is done, its decisions go \
         to the documents of their part, and code and documents refer to those, not to the \
         plan.\n{}",
        broken.join("\n")
    );
}

#[test]
fn a_reference_to_a_document_that_is_gone_is_a_fault() {
    let dir = tempfile::tempdir().expect("temp");
    let root = dir.path();
    std::fs::create_dir_all(root.join("tools")).expect("tools");
    std::fs::write(
        root.join("tools/a.rs"),
        "const P: &str = \"docs/plan/p.md\";\n",
    )
    .expect("write");
    let files = vec!["tools/a.rs".to_owned()];
    assert_eq!(
        broken_references(root, &files),
        ["tools/a.rs: docs/plan/p.md is gone"]
    );
    std::fs::create_dir_all(root.join("docs/plan")).expect("plan");
    std::fs::write(root.join("docs/plan/p.md"), "# P\n").expect("write");
    assert_eq!(broken_references(root, &files), Vec::<String>::new());
}

#[test]
fn the_map_is_the_text_of_the_tree() {
    let Some(root) = root() else { return };
    let expected = map::text(&root);
    let actual = std::fs::read_to_string(root.join(map::PATH)).unwrap_or_default();
    if actual != expected {
        let first = actual
            .lines()
            .zip(expected.lines())
            .position(|(a, e)| a != e)
            .map_or_else(
                || "the length".to_owned(),
                |i| {
                    format!(
                        "line {}: {:?}",
                        i + 1,
                        expected.lines().nth(i).unwrap_or_default()
                    )
                },
            );
        panic!(
            "{} is not the text of the tree (first difference at {first}). Run `{}` and \
             commit the file.",
            map::PATH,
            map::WRITE_COMMAND
        );
    }
}

#[test]
fn each_document_has_its_line_in_the_map() {
    let Some(root) = root() else { return };
    let map = read(&root, "docs/README.md");
    let missing: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|file| {
            file.starts_with("docs/")
                && file.ends_with(".md")
                && file != "docs/README.md"
                && !file.starts_with("docs/plan/")
                && !map.contains(&format!("- `{file}`: "))
        })
        .collect();
    assert!(
        missing.is_empty(),
        "docs/README.md is the map of the documents: give each document a line \
         \"- `docs/<path>.md`: what it holds\" in the group of its part: {missing:?}"
    );
}

#[test]
fn each_plan_lists_its_questions_for_the_owner() {
    let Some(root) = root() else { return };
    let mut wrong = Vec::new();
    for file in tracked_files(&root) {
        if !(file.starts_with("docs/plan/") && file.ends_with(".md")) {
            continue;
        }
        let text = read(&root, &file);
        let section = text.find("\n## Questions for the owner\n");
        let list = text.find("\nOpen questions:");
        if section.is_none() || list.is_none() || list < section {
            wrong.push(file);
        }
    }
    assert!(
        wrong.is_empty(),
        "each plan has the section \"## Questions for the owner\" after its introduction, \
         which ends with the list \"Open questions:\" (\"none\" if it is empty): {wrong:?}"
    );
}

#[test]
fn each_board_has_its_entry_in_the_canvas() {
    let Some(root) = root() else { return };
    let canvas: serde_json::Value =
        serde_json::from_str(&read(&root, "design/quire/canvas.json")).expect("canvas.json");
    let entries: std::collections::BTreeSet<String> = canvas["boards"]
        .as_object()
        .expect("canvas.json has the object boards")
        .keys()
        .cloned()
        .collect();
    let boards: std::collections::BTreeSet<String> = tracked_files(&root)
        .into_iter()
        .filter_map(|p| p.strip_prefix("design/quire/").map(str::to_owned))
        .filter(|p| p.ends_with(".dc.html") && !p.contains('/'))
        .collect();
    let no_entry: Vec<_> = boards.difference(&entries).collect();
    let no_board: Vec<_> = entries.difference(&boards).collect();
    assert!(
        no_entry.is_empty() && no_board.is_empty(),
        "each board of design/quire has its entry in canvas.json, on the page of its screen \
         (design/quire/README.md). Boards without an entry: {no_entry:?}. Entries without a \
         board: {no_board:?}"
    );
}

/// The folder of the clean-room specifications, in the tree and in the private files.
const CLEAN_ROOM: &str = "docs/clean-room/";

/// Whether `text` has the form of a clean-room specification: the part "Record", then the
/// part "Behavior", and after them the pass of the checker.
fn has_the_form_of_a_specification(text: &str) -> bool {
    let record = text.find("\n## Record");
    let behavior = text.find("\n## Behavior");
    let checked = text.rfind("checker");
    matches!((record, behavior, checked), (Some(r), Some(b), Some(c)) if r < b && b < c)
}

/// The rule of the form, for the message of a test.
const FORM_OF_A_SPECIFICATION: &str = "a clean-room specification has the part \"Record\", then \
    the part \"Behavior\", and ends with the pass of the checker, who read only the \
    specification (docs/clean-room/README.md)";

#[test]
fn each_clean_room_specification_has_its_record_its_behavior_and_its_check() {
    let Some(root) = root() else { return };
    let wrong: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|file| {
            file.starts_with(CLEAN_ROOM)
                && file.ends_with(".md")
                && file != "docs/clean-room/README.md"
                && !has_the_form_of_a_specification(&read(&root, file))
        })
        .collect();
    assert!(wrong.is_empty(), "{FORM_OF_A_SPECIFICATION}: {wrong:?}");
}

/// The document of the private folder `docs/clean-room` that is no specification: it holds
/// the part of the clean-room rule that is not in `docs/clean-room/README.md` of the tree.
/// So it has no record and no pass of a checker, and the README does not name it.
const PRIVATE_PART_OF_THE_RULE: &str = "device-firmware.md";

/// The notes of the e-readers: the file name and the text of each specification of the
/// private folder `folder` (`docs/clean-room` of the private files), in name order.
fn private_notes(folder: &Path) -> Vec<(String, String)> {
    let mut notes: Vec<(String, String)> = std::fs::read_dir(folder)
        .unwrap_or_else(|e| panic!("{}: {e}", folder.display()))
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".md") && name != PRIVATE_PART_OF_THE_RULE)
        .map(|name| {
            let path = folder.join(&name);
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            (name, text)
        })
        .collect();
    notes.sort();
    assert!(
        !notes.is_empty(),
        "{} holds no note: a rule that reads no note checks nothing",
        folder.display()
    );
    notes
}

#[test]
fn each_private_note_has_its_record_its_behavior_and_its_check() {
    let Some(folder) = ryn_test_rules::private::file("docs/clean-room") else {
        return;
    };
    let wrong: Vec<String> = private_notes(&folder)
        .into_iter()
        .filter(|(_, text)| !has_the_form_of_a_specification(text))
        .map(|(name, _)| name)
        .collect();
    assert!(
        wrong.is_empty(),
        "the private notes: {FORM_OF_A_SPECIFICATION}: {wrong:?}"
    );
}

#[test]
fn each_reference_of_a_private_note_finds_its_document() {
    let Some(root) = root() else { return };
    let Some(folder) = ryn_test_rules::private::file("docs/clean-room") else {
        return;
    };
    let files: Vec<String> = private_notes(&folder)
        .into_iter()
        .map(|(name, _)| format!("{CLEAN_ROOM}{name}"))
        .collect();
    // A note is a document of the private folder, and it refers to the other notes and to
    // the documents of the tree. The clean-room rule is the README of the tree with the
    // private part of the rule, so a part of either is a part of the rule.
    let text_of = |path: &str| {
        let private = path
            .strip_prefix(CLEAN_ROOM)
            .and_then(|name| std::fs::read_to_string(folder.join(name)).ok());
        let tree = std::fs::read_to_string(root.join(path)).ok();
        match (private, tree) {
            (Some(private), _) => Some(private),
            (None, Some(mut rule)) if path == "docs/clean-room/README.md" => {
                let part = folder.join(PRIVATE_PART_OF_THE_RULE);
                rule.push_str(&std::fs::read_to_string(part).unwrap_or_default());
                Some(rule)
            }
            (None, tree) => tree,
        }
    };
    let broken = broken_references_in(&files, &text_of);
    assert!(
        broken.is_empty(),
        "a private note refers to a document or to a part of it that is gone. If a document of \
         the tree changed, point the note at the document and the part that now hold the fact, \
         in the private repository:\n{}",
        broken.join("\n")
    );
}

/// The file names that the sentence of `rule` (the text of `docs/clean-room/README.md`)
/// about the notes of the e-readers gives: each name in backticks that ends in `.md` and
/// has no folder.
fn named_private_notes(rule: &str) -> Vec<String> {
    let mut names: Vec<String> = rule
        .lines()
        .filter(|line| line.starts_with("The notes of the e-readers are private files"))
        .flat_map(|line| line.split('`').skip(1).step_by(2))
        .filter(|name| name.ends_with(".md") && !name.contains('/'))
        .map(str::to_owned)
        .collect();
    names.sort();
    names
}

#[test]
fn the_clean_room_rule_names_each_private_note() {
    let Some(root) = root() else { return };
    let Some(folder) = ryn_test_rules::private::file("docs/clean-room") else {
        return;
    };
    let named = named_private_notes(&read(&root, "docs/clean-room/README.md"));
    let notes: Vec<String> = private_notes(&folder)
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(
        named, notes,
        "docs/clean-room/README.md names each note of the e-readers of the private files by its \
         file name, without its folder, in the sentence \"The notes of the e-readers are \
         private files\", and no other note (left: the README, right: the private files)"
    );
}

#[test]
fn the_names_of_the_private_notes_are_the_file_names_in_backticks() {
    let rule = "# Rule\n\nThe notes of the e-readers are private files (`docs/a.md`, \"A part\"): \
                `b-rows.md`, `a.md`, and `c`.\n\nAnother line names `d.md`.\n";
    assert_eq!(named_private_notes(rule), ["a.md", "b-rows.md"]);
}

#[test]
fn the_workspace_is_formatted() {
    let Some(root) = root() else { return };
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let Ok(output) = std::process::Command::new(cargo)
        .args(["fmt", "--all", "--check"])
        .current_dir(&root)
        .output()
    else {
        eprintln!("no cargo: the format check runs where cargo is");
        return;
    };
    assert!(
        output.status.success(),
        "run `cargo fmt --all`:\n{}",
        String::from_utf8_lossy(&output.stdout)
    );
}

#[test]
fn a_part_is_a_heading_a_cell_a_label_or_the_first_sentence_of_an_item() {
    let document = "# Title\n\n## The `log` of the app\n\n| 7 | Kobo sync | What the feature does (see \"Hidden row\"). |\n\n**Bold label**: text.\n\n- Trap: a black screen. Later sentence names Hidden part.\n\nA paragraph names Other part.\n";
    assert!(has_part(document, "The log of the app"));
    assert!(has_part(document, "Kobo sync"));
    assert!(has_part(document, "Bold label"));
    assert!(has_part(document, "A black screen"));
    assert!(!has_part(document, "Hidden part"));
    assert!(!has_part(document, "Other part"));
    assert!(!has_part(document, "Hidden row"));
}

/// Whether `id` is a message id of the file `stem`: `<stem>-<what>` in lowercase words.
fn is_message_id_of(id: &str, stem: &str) -> bool {
    id.strip_prefix(stem)
        .and_then(|rest| rest.strip_prefix('-'))
        .is_some_and(|what| {
            !what.is_empty()
                && !what.starts_with('-')
                && !what.ends_with('-')
                && what
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
}

#[test]
fn each_message_id_names_its_file_and_what_the_text_is() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        let Some(stem) = path
            .strip_prefix("locales/en/")
            .and_then(|p| p.strip_suffix(".ftl"))
            .filter(|p| !p.contains('/'))
        else {
            continue;
        };
        for line in read(&root, &path).lines() {
            // A message starts a line with its id and `=`; a term starts with `-`.
            let Some((id, _)) = line.split_once('=') else {
                continue;
            };
            let id = id.trim_end();
            if line.starts_with(|c: char| c.is_ascii_alphabetic())
                && !id.contains(' ')
                && !is_message_id_of(id, stem)
            {
                faults.push(format!("{path}: {id}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "an id is `<feature>-<what>`, in lowercase words with `-`, and the feature is the name \
         of its file (docs/ui/text.md, \"Message ids\"): {faults:?}"
    );
}

#[test]
fn a_message_id_has_the_name_of_its_file_and_lowercase_words() {
    assert!(is_message_id_of("about-window-title", "about"));
    assert!(is_message_id_of("edit-form-isbn-2", "edit-form"));
    assert!(!is_message_id_of("library-Books", "library"));
    assert!(!is_message_id_of("about-window-title", "library"));
    assert!(!is_message_id_of("about-", "about"));
    assert!(!is_message_id_of("aboutwindow", "about"));
}

/// Each long identifier in backticks in `text`: lowercase words joined by `_`, five words or
/// more, as a test name or a field name is.
fn long_identifiers(text: &str) -> Vec<&str> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| {
            s.split('_').count() >= 5
                && s.starts_with(|c: char| c.is_ascii_lowercase())
                && s.split('_').all(|w| {
                    !w.is_empty()
                        && w.chars()
                            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                })
        })
        .collect()
}

#[test]
fn each_test_or_field_that_a_document_names_is_in_the_code() {
    let Some(root) = root() else { return };
    let files = tracked_files(&root);
    let mut code = String::new();
    for file in &files {
        let source = [
            ".rs", ".toml", ".json", ".ftl", ".sh", ".py", ".metal", ".wgsl",
        ]
        .iter()
        .any(|e| file.ends_with(e))
            || file.starts_with("tools/readwyn-");
        if source && !file.starts_with("docs/") {
            code.push_str(&std::fs::read_to_string(root.join(file)).unwrap_or_default());
        }
    }
    let mut missing = Vec::new();
    for file in &files {
        // The clean-room specifications name the fields of other programs.
        let document = file.ends_with(".md")
            && (file.starts_with("docs/")
                || file == "AGENTS.md"
                || file.starts_with("design/")
                || (file.starts_with("vendor/") && file.ends_with("/READWYN.md")))
            && !file.starts_with("docs/clean-room/");
        if !document {
            continue;
        }
        for name in long_identifiers(&read(&root, file)) {
            if !code.contains(name) {
                missing.push(format!("{file}: {name}"));
            }
        }
    }
    missing.sort();
    missing.dedup();
    assert!(
        missing.is_empty(),
        "a document names a test or a field that the code no longer has: change the document \
         with the code. {missing:?}"
    );
}

#[test]
fn a_long_identifier_has_five_lowercase_words() {
    let text = "`a_failed_check_keeps_the_document`, `short_name`, `Not_a_test_name_here`, `cargo test -p x`";
    assert_eq!(
        long_identifiers(text),
        vec!["a_failed_check_keeps_the_document"]
    );
}

#[test]
fn the_tokens_of_the_app_are_a_copy_of_the_tokens_of_the_design() {
    let Some(root) = root() else { return };
    assert!(
        read(&root, "crates/ryn-ui/assets/design/tokens.json")
            == read(&root, "design/quire/tokens.json"),
        "crates/ryn-ui/assets/design/tokens.json is a copy of design/quire/tokens.json: copy the \
         file again (docs/ui/design-assets.md, \"The tokens\")"
    );
}

#[test]
fn no_file_of_the_user_research_is_tracked() {
    let Some(root) = root() else { return };
    let tracked: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.starts_with("reports/user-research/"))
        .collect();
    assert!(
        tracked.is_empty(),
        "nothing of reports/user-research/ goes into git: {tracked:?}"
    );
}

/// The length of the longest numbered list of a page: its items are lines that start with
/// a number and `. `. A blank line or an indented line stays in the list.
fn longest_numbered_list(page: &str) -> usize {
    let (mut longest, mut run) = (0, 0);
    for line in page.lines() {
        let number = line.split_once(". ").map(|(n, _)| n);
        if number.is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) {
            run += 1;
            longest = longest.max(run);
        } else if !(line.trim().is_empty() || line.starts_with(' ')) {
            run = 0;
        }
    }
    longest
}

#[test]
fn a_page_of_the_manual_gives_at_most_seven_steps() {
    let Some(root) = root() else { return };
    let long: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter(|p| p.starts_with("site/content/help/") && p.ends_with(".md"))
        .filter(|p| longest_numbered_list(&read(&root, p)) > 7)
        .collect();
    assert!(
        long.is_empty(),
        "a page of the manual gives at most 7 steps; a task that needs more is a fault of the \
         app, not of the page (docs/website/site.md, \"The manual\"): {long:?}"
    );
}

#[test]
fn a_numbered_list_ends_at_a_paragraph() {
    assert_eq!(longest_numbered_list("1. a\n2. b\n\nText.\n1. c\n"), 2);
    assert_eq!(longest_numbered_list("1. a\n   more\n2. b\n3. c\n"), 3);
}

/// The TOML front matter of a page of the site, between its two `+++` lines.
fn front_matter(page: &str) -> Option<toml::Table> {
    let rest = page.strip_prefix("+++")?;
    let (matter, _) = rest.split_once("\n+++")?;
    matter.parse().ok()
}

#[test]
fn each_tag_of_the_blog_has_two_posts() {
    let Some(root) = root() else { return };
    let index = front_matter(&read(&root, "site/content/blog/_index.md"))
        .expect("site/content/blog/_index.md has its front matter");
    let tags: Vec<String> = index
        .get("extra")
        .and_then(|e| e.get("tags"))
        .and_then(|t| t.as_array())
        .into_iter()
        .flatten()
        .filter_map(|t| t.get("slug").and_then(|s| s.as_str()).map(str::to_owned))
        .collect();
    let mut counts = std::collections::BTreeMap::<String, usize>::new();
    for path in tracked_files(&root) {
        if !path.starts_with("site/content/blog/") || path.ends_with("_index.md") {
            continue;
        }
        let Some(matter) = front_matter(&read(&root, &path)) else {
            continue;
        };
        let post_tags = matter
            .get("extra")
            .and_then(|e| e.get("tags"))
            .and_then(|t| t.as_array());
        for tag in post_tags.into_iter().flatten().filter_map(|t| t.as_str()) {
            *counts.entry(tag.to_owned()).or_default() += 1;
        }
    }
    let lonely: Vec<String> = tags
        .iter()
        .filter(|t| counts.get(*t).copied().unwrap_or(0) < 2)
        .cloned()
        .collect();
    assert!(
        lonely.is_empty(),
        "a tag of extra.tags joins at least two posts (docs/website/site.md, \"A post\"): \
         {lonely:?}"
    );
}

#[test]
fn the_name_and_the_keywords_of_the_store_name_no_other_trademark() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for (file, words) in [
        (
            "macos/store/en-US/keywords.txt",
            &["kobo", "kindle", "calibre"][..],
        ),
        ("macos/store/en-US/name.txt", &["kobo", "kindle"][..]),
        ("macos/store/en-US/subtitle.txt", &["kobo", "kindle"][..]),
    ] {
        if !root.join(file).is_file() {
            continue;
        }
        let text = read(&root, file).to_lowercase();
        for word in words {
            if text.contains(word) {
                faults.push(format!("{file}: {word}"));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "the keywords, the name, and the subtitle name no trademark of another company \
         (App Store guideline 2.3.7): {faults:?}"
    );
}

/// The calls of `AppCalls` that belong to this computer and never go over the wire
/// (docs/storage.md).
const LOCAL_CALLS: [&str; 4] = [
    "crash_report",
    "dismiss_crash_report",
    "accent_icon",
    "download_accent_icon",
];

#[test]
fn the_calls_of_this_computer_are_no_calls_of_the_protocol() {
    let Some(root) = root() else { return };
    let table = read(&root, "crates/ryn-server/tests/call_table.txt");
    let wired: Vec<&str> = LOCAL_CALLS
        .into_iter()
        .filter(|call| table.contains(&format!("\"call\":\"{call}\"")))
        .collect();
    assert!(
        wired.is_empty(),
        "the crash reports and the accent icons belong to this computer and never go over the \
         wire (docs/storage.md): {wired:?}"
    );
}

/// The pairs of boards that overlap on their page of the canvas, from before the check. The
/// list only gets shorter: a board that moves to a free place leaves it.
const OVERLAPPING_BOARDS: [(&str, &str); 11] = [
    ("BookAccessibility", "BookMenuSendProgress"),
    ("NotebookExported", "NotebookWordsEmpty"),
    ("PairWaiting", "SettingsMacsInApp"),
    ("SettingsLanguageRemove", "SettingsReadingLessMotion"),
    ("SettingsMacs", "SettingsMacsStarting"),
    ("StatsBookMenu", "YearReviewSummaryLow"),
    ("SyncAdding", "SyncServiceReviewFrom"),
    ("SyncCounting", "SyncDeviceOnly"),
    ("SyncKindle", "SyncServiceNoKey"),
    ("SyncReviewToast", "SyncServiceReviewFetching"),
    ("SyncServiceReview", "SyncUpToDate"),
];

#[test]
fn no_two_boards_of_a_page_overlap() {
    let Some(root) = root() else { return };
    let canvas: serde_json::Value =
        serde_json::from_str(&read(&root, "design/quire/canvas.json")).expect("canvas.json");
    let boards = canvas["boards"]
        .as_object()
        .expect("canvas.json has the object boards");
    let place = |entry: &serde_json::Value| {
        let n = |key: &str| entry[key].as_f64().unwrap_or(0.0);
        (
            n("x"),
            n("y"),
            n("w"),
            n("h"),
            entry["page"].as_str().map(str::to_owned),
        )
    };
    let boards: Vec<(&String, &serde_json::Value)> = boards.iter().collect();
    let mut overlaps = std::collections::BTreeSet::new();
    for (i, (a, first)) in boards.iter().enumerate() {
        for (b, second) in &boards[i + 1..] {
            let (ax, ay, aw, ah, ap) = place(first);
            let (bx, by, bw, bh, bp) = place(second);
            if ap == bp && ax < bx + bw && bx < ax + aw && ay < by + bh && by < ay + ah {
                let name = |n: &str| n.trim_end_matches(".dc.html").to_owned();
                let (a, b) = (name(a), name(b));
                overlaps.insert(if a < b { (a, b) } else { (b, a) });
            }
        }
    }
    let known: std::collections::BTreeSet<(String, String)> = OVERLAPPING_BOARDS
        .iter()
        .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
        .collect();
    let new: Vec<_> = overlaps.difference(&known).collect();
    let gone: Vec<_> = known.difference(&overlaps).collect();
    assert!(
        new.is_empty() && gone.is_empty(),
        "a board takes a place on its page of canvas.json that no other board takes          (design/quire/README.md). New overlaps: {new:?}. Pairs that no longer overlap, to          remove from OVERLAPPING_BOARDS: {gone:?}"
    );
}

/// The time of a post of the blog in UTC, which sorts as a string: its `go_live_at`, else
/// the start of the first day of `keys` that the post gives.
fn post_time(matter: &toml::Table, keys: &[&str]) -> Option<String> {
    let extra = matter.get("extra");
    if let Some(at) = extra
        .and_then(|e| e.get("go_live_at"))
        .and_then(|v| v.as_str())
    {
        return Some(at.to_owned());
    }
    let day = keys.iter().find_map(|k| matter.get(*k))?;
    Some(format!("{}T00:00:00Z", day.as_datetime()?.date?))
}

/// The time now in the form of `go_live_at` ("2026-11-17T13:00:00Z"), so that the two
/// compare as strings.
fn now_utc() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rest = secs % 86_400;
    // The civil date of a count of days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        rest / 3_600,
        rest % 3_600 / 60,
        rest % 60
    )
}

#[test]
fn now_utc_has_the_form_of_go_live_at() {
    let now = now_utc();
    assert_eq!(now.len(), "2026-11-17T13:00:00Z".len(), "{now}");
    assert!(now.as_str() > "2026-01-01T00:00:00Z", "{now}");
}

#[test]
fn a_post_links_to_no_post_that_goes_live_after_it() {
    let Some(root) = root() else { return };
    let mut posts = std::collections::BTreeMap::new();
    for path in tracked_files(&root) {
        let Some(slug) = path
            .strip_prefix("site/content/blog/")
            .and_then(|p| p.strip_suffix(".md"))
        else {
            continue;
        };
        if slug.contains('/') || slug == "_index" {
            continue;
        }
        let page = read(&root, &path);
        let Some(matter) = front_matter(&page) else {
            continue;
        };
        // A post shows a link from its release, or from the day of its last change.
        let (Some(live), Some(from)) = (
            post_time(&matter, &["date"]),
            post_time(&matter, &["updated", "date"]),
        ) else {
            continue;
        };
        posts.insert(slug.to_owned(), (live, from, page));
    }
    // A link to a post that is live now breaks nothing any more.
    let now = now_utc();
    let mut early = Vec::new();
    for (slug, (_, from, page)) in &posts {
        for link in page.split("](/blog/").skip(1) {
            let target = link.split(['/', ')', '#']).next().unwrap_or("");
            if let Some((live, _, _)) = posts.get(target)
                && live > from
                && *live > now
            {
                early.push(format!("{slug} ({from}) links to {target} ({live})"));
            }
        }
    }
    assert!(
        early.is_empty(),
        "a post links only to posts whose go_live_at is not later than its own, so that no \
         link is broken on the day of its release (docs/website/site.md, \"When a post goes live\"): \
         {early:?}"
    );
}

#[test]
fn the_title_image_takes_a_high_priority_only_on_a_wide_screen() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !(path.starts_with("site/templates/") && path.ends_with(".html")) {
            continue;
        }
        for (n, line) in read(&root, &path).lines().enumerate() {
            if line.contains("fetchpriority=\"high\"")
                && !(line.contains("rel=\"preload\"") && line.contains("(min-width: 601px)"))
            {
                faults.push(format!("{path}:{}: a high priority on a phone", n + 1));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "on a phone the headline is the largest contentful paint, and the title image must not \
         take the bandwidth of its fonts: only a preload for a screen wider than 600 px takes \
         fetchpriority=\"high\" (docs/website/site.md, \"The title image\"): {faults:?}"
    );
}

#[test]
fn each_image_of_the_site_has_its_size() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        let template = path.starts_with("site/templates/") && path.ends_with(".html");
        let style = path.starts_with("site/") && path.ends_with(".css");
        if !template && !style {
            continue;
        }
        let text = read(&root, &path);
        if template {
            for tag in text.split("<img").skip(1) {
                let tag = tag.split('>').next().unwrap_or("");
                if !(tag.contains(" width=") && tag.contains(" height=")) {
                    faults.push(format!("{path}: <img{tag}>"));
                }
            }
        }
        let flat: String = text.chars().filter(|c| !c.is_whitespace()).collect();
        if flat.contains("aspect-ratio:auto") {
            faults.push(format!("{path}: aspect-ratio: auto"));
        }
    }
    assert!(
        faults.is_empty(),
        "each image of the site has width and height, and no style sets aspect-ratio: auto, \
         which takes away the ratio of an image until it loads (docs/website/site.md, \"No image \
         without its size\"): {faults:?}"
    );
}

/// The page of the landing page that reads itself aloud marks each word at its measured time in
/// the recording. Without a time for each word, the marks run up to 0.8 s away from the voice.
#[test]
fn each_word_of_the_narration_has_its_time() {
    let Some(root) = root() else { return };
    let data: toml::Table = read(&root, "site/data/narration.toml")
        .parse()
        .expect("narration.toml");
    let page = data["paragraphs"]
        .as_array()
        .expect("paragraphs")
        .iter()
        .filter_map(|p| p.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let mut spoken = Vec::new();
    let mut last = 0.0;
    for sentence in data["sentence"].as_array().expect("sentences") {
        let text = sentence["text"].as_str().expect("text");
        let time = |key: &str| sentence[key].as_float().expect("a time");
        let words: Vec<f64> = sentence["words"]
            .as_array()
            .expect("words")
            .iter()
            .filter_map(|w| w.as_float())
            .collect();
        assert_eq!(
            words.len(),
            text.split_whitespace().count(),
            "site/data/narration.toml gives the start of each word: {text}"
        );
        assert!(
            time("start") >= last,
            "the sentences follow each other: {text}"
        );
        last = time("start");
        for start in words {
            assert!(
                start >= last && start < time("end"),
                "the words follow each other inside their sentence, but one starts at {start}: \
                 {text}"
            );
            last = start;
        }
        last = time("end");
        spoken.push(text);
    }
    assert_eq!(
        spoken.join(" "),
        page,
        "the voice reads the text of the page"
    );
}

/// The components of the site that have no call yet. Each one is an open fault: its repair
/// removes the component and its name from this list. Never add a name.
const UNCALLED_COMPONENTS: [&str; 1] = ["live_add"];

#[test]
fn each_component_of_the_site_has_a_call() {
    let Some(root) = root() else { return };
    let mut texts = Vec::new();
    for path in tracked_files(&root) {
        let site = path.starts_with("site/templates/") || path.starts_with("site/content/");
        if site && (path.ends_with(".html") || path.ends_with(".md")) {
            texts.push((read(&root, &path), path));
        }
    }
    let mut faults = Vec::new();
    let mut defined = Vec::new();
    for (text, path) in &texts {
        for definition in text.split("{% component ").skip(1) {
            let name: String = definition
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let call = format!("{{{{<{name}");
            let called = texts.iter().any(|(t, _)| {
                t.match_indices(&call).any(|(at, _)| {
                    let next = t[at + call.len()..].chars().next();
                    !next.is_some_and(|c| c.is_ascii_alphanumeric() || c == '_')
                })
            });
            if called == UNCALLED_COMPONENTS.contains(&name.as_str()) {
                faults.push(format!("{path}: {name}"));
            }
            defined.push(name);
        }
    }
    for name in UNCALLED_COMPONENTS {
        if !defined.iter().any(|d| d == name) {
            faults.push(format!("UNCALLED_COMPONENTS: {name} is no component"));
        }
    }
    assert!(
        faults.is_empty(),
        "each component of the site has a call in a template or a page, and a component \
         without one is removed with its assets and the code that makes them (the header of \
         site/templates/components.html); UNCALLED_COMPONENTS lists only the components that \
         have no call: {faults:?}"
    );
}

/// The rows of the table of `text` that starts with `header`: the header cells, then each row
/// as its cells.
fn table_rows(text: &str, header: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let cells = |line: &str| -> Vec<String> {
        line.trim_matches('|')
            .split(" | ")
            .map(|c| c.trim().to_owned())
            .collect()
    };
    let mut lines = text.lines().skip_while(|l| !l.starts_with(header));
    let head = lines.next().map(cells).unwrap_or_default();
    let rows = lines
        .skip(1)
        .take_while(|l| l.starts_with('|'))
        .map(cells)
        .collect();
    (head, rows)
}

/// The state of a cell of a support table, in the words of either table: "yes", "no",
/// "from <version>", or "unconfirmed from <version>". A version of the firmware leaves out
/// its last ".0" and its build number (a last part of four digits or more): "from database
/// 133 (firmware 4.3.8842)" is "from 4.3".
fn support_state(cell: &str) -> String {
    let lower = cell.to_lowercase();
    let version = lower
        .split("from ")
        .nth(1)
        .map(|rest| {
            rest.strip_prefix("database ")
                .and_then(|r| r.split_once("firmware "))
                .map_or(rest, |(_, firmware)| firmware)
        })
        .and_then(|rest| {
            rest.split(|c: char| !(c.is_ascii_digit() || c == '.'))
                .next()
        })
        .map(|v| {
            let v = v.trim_end_matches('.');
            let v = v.strip_suffix(".0").unwrap_or(v);
            let v = v
                .rsplit_once('.')
                .filter(|(_, build)| build.len() >= 4)
                .map_or(v, |(head, _)| head);
            v.to_owned()
        });
    let base = if lower.starts_with("unconfirmed") {
        "unconfirmed"
    } else if lower.starts_with("supported from") || lower.starts_with("from ") {
        "from"
    } else if lower.starts_with("supported") || lower.starts_with("yes") {
        "yes"
    } else if lower.starts_with("not supported") || lower.starts_with("no") {
        "no"
    } else {
        "?"
    };
    match (base, version) {
        ("from" | "unconfirmed", Some(v)) => format!("{base} {v}"),
        _ => base.to_owned(),
    }
}

/// The state of a cell of site/data/e-readers.toml ("yes", "no", "unc", with a note after a
/// colon) in the words of `support_state`.
fn site_state(cell: &str) -> String {
    let (kind, note) = cell.split_once(':').unwrap_or((cell, ""));
    match kind {
        "yes" => support_state(&format!("Supported {note}")),
        "unc" => support_state(&format!("Unconfirmed {note}")),
        "no" => "no".to_owned(),
        _ => "?".to_owned(),
    }
}

/// The faults of one family of site/data/e-readers.toml against the support table of its docs.
fn family_faults(root: &Path, family: &toml::Table) -> Vec<String> {
    let s = |t: &toml::Table, k: &str| t.get(k).and_then(|v| v.as_str()).unwrap_or("").to_owned();
    let list = |t: &toml::Table, k: &str| -> Vec<toml::Value> {
        t.get(k)
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default()
    };
    let id = s(family, "id");
    let text = read(root, &s(family, "docs"));
    let section = text.split("Support by firmware").nth(1).unwrap_or("");
    let (head, rows) = table_rows(section, &s(family, "table"));
    let mut faults = Vec::new();
    if rows.len() < 10 {
        faults.push(format!(
            "{id}: {} rows in the table of the docs",
            rows.len()
        ));
    }
    // The column of the docs for each line of the site, in the order of the lines.
    let cols: Vec<usize> = list(family, "lines")
        .iter()
        .filter_map(|l| l.as_table())
        .map(|l| {
            let name = s(l, "docs");
            head.iter().position(|h| *h == name).unwrap_or_else(|| {
                faults.push(format!("{id}: no column {name:?} in the docs"));
                usize::MAX
            })
        })
        .collect();
    let mut used = std::collections::BTreeSet::new();
    let mut check = |name: &str, site: Vec<String>, faults: &mut Vec<String>| {
        let Some(row) = rows.iter().find(|r| r[0] == name) else {
            faults.push(format!("{id}: no row {name:?} in the docs"));
            return;
        };
        used.insert(name.to_owned());
        let docs: Vec<String> = cols
            .iter()
            .map(|&c| {
                row.get(c)
                    .map_or("?".to_owned(), |cell| support_state(cell))
            })
            .collect();
        if docs != site || docs.iter().any(|c| c == "?") {
            faults.push(format!("{id}: {name:?}: docs {docs:?}, site {site:?}"));
        }
    };
    for a in list(family, "always_docs") {
        check(
            a.as_str().unwrap_or(""),
            vec!["yes".to_owned(); cols.len()],
            &mut faults,
        );
    }
    for row in list(family, "rows").iter().filter_map(|r| r.as_table()) {
        for (dir, key) in [("in", "in_docs"), ("out", "out_docs")] {
            let cells: Vec<String> = list(row, dir)
                .iter()
                .map(|c| c.as_str().unwrap_or("").to_owned())
                .collect();
            let name = s(row, key);
            if cells.iter().all(|c| c == "na") != name.is_empty() {
                faults.push(format!(
                    "{id}: {:?} {dir}: a direction that applies names its row of the docs, and only such a direction",
                    s(row, "what")
                ));
            }
            if !name.is_empty() {
                check(
                    &name,
                    cells.iter().map(|c| site_state(c)).collect(),
                    &mut faults,
                );
            }
        }
    }
    for row in &rows {
        if !used.contains(&row[0]) {
            faults.push(format!(
                "{id}: the site shows no row {:?} of the docs",
                row[0]
            ));
        }
    }
    faults
}

#[test]
fn the_site_shows_the_support_that_the_docs_give() {
    let Some(root) = root() else { return };
    let data: toml::Table = read(&root, "site/data/e-readers.toml")
        .parse()
        .expect("site/data/e-readers.toml is TOML");
    let families: Vec<toml::Table> = data
        .get("family")
        .and_then(|f| f.as_array())
        .map(|a| a.iter().filter_map(|f| f.as_table().cloned()).collect())
        .unwrap_or_default();
    let mut faults: Vec<String> = families
        .iter()
        .flat_map(|f| family_faults(&root, f))
        .collect();
    if families.len() < 3 {
        faults.push(format!("{} families on the site", families.len()));
    }
    assert!(
        faults.is_empty(),
        "each support list of site/data/e-readers.toml shows the states of the table \"Support by \
         firmware\" of its docs (docs/devices/kobo.md, docs/devices/kindle.md), and each row of \
         that table: the site promises what the checks of the docs prove. Change both in the same \
         commit: {faults:?}"
    );
}

#[test]
fn a_support_state_reads_the_firmware_without_its_build() {
    assert_eq!(
        support_state("Supported from database 133 (firmware 4.3.8842)"),
        "from 4.3"
    );
    assert_eq!(support_state("From 4.3"), "from 4.3");
    assert_eq!(
        support_state("Supported from 5.18.1 for yellow"),
        "from 5.18.1"
    );
    assert_eq!(support_state("Supported from 5.3.0"), "from 5.3");
}

#[test]
fn the_kobo_document_gives_the_database_versions_of_the_code() {
    let Some(root) = root() else { return };
    let layout = read(&root, "crates/ryn-kobo/src/layout.rs");
    let oldest = const_value(&layout, "OLDEST_VERSION").unwrap_or(-1);
    let newest = const_value(&layout, "NEWEST_VERSION").unwrap_or(-1);
    let doc = read(&root, "docs/devices/kobo.md");
    let sentences = [
        format!("Readwyn reads and writes the databases of versions {oldest} to {newest}:"),
        format!("- The number is from {oldest} to {newest}."),
    ];
    let missing: Vec<&String> = sentences.iter().filter(|s| !doc.contains(*s)).collect();
    assert!(
        missing.is_empty(),
        "docs/devices/kobo.md, \"Supported database versions\", gives the range of `OLDEST_VERSION` \
         ({oldest}) and `NEWEST_VERSION` ({newest}) of crates/ryn-kobo/src/layout.rs: the check \
         before a write refuses every other version. Change the range of the document and its \
         table of firmware with the constants. Missing: {missing:?}"
    );
}

/// The engines of speech that no message names, in lower case: the user chooses a voice,
/// never a model.
const SPEECH_ENGINES: [&str; 3] = ["kokoro", "piper", "pocket tts"];

#[test]
fn only_the_credits_name_an_engine_of_speech() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for path in tracked_files(&root) {
        if !path.starts_with("locales/") || !path.ends_with(".ftl") {
            continue;
        }
        let mut id = String::new();
        for (n, line) in read(&root, &path).lines().enumerate() {
            if line.starts_with('#') {
                continue;
            }
            // A message or a term starts a line with its id and `=`; a value goes on in the
            // indented lines below it.
            if !line.starts_with(char::is_whitespace)
                && let Some((name, _)) = line.split_once('=')
            {
                id = name.trim().to_owned();
            }
            let lower = line.to_lowercase();
            if !id.starts_with("tts-credit-") && SPEECH_ENGINES.iter().any(|e| lower.contains(e)) {
                faults.push(format!("{path}:{}: {id}", n + 1));
            }
        }
    }
    assert!(
        faults.is_empty(),
        "no message names an engine of speech ({SPEECH_ENGINES:?}) except the credits \
         (`tts-credit-*`): the user chooses a voice, never a model (docs/reading/listening.md). Name the \
         voice or its quality (`tts-quality-natural`): {faults:?}"
    );
}

/// The posts of the blog: the path, the front matter, and the body of each.
fn posts(root: &std::path::Path) -> Vec<(String, toml::Table, String)> {
    tracked_files(root)
        .into_iter()
        .filter(|p| {
            p.starts_with("site/content/blog/") && p.ends_with(".md") && !p.ends_with("_index.md")
        })
        .filter_map(|path| {
            let page = read(root, &path);
            let matter = front_matter(&page)?;
            let body = page.strip_prefix("+++")?.split_once("\n+++")?.1.to_owned();
            Some((path, matter, body))
        })
        .collect()
}

/// The slugs of `extra.topics` of the index of the blog, each with whether its posts are
/// Readwyn posts (the topic has a chapter of the landing page, `feature`).
fn topics(root: &std::path::Path) -> Vec<(String, bool)> {
    let index = front_matter(&read(root, "site/content/blog/_index.md")).unwrap_or_default();
    index
        .get("extra")
        .and_then(|e| e.get("topics"))
        .and_then(|t| t.as_array())
        .into_iter()
        .flatten()
        .filter_map(|t| {
            let slug = t.get("slug")?.as_str()?.to_owned();
            Some((slug, t.get("feature").is_some()))
        })
        .collect()
}

#[test]
fn each_post_has_the_front_matter_and_the_headings_of_a_post() {
    let Some(root) = root() else { return };
    let topics = topics(&root);
    let mut faults = Vec::new();
    for (path, matter, body) in posts(&root) {
        let extra = matter.get("extra");
        let get = |k: &str| extra.and_then(|e| e.get(k));
        if matter
            .get("authors")
            .and_then(|a| a.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
            != Some(vec!["Siddharth Venu"])
        {
            faults.push(format!("{path}: authors = [\"Siddharth Venu\"]"));
        }
        let topic = get("topic").and_then(|t| t.as_str()).unwrap_or_default();
        if !topics.iter().any(|(slug, _)| slug == topic) {
            faults.push(format!("{path}: extra.topic \"{topic}\" is a slug of extra.topics of site/content/blog/_index.md"));
        }
        if !get("order").is_some_and(|o| o.is_integer()) {
            faults.push(format!("{path}: extra.order is an integer"));
        }
        let share = get("share").and_then(|s| s.as_str()).unwrap_or_default();
        if share.is_empty()
            || !root
                .join(format!("site/static/share/{share}.jpg"))
                .is_file()
        {
            faults.push(format!(
                "{path}: extra.share \"{share}\" names an image of site/static/share/"
            ));
        }
        if get("share_alt")
            .and_then(|s| s.as_str())
            .is_none_or(str::is_empty)
        {
            faults.push(format!("{path}: extra.share_alt describes the share image"));
        }
        let mut fence = false;
        for line in body.lines() {
            if line.starts_with("```") {
                fence = !fence;
            }
            if fence {
                continue;
            }
            if line.starts_with("# ") {
                faults.push(format!(
                    "{path}: the template writes the h1 from the title, so a heading of the body \
                     starts with \"## \""
                ));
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

/// The features of Readwyn that are not built, as a post could name them. A post can name
/// the apps of other makers ("the Kobo Android app").
const NOT_BUILT: [&str; 9] = [
    "Hardcover sync",
    "StoryGraph sync",
    "Readwyn for iPhone",
    "Readwyn for iPad",
    "Readwyn for Android",
    "Readwyn's iPhone app",
    "Readwyn's iPad app",
    "Readwyn's Android app",
    "Readwyn on iPhone",
];

#[test]
fn no_post_names_a_feature_that_is_not_built() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for (path, _, body) in posts(&root) {
        for feature in NOT_BUILT {
            if body.to_lowercase().contains(&feature.to_lowercase()) {
                faults.push(format!("{path}: {feature}"));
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

/// The Readwyn posts whose fact that only Readwyn can give is a measurement or a result of
/// the corpus, not a capture, a menu path, or a label of the app.
const FACT_OF_A_MEASUREMENT: [&str; 2] = [
    "site/content/blog/ebook-manager-arm64-linux.md",
    "site/content/blog/mobi-kf8-combo-files.md",
];

#[test]
fn each_readwyn_post_gives_a_fact_that_only_readwyn_can_give() {
    let Some(root) = root() else { return };
    let topics = topics(&root);
    let mut faults = Vec::new();
    for (path, matter, body) in posts(&root) {
        let topic = matter
            .get("extra")
            .and_then(|e| e.get("topic"))
            .and_then(|t| t.as_str())
            .unwrap_or_default();
        let readwyn = topics
            .iter()
            .any(|(slug, feature)| slug == topic && *feature);
        let marked = body.contains("{{<plate") || body.contains('›') || body.contains('“');
        if readwyn && !marked && !FACT_OF_A_MEASUREMENT.contains(&path.as_str()) {
            faults.push(path);
        }
    }
    assert!(
        faults.is_empty(),
        "{} faults:\n{}",
        faults.len(),
        faults.join("\n")
    );
}

/// The names of the Linux packages that `tools/make-linux-packages` makes, with `VERSION` for
/// the version: cargo-deb names a deb `<name>_<version>-<revision>_<arch>.deb` (revision 1 by
/// default, arch amd64 or arm64), cargo-generate-rpm names an rpm
/// `<name>-<version>-<release>.<arch>.rpm` (release 1 by default, arch x86_64 or aarch64), and
/// the tool names the tar file of the server itself.
fn linux_package_names(root: &std::path::Path) -> std::collections::BTreeSet<String> {
    let mut names = std::collections::BTreeSet::new();
    for manifest in [
        "crates/ryn-app/Cargo.toml",
        "crates/ryn-headless/Cargo.toml",
    ] {
        let table: toml::Table = read(root, manifest).parse().unwrap_or_default();
        let meta = table.get("package").and_then(|p| p.get("metadata"));
        if let Some(deb) = meta.and_then(|m| m.get("deb")) {
            let name = deb.get("name").and_then(|n| n.as_str()).unwrap_or_default();
            let revision = deb.get("revision").and_then(|r| r.as_str()).unwrap_or("1");
            for arch in ["amd64", "arm64"] {
                names.insert(format!("{name}_VERSION-{revision}_{arch}.deb"));
            }
        }
        if let Some(rpm) = meta.and_then(|m| m.get("generate-rpm")) {
            let name = rpm.get("name").and_then(|n| n.as_str()).unwrap_or_default();
            let release = rpm.get("release").and_then(|r| r.as_str()).unwrap_or("1");
            for arch in ["x86_64", "aarch64"] {
                names.insert(format!("{name}-VERSION-{release}.{arch}.rpm"));
            }
        }
    }
    let tool = read(root, "tools/make-linux-packages");
    for line in tool.lines() {
        if let Some(rest) = line.trim().strip_prefix("local name=\"") {
            let pattern = rest.split('"').next().unwrap_or_default();
            for arch in ["x86_64", "aarch64"] {
                names.insert(format!(
                    "{}.tar.gz",
                    pattern
                        .replace("$VERSION", "VERSION")
                        .replace("$arch", arch)
                ));
            }
        }
    }
    names
}

#[test]
fn the_download_page_names_the_packages_that_the_tool_makes() {
    let Some(root) = root() else { return };
    let made = linux_package_names(&root);
    let page = read(&root, "site/templates/download.html");
    let shown: std::collections::BTreeSet<String> = page
        .split("<td class=\"file\">")
        .skip(1)
        .filter_map(|cell| cell.split('<').next())
        .map(|name| name.replace("{{ v }}", "VERSION"))
        .collect();
    assert!(
        made.len() == 10 && shown == made,
        "the files of site/templates/download.html are the packages of \
         tools/make-linux-packages (docs/website/site.md, \"The version\"):\nonly on the page: {:?}\n\
         only made: {:?}",
        shown.difference(&made).collect::<Vec<_>>(),
        made.difference(&shown).collect::<Vec<_>>()
    );
}

/// The value of the string constant `name` of the Rust source `source`.
fn string_constant(source: &str, name: &str) -> String {
    let rest = source
        .split(&format!("pub const {name}: &str ="))
        .nth(1)
        .unwrap_or_default();
    rest.split('"').nth(1).unwrap_or_default().to_owned()
}

/// GPL-3.0 asks for the place of the source of espeak-ng next to each copy. The data of
/// espeak-ng comes from readwyn.com, and the app links to this page.
#[test]
fn the_acknowledgements_link_to_the_source_of_the_espeak_ng_that_ships() {
    let Some(root) = root() else { return };
    let tool = read(&root, "tools/espeak-build/src/lib.rs");
    let link = format!(
        "href=\"{}/tree/{}\"",
        string_constant(&tool, "SOURCE_REPOSITORY"),
        string_constant(&tool, "SOURCE_TAG")
    );
    let version = format!("Version {}", string_constant(&tool, "VERSION"));
    let page = read(&root, "site/templates/acknowledgements.html");
    assert!(
        link.len() > "href=\"/tree/\"".len() && page.contains(&link) && page.contains(&version),
        "site/templates/acknowledgements.html names \"{version}\" and has the link {link}: \
         SOURCE_REPOSITORY, SOURCE_TAG, and VERSION of tools/espeak-build/src/lib.rs"
    );
}

/// The notices of the pronunciation data have their home beside the data in
/// `vendor/misaki-rs/data/`. `espeak-build site` copies them beside the data of the site
/// (`notices` of `tools/espeak-build/src/pronunciation.rs`), and nobody edits a copy.
#[test]
fn the_notices_of_the_pronunciation_data_on_the_site_are_copies_of_their_home() {
    let Some(root) = root() else { return };
    let tool = read(&root, "tools/espeak-build/src/pronunciation.rs");
    for name in ["NOTICE.md", "LICENSE-misaki"] {
        assert!(
            tool.contains(&format!("\"{name}\"")),
            "`notices` of tools/espeak-build/src/pronunciation.rs names {name}"
        );
        let home = read(&root, &format!("vendor/misaki-rs/data/{name}"));
        let copy = read(&root, &format!("site/static/voices/pronunciation/1/{name}"));
        assert!(
            home == copy,
            "site/static/voices/pronunciation/1/{name} differs from vendor/misaki-rs/data/{name}: \
             change the file of vendor/, and run `cargo run -p espeak-build -- site`"
        );
    }
}

/// A sample clip is the output of a model of other people: the notice beside the clips
/// gives the voice, the model, and the licence of each one.
#[test]
fn the_notice_of_the_sample_clips_names_each_clip() {
    let Some(root) = root() else { return };
    let folder = "crates/ryn-tts/samples/";
    let notice = read(&root, &format!("{folder}NOTICE.md"));
    let rows: Vec<&str> = notice
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split('`').next())
        .collect();
    let clips: Vec<String> = tracked_files(&root)
        .into_iter()
        .filter_map(|file| Some(file.strip_prefix(folder)?.to_owned()))
        .filter(|name| name.ends_with(".opus"))
        .collect();
    let missing: Vec<&String> = clips
        .iter()
        .filter(|clip| !rows.contains(&clip.as_str()))
        .collect();
    let gone: Vec<&&str> = rows
        .iter()
        .filter(|row| !clips.iter().any(|clip| clip == **row))
        .collect();
    assert!(
        !clips.is_empty() && missing.is_empty() && gone.is_empty(),
        "{folder}NOTICE.md has one row for each clip of the folder, with its voice, its model, \
         and its licence. Clips without a row: {missing:?}. Rows without a clip: {gone:?}"
    );
}

/// The review rounds that a post passes before it goes live (`docs/website/site.md`, "A post").
const REVIEW_ROUNDS: i64 = 5;

#[test]
fn a_live_or_scheduled_post_passed_its_review_rounds() {
    let Some(root) = root() else { return };
    let mut faults = Vec::new();
    for (path, matter, _) in posts(&root) {
        let extra = matter.get("extra");
        let draft = matter
            .get("draft")
            .and_then(|d| d.as_bool())
            .unwrap_or(false);
        let scheduled = extra.and_then(|e| e.get("go_live_at")).is_some();
        let rounds = extra
            .and_then(|e| e.get("review_rounds"))
            .and_then(|r| r.as_integer())
            .unwrap_or(0);
        let reviewed = extra.and_then(|e| e.get("reviewed")).is_some();
        if (!draft || scheduled) && (rounds < REVIEW_ROUNDS || !reviewed) {
            faults.push(format!(
                "{path}: draft = false or a go_live_at needs {REVIEW_ROUNDS} review rounds \
                 (review_rounds = {rounds}, reviewed set: {reviewed})"
            ));
        }
    }
    assert!(
        faults.is_empty(),
        "a new post stays a draft until its review (docs/website/site.md, \"A post\"):\n{}",
        faults.join("\n")
    );
}

/// The numbers with a comma in `text` (`48,600`, `1,954,300`), as written. A number that
/// goes on with a decimal point is left out.
fn grouped_numbers(text: &str) -> Vec<&str> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let starts = bytes[i].is_ascii_digit()
            && (i == 0 || !(bytes[i - 1].is_ascii_digit() || matches!(bytes[i - 1], b',' | b'.')));
        if !starts {
            i += 1;
            continue;
        }
        let mut end = i;
        while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b',') {
            end += 1;
        }
        let mut number = &text[i..end];
        number = number.trim_end_matches(',');
        let groups: Vec<&str> = number.split(',').collect();
        let decimal = bytes.get(i + number.len()) == Some(&b'.')
            && bytes
                .get(i + number.len() + 1)
                .is_some_and(u8::is_ascii_digit);
        let well_formed = groups.len() > 1
            && (1..=3).contains(&groups[0].len())
            && groups[1..].iter().all(|g| g.len() == 3);
        if well_formed && !decimal {
            out.push(number);
        }
        i = end;
    }
    out
}

/// The numbers of hundreds of a post that counts the words of Project Gutenberg's books and
/// that are not counts of `site/data/blog-word-counts.md`: sums of its counts, counts of other
/// sources (each named in its post), and a number that counts no words.
const WORD_COUNTS_NOT_IN_THE_TABLE: [(&str, &str); 9] = [
    ("how-many-books-fit-on-an-e-reader.md", "12,300"),
    ("how-long-is-war-and-peace.md", "132,900"),
    ("how-long-is-war-and-peace.md", "220,500"),
    ("how-many-words-in-a-novel.md", "17,500"),
    ("how-many-words-in-a-novel.md", "185,400"),
    ("how-many-words-in-a-novel.md", "37,900"),
    ("longest-classic-novels-by-word-count.md", "1,954,300"),
    ("short-classics-to-read-in-a-day.md", "17,500"),
    ("short-classics-to-read-in-a-day.md", "295,800"),
];

/// A post that links Project Gutenberg gives a count of hundreds (at least 10,000, not a
/// round thousand) only if `site/data/blog-word-counts.md` has it (`docs/website/site.md`, "Word counts
/// in a post"). A count of another method (48,900 for 49,000) fails.
#[test]
fn a_word_count_of_a_post_is_a_count_of_the_table() {
    let Some(root) = root() else { return };
    let table = read(&root, "site/data/blog-word-counts.md");
    let known: std::collections::HashSet<&str> = grouped_numbers(&table).into_iter().collect();
    let mut faults = Vec::new();
    for (path, _, _) in posts(&root) {
        let page = read(&root, &path);
        if !page.to_lowercase().contains("gutenberg.org") {
            continue;
        }
        let name = path.rsplit('/').next().unwrap_or(&path);
        for number in grouped_numbers(&page) {
            let Ok(value) = number.replace(',', "").parse::<u64>() else {
                continue;
            };
            let of_hundreds = value >= 10_000 && value % 100 == 0 && value % 1000 != 0;
            if of_hundreds
                && !known.contains(number)
                && !WORD_COUNTS_NOT_IN_THE_TABLE.contains(&(name, number))
            {
                faults.push(format!("{path}: {number}"));
            }
        }
    }
    faults.sort();
    faults.dedup();
    assert!(
        faults.is_empty(),
        "a post gives a word count that site/data/blog-word-counts.md does not have; count the \
         book by its method and add the row first (docs/website/site.md, \"Word counts in a post\"):\n{}",
        faults.join("\n")
    );
}

#[test]
fn a_grouped_number_is_read_whole() {
    assert_eq!(
        grouped_numbers("about 48,600 words, 1,954,300, 3.25 and 1,000.5, 2026"),
        vec!["48,600", "1,954,300"]
    );
}

/// The rows of the table of the section "The journeys" of `docs/journeys.md`: the ID of
/// each row and its last cell (the column "Exists").
fn journey_rows(document: &str) -> Vec<(String, String)> {
    let Some(start) = document.find("\n## The journeys\n") else {
        return Vec::new();
    };
    let section = &document[start + 1..];
    let end = section[3..]
        .find("\n## ")
        .map_or(section.len(), |at| at + 3);
    section[..end]
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("| `")?;
            let (id, _) = rest.split_once('`')?;
            let cells: Vec<&str> = line.trim_end_matches('|').split('|').collect();
            Some((id.to_owned(), cells.last()?.trim().to_owned()))
        })
        .collect()
}

/// Each journey file of `tools/journeys/journeys/` has its row in the table "The journeys"
/// of `docs/journeys.md`, and each row whose column "Exists" does not say "No" has its file.
/// The repair run runs each journey file each day on Linux and on macOS (`ryn-journeys run`
/// with no ID), so each journey that the document lists as existing runs each day.
#[test]
fn each_journey_of_the_document_is_a_file_and_each_file_is_in_the_document() {
    let Some(root) = root() else { return };
    let rows = journey_rows(&read(&root, "docs/journeys.md"));
    assert!(rows.len() > 10, "no table of journeys: {rows:?}");
    let mut files: Vec<String> = std::fs::read_dir(root.join("tools/journeys/journeys"))
        .expect("tools/journeys/journeys")
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.strip_suffix(".json").map(str::to_owned)
        })
        .collect();
    files.sort();
    let without_row: Vec<&String> = files
        .iter()
        .filter(|f| !rows.iter().any(|(id, _)| id == *f))
        .collect();
    assert!(
        without_row.is_empty(),
        "these journey files have no row in the table \"The journeys\" of docs/journeys.md: \
         {without_row:?}"
    );
    let without_file: Vec<&String> = rows
        .iter()
        .filter(|(id, exists)| !exists.starts_with("No") && !files.contains(id))
        .map(|(id, _)| id)
        .collect();
    assert!(
        without_file.is_empty(),
        "these rows of docs/journeys.md say that the journey exists, and \
         tools/journeys/journeys/ has no file of it: {without_file:?}"
    );
}

#[test]
fn the_rows_of_journeys_are_read_from_their_section_only() {
    let document = "# J\n\n## The journeys\n\n| ID | Exists |\n|---|---|\n| `a` | x | Yes. |\n\
                    | `b` | No. |\n\n## Other\n\n| `c` | Yes. |\n";
    assert_eq!(
        journey_rows(document),
        [
            ("a".to_owned(), "Yes.".to_owned()),
            ("b".to_owned(), "No.".to_owned())
        ]
    );
}
