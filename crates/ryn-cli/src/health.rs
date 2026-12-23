//! The commands of Library health, the duplicates, and the upkeep of a library: the findings,
//! the fixes, the merges, the file check, the compaction, and the order of the libraries.
//!
//! - A finding has the ID `CHECK:BOOK`: the name of the check (`Check`, in kebab case) and
//!   the book. `health findings CHECK` gives the IDs. `health fix` and `health ignore` take
//!   them.
//! - A command that changes books after a review (`health fix`, `book merge`, `duplicates
//!   merge`) prints what it would do, and does it only with `--apply`. So an agent reads
//!   the changes first.
//! - A group of duplicates has no stored ID. Its ID is the ID of its first book, and
//!   `duplicates merge` takes the ID of any book of the group, so the ID stays valid after
//!   another group changes.
//! - A book can be in more than one group: with one book by the ISBN, and with another by the
//!   title. Then two groups can have the same ID, so `duplicates merge` refuses the ID of
//!   such a book and names the `book merge` of each group.

use ryn_api::health::{BookMerge, Check, DuplicateGroup, Finding, FixChange, FixRequest};
use ryn_api::{BookId, Format, LibraryId};
use serde_json::{Value, json};

use crate::commands::{Ctx, choice};
use crate::{CliError, CliResult, Output, PROGRAM, json, lists};

/// The ID of a finding: the check and the book, `case:42`.
fn finding_id(check: Check, book: BookId) -> String {
    format!("{}:{}", check_name(check), book.0)
}

fn check_name(check: Check) -> String {
    json::value(&check).as_str().unwrap_or_default().to_owned()
}

fn check_of(text: &str) -> CliResult<Check> {
    choice(text, &Check::ALL, "check")
}

/// A finding of the command line: `CHECK:BOOK`, or `CHECK` alone for every finding of the
/// check if `whole_check` allows it.
fn parse_finding(text: &str, whole_check: bool) -> CliResult<(Check, Option<BookId>)> {
    match text.split_once(':') {
        Some((check, book)) => Ok((check_of(check)?, Some(crate::commands::book_id(book)?))),
        None if whole_check => Ok((check_of(text)?, None)),
        None => Err(CliError::usage(format!(
            "{text} is no finding: give CHECK:BOOK, as `{PROGRAM} health findings CHECK` gives it"
        ))),
    }
}

fn finding(check: Check, finding: &Finding) -> Value {
    json!({
        "id": finding_id(check, finding.row.id),
        "book": json::book_ref(finding.row.id.0, &finding.row.title, &finding.row.authors),
        "detail": finding.detail,
    })
}

/// A group of duplicates. Its ID is the ID of its first book: the book that a merge keeps
/// by default, as in the merge sheet of the window. Two groups with the same first book have
/// the same ID ([`group_of`]).
fn group(group: &DuplicateGroup) -> Value {
    json!({
        "id": group.books.first().map(|b| b.row.id.0),
        "strength": json::value(&group.strength),
        "reason": group.reason,
        "books": group.books.iter().map(|b| {
            let mut row = json::row(&b.row);
            row["size"] = json!(b.size);
            row
        }).collect::<Vec<_>>(),
    })
}

pub(crate) fn health(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let health = ctx.api()?.library_health(&library.id)?;
    let checks: Vec<Value> = health
        .checks
        .iter()
        .map(|c| {
            json!({
                "check": check_name(c.check),
                "count": c.count,
                "ignored": c.ignored,
                "fix": json::value(&c.check.fix()),
            })
        })
        .collect();
    Ok(Output::List(
        json!({
            "checks": checks,
            "duplicate_count": health.duplicate_count,
            "duplicates": health.duplicates.iter().map(group).collect::<Vec<_>>(),
            "fields": json::value(&health.fields),
            "unchecked": health.unchecked,
        }),
        &["/checks", "/duplicates"],
    ))
}

pub(crate) fn findings(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let check = check_of(ctx.arg(0))?;
    let found = ctx.api()?.health_findings(&library.id, check)?;
    Ok(Output::List(
        json!({
            "check": check_name(check),
            "total": found.total,
            "ignored": found.ignored,
            "settled": found.settled,
            "findings": found.findings.iter().map(|f| finding(check, f)).collect::<Vec<_>>(),
            "ignored_findings": found.ignored_findings.iter().map(|f| finding(check, f)).collect::<Vec<_>>(),
        }),
        &["/findings", "/ignored_findings"],
    ))
}

/// A change of a fix with every key of its type: `--fields authors` is no unknown key if each
/// change is about a title.
fn change(change: &FixChange) -> Value {
    let mut value = json::value(change);
    value["authors"] = json!(change.authors);
    value["series"] = json::value(&change.series);
    value
}

/// `health fix`. A check without a fix (`missing-details`, for example) is a usage error
/// that names `book edit` and `details fetch`. Two findings that give one field of a book two
/// values are a usage error too: the changes of one fix belong together (a title without the
/// series, and the series), so the command never leaves out one of them.
pub(crate) fn fix(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let api = ctx.api()?;
    // Each change with the finding of the command line that gave it.
    let mut found: Vec<(&str, FixChange)> = Vec::new();
    let mut spellings = Vec::new();
    let mut keep = None;
    for text in ctx.args_from(0) {
        let (check, book) = parse_finding(text, true)?;
        let request = match FixRequest::of(check, book) {
            Some(FixRequest::OneName { book, .. }) => FixRequest::OneName {
                book,
                keep: ctx.value("--keep").map(str::to_owned),
            },
            Some(request) => request,
            None if check == Check::AuthorSpellings => {
                return Err(CliError::usage(format!(
                    "{text}: the fix of author-spellings needs the book of a finding, author-spellings:BOOK"
                )));
            }
            None => {
                return Err(CliError::usage(format!(
                    "the check {} has no fix here: `{PROGRAM} book edit` changes the details, and `{PROGRAM} details fetch` fetches them",
                    check_name(check)
                )));
            }
        };
        let preview = api.preview_fix(&library.id, &request)?;
        for change in preview.changes {
            match found
                .iter()
                .find(|(_, c)| c.book == change.book && c.field == change.field)
            {
                None => found.push((text.as_str(), change)),
                Some((_, same)) if *same == change => {}
                Some((other, _)) => {
                    return Err(CliError::usage(format!(
                        "{other} and {text} give the book {} a different value of the field {}. Fix one of them, then the other, each with its own `{PROGRAM} health fix`.",
                        change.book.0,
                        json::value(&change.field).as_str().unwrap_or_default()
                    )));
                }
            }
        }
        spellings.extend(preview.spellings);
        keep = keep.or(preview.keep);
    }
    let changes: Vec<FixChange> = found.into_iter().map(|(_, change)| change).collect();
    let apply = ctx.flag("--apply");
    let answer = json!({
        "applied": apply,
        "changes": changes.iter().map(change).collect::<Vec<_>>(),
        "spellings": json::value(&spellings),
        "keep": keep,
    });
    let lists = &["/changes"];
    if apply && !changes.is_empty() {
        // A wrong key of `--fields` ends the command before the change, not after it.
        lists::check(&answer, lists, ctx.call)?;
        api.apply_fix(&library.id, &changes)?;
    }
    Ok(Output::List(answer, lists))
}

pub(crate) fn ignore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let api = ctx.api()?;
    let ignored = !ctx.flag("--undo");
    let mut done = Vec::new();
    for text in ctx.args_from(0) {
        let (check, Some(book)) = parse_finding(text, false)? else {
            continue;
        };
        api.ignore_finding(&library.id, book, check, ignored)?;
        done.push(finding_id(check, book));
    }
    Ok(Output::Json(
        json!({ "findings": done, "ignored": ignored }),
    ))
}

pub(crate) fn library_check(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let read = ctx.api()?.check_library_files(&library.id)?;
    Ok(Output::Json(
        json!({ "library": library.id, "files_read": read }),
    ))
}

pub(crate) fn library_compact(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let job = ctx.api()?.start_compact(&library.id)?;
    ctx.job_result(job)
}

pub(crate) fn library_order(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let libraries = api.libraries()?;
    let mut order: Vec<LibraryId> = Vec::new();
    for wanted in ctx.args_from(0) {
        let id = crate::books::find_library(&libraries, wanted)?.id;
        if !order.contains(&id) {
            order.push(id);
        }
    }
    api.set_library_order(&order)?;
    let now: Vec<Value> = api.libraries()?.iter().map(json::library).collect();
    Ok(Output::List(Value::Array(now), &[""]))
}

pub(crate) fn duplicates(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let health = ctx.api()?.library_health(&library.id)?;
    Ok(Output::List(
        json!({
            "count": health.duplicate_count,
            "groups": health.duplicates.iter().map(group).collect::<Vec<_>>(),
        }),
        &["/groups"],
    ))
}

/// The files of `--file FORMAT=ID`: for a format that more than one book has, the book whose
/// file the kept book keeps.
fn chosen_files(ctx: &Ctx<'_>) -> CliResult<Vec<(Format, BookId)>> {
    ctx.values("--file")
        .into_iter()
        .map(|text| {
            let (format, book) = text.split_once('=').ok_or_else(|| {
                CliError::usage(format!(
                    "--file {text}: give FORMAT=ID, for example epub=42"
                ))
            })?;
            let format = Format::ALL
                .into_iter()
                .find(|f| f.extension() == format.trim().to_lowercase())
                .ok_or_else(|| {
                    let all: Vec<&str> = Format::ALL.iter().map(|f| f.extension()).collect();
                    CliError::usage(format!("no format {format}: {}", all.join(", ")))
                })?;
            Ok((format, crate::commands::book_id(book.trim())?))
        })
        .collect()
}

/// The plan of a merge of `others` into `keep`, and the merge itself with `--apply`.
fn merge(ctx: &Ctx<'_>, keep: BookId, others: Vec<BookId>) -> CliResult<Output> {
    if others.is_empty() || others.contains(&keep) && others.len() == 1 {
        return Err(CliError::usage(
            "a merge needs another book than the kept book",
        ));
    }
    let others: Vec<BookId> = others.into_iter().filter(|b| *b != keep).collect();
    let library = ctx.library()?;
    let api = ctx.api()?;
    let plan = api.merge_plan(&library.id, keep, &others)?;
    let files = chosen_files(ctx)?;
    for (format, book) in &files {
        let mut has = plan.formats.iter().filter(|f| f.format == *format);
        if !has.any(|f| f.files.iter().any(|file| file.book == *book)) {
            return Err(CliError::usage(format!(
                "--file {}={}: the merge has no {format} file of the book {}",
                format.extension(),
                book.0,
                book.0
            )));
        }
    }
    let apply = ctx.flag("--apply");
    if apply {
        let merge = BookMerge {
            keep,
            others: others.clone(),
            files,
        };
        api.merge_duplicates(&library.id, &merge)?;
    }
    Ok(Output::Json(json!({
        "applied": apply,
        "keep": keep.0,
        "removed": others.iter().map(|b| b.0).collect::<Vec<_>>(),
        "plan": json::value(&plan),
    })))
}

/// `book merge` is the duplicate merge of the window (`BookMerge`), not the omnibus merge
/// (`merge_books`). `--file FORMAT=ID` chooses the file of a format.
pub(crate) fn book_merge(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let keep = ctx.book(0)?;
    let others = ctx.books_from(1)?;
    merge(ctx, keep, others)
}

/// The books of the one group of `found`, the groups that have the book `wanted`
/// (`duplicate_groups`). A book of more than one group does not say which group the user means,
/// and a merge removes books: a usage error that names the command of each group.
fn group_of(mut found: Vec<Vec<BookId>>, wanted: BookId) -> CliResult<Vec<BookId>> {
    // The answer can come from another computer: a group without the book is no answer.
    found.retain(|books| books.contains(&wanted));
    if found.len() > 1 {
        let commands: Vec<String> = found
            .iter()
            .map(|books| {
                let ids: Vec<String> = books.iter().map(|b| b.0.to_string()).collect();
                format!("`{PROGRAM} book merge {}`", ids.join(" "))
            })
            .collect();
        return Err(CliError::usage(format!(
            "the book {} is in {} groups of duplicates. Merge the books of one group, the book to keep first: {}",
            wanted.0,
            found.len(),
            commands.join(" or ")
        )));
    }
    found.pop().ok_or_else(|| {
        CliError::not_found(format!(
            "no group of duplicates has the book {}. `{PROGRAM} duplicates` lists them.",
            wanted.0
        ))
    })
}

pub(crate) fn duplicates_merge(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let wanted = ctx.book(0)?;
    let groups = ctx.api()?.duplicate_groups(&library.id, wanted)?;
    let books = group_of(groups, wanted)?;
    let keep = match ctx.book_option("--keep")? {
        Some(keep) if books.contains(&keep) => keep,
        Some(keep) => {
            return Err(CliError::usage(format!(
                "the book {} is not in the group",
                keep.0
            )));
        }
        None => books[0],
    };
    merge(ctx, keep, books)
}

fn not_duplicates(ctx: &Ctx<'_>, set: bool) -> CliResult<Output> {
    let library = ctx.library()?;
    let books = ctx.books_from(0)?;
    if books.len() < 2 {
        return Err(CliError::usage("give two books or more"));
    }
    let api = ctx.api()?;
    if set {
        api.set_not_duplicates(&library.id, &books)?;
    } else {
        api.undo_not_duplicates(&library.id, &books)?;
    }
    Ok(Output::Json(json!({
        "books": books.iter().map(|b| b.0).collect::<Vec<_>>(),
        "not_duplicates": set,
    })))
}

/// `duplicates ignore` needs two books or more. Fewer books are a usage error.
pub(crate) fn duplicates_ignore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    not_duplicates(ctx, true)
}

/// `duplicates unignore` needs two books or more. Fewer books are a usage error.
pub(crate) fn duplicates_unignore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    not_duplicates(ctx, false)
}
