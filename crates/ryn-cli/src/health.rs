use ryn_api::health::{BookMerge, Check, DuplicateGroup, Finding, FixChange, FixRequest};
use ryn_api::{BookId, Format, LibraryId};
use serde_json::{Value, json};

use crate::commands::{Ctx, choice};
use crate::{CliError, CliResult, Output, PROGRAM, json, lists};

fn finding_id(check: Check, book: BookId) -> String {
    format!("{}:{}", check_name(check), book.0)
}

fn check_name(check: Check) -> String {
    json::value(&check).as_str().unwrap_or_default().to_owned()
}

fn check_of(text: &str) -> CliResult<Check> {
    choice(text, &Check::ALL, "check")
}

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

/// With every key, `--fields authors` is no unknown key if each change is about a title.
fn change(change: &FixChange) -> Value {
    let mut value = json::value(change);
    value["authors"] = json!(change.authors);
    value["series"] = json::value(&change.series);
    value
}

pub(crate) fn fix(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let api = ctx.api()?;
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
    let progress = ctx.book_option("--progress")?;
    let offered = plan.progress.iter().flat_map(|choice| &choice.books);
    let offered: Vec<BookId> = offered.map(|of| of.book).collect();
    if let Some(book) = progress
        && !offered.contains(&book)
    {
        return Err(CliError::usage(format!(
            "--progress {}: the merge has no choice of the progress of this book",
            book.0
        )));
    }
    let apply = ctx.flag("--apply");
    if apply && progress.is_none() && !offered.is_empty() {
        let ids: Vec<String> = offered.iter().map(|book| book.0.to_string()).collect();
        return Err(CliError::usage(format!(
            "the kept book is at 0 %, and another book is further. Name the book whose progress stays with --progress: {}",
            ids.join(" or ")
        )));
    }
    if apply {
        let merge = BookMerge {
            keep,
            others: others.clone(),
            files,
            progress,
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

pub(crate) fn book_merge(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let keep = ctx.book(0)?;
    let others = ctx.books_from(1)?;
    merge(ctx, keep, others)
}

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

pub(crate) fn duplicates_ignore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    not_duplicates(ctx, true)
}

pub(crate) fn duplicates_unignore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    not_duplicates(ctx, false)
}
