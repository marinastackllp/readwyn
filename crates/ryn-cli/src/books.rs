//! The commands of the libraries, the books, their details, and the shelves.

use std::collections::BTreeMap;
use std::path::{Component, PathBuf};

use ryn_api::details::stored_description;
use ryn_api::health::{AddAction, AddChoice};
use ryn_api::{
    AddReport, BookEdit, BookId, BookKind, BookQuery, BooksEdit, Filter, LibraryId, LibraryInfo,
    NamesChange, ReadingPosition, ReadingStatus, SeriesRef, SortKey, StatusFilter,
};
use serde_json::{Value, json};

use crate::commands::Ctx;
use crate::{CliError, CliResult, Output, json};

/// The library named `wanted`: its ID, else its name without regard to case.
pub(crate) fn find_library(libraries: &[LibraryInfo], wanted: &str) -> CliResult<LibraryInfo> {
    let by_id = libraries.iter().find(|l| l.id.0 == wanted);
    let by_name = || {
        libraries
            .iter()
            .find(|l| l.name.trim().to_lowercase() == wanted.trim().to_lowercase())
    };
    by_id.or_else(by_name).cloned().ok_or_else(|| {
        let names: Vec<&str> = libraries.iter().map(|l| l.name.as_str()).collect();
        CliError::not_found(format!(
            "no library {wanted}. The libraries: {}",
            names.join(", ")
        ))
    })
}

pub(crate) fn libraries(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let mut list = Vec::new();
    for library in api.libraries()? {
        let books = api.library_stats(&library.id).map(|s| s.books).ok();
        let mut value = json::library(&library);
        value["books"] = json!(books);
        list.push(value);
    }
    Ok(Output::List(Value::Array(list), &[""]))
}

pub(crate) fn library_create(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let made = ctx.api()?.create_library(ctx.arg(0))?;
    Ok(Output::Json(json::library(&made)))
}

pub(crate) fn library_rename(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = find_library(&api.libraries()?, ctx.arg(0))?;
    let renamed = api.rename_library(&library.id, ctx.arg(1))?;
    Ok(Output::Json(json::library(&renamed)))
}

pub(crate) fn library_delete(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = find_library(&api.libraries()?, ctx.arg(0))?;
    ctx.require_yes("deletion")?;
    api.delete_library(&library.id)?;
    Ok(Output::Json(json!({ "deleted": library.id })))
}

fn parse_status(text: &str) -> CliResult<Option<ReadingStatus>> {
    if text == "none" {
        return Ok(None);
    }
    ReadingStatus::ALL
        .into_iter()
        .find(|s| s.as_str() == text)
        .map(Some)
        .ok_or_else(|| {
            let all: Vec<&str> = ReadingStatus::ALL.iter().map(|s| s.as_str()).collect();
            CliError::usage(format!("no status {text}: {}, or none", all.join(", ")))
        })
}

fn sort_key(text: &str) -> CliResult<SortKey> {
    Ok(match text {
        "added" | "date-added" => SortKey::DateAdded,
        "title" => SortKey::Title,
        "author" => SortKey::Author,
        "rating" => SortKey::Rating,
        "last-read" => SortKey::LastRead,
        "recent" => SortKey::Recent,
        "progress" => SortKey::PercentRead,
        _ => {
            return Err(CliError::usage(format!(
                "no sort {text}: recent, added, title, author, rating, last-read, or progress"
            )));
        }
    })
}

/// `books`. `total` counts the books before `--limit` and `--offset`.
pub(crate) fn books(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = ctx.library()?;
    let mut filter = Filter {
        text: ctx.value("--search").map(str::to_owned),
        series: ctx.value("--series").map(str::to_owned),
        language: ctx.value("--language").map(str::to_owned),
        genre: ctx.value("--genre").map(str::to_owned),
        highlighted: ctx.flag("--highlighted"),
        shelves: ctx
            .values("--shelf")
            .into_iter()
            .map(str::to_owned)
            .collect(),
        authors: ctx
            .values("--author")
            .into_iter()
            .map(str::to_owned)
            .collect(),
        tags: ctx.values("--tag").into_iter().map(str::to_owned).collect(),
        smart_shelves: ctx
            .values("--smart-shelf")
            .into_iter()
            .map(|name| crate::smart::find(ctx, &library.id, name).map(|s| s.id))
            .collect::<CliResult<_>>()?,
        ..Filter::default()
    };
    if let Some(status) = ctx.value("--status") {
        filter.status = Some(match parse_status(status)? {
            Some(status) => StatusFilter::Is(status),
            None => StatusFilter::NoStatus,
        });
    }
    if let Some(kind) = ctx.value("--kind") {
        filter.kind = Some(
            BookKind::from_value(kind)
                .ok_or_else(|| CliError::usage(format!("no kind {kind}: ebook or comic")))?,
        );
    }
    let sort = ctx
        .value("--sort")
        .map_or(Ok(SortKey::DateAdded), sort_key)?;
    let descending = if ctx.flag("--asc") {
        false
    } else if ctx.flag("--desc") {
        true
    } else {
        sort.starts_descending()
    };
    let query = BookQuery {
        filter,
        sort,
        descending,
        group_series: false,
    };
    let rows = api.list_books(&library.id, &query)?;
    let total = rows.len();
    let offset = ctx.number::<usize>("--offset")?.unwrap_or(0);
    let limit = ctx.number::<usize>("--limit")?.unwrap_or(usize::MAX);
    let books: Vec<Value> = rows
        .iter()
        .skip(offset)
        .take(limit)
        .map(json::row)
        .collect();
    Ok(Output::List(
        json!({
            "library": { "id": library.id, "name": library.name },
            "total": total,
            "books": books,
        }),
        &["/books"],
    ))
}

/// `book show`. `time_left` is the reading time left from the stored position:
/// `chapter_seconds`, `book_seconds`, and `words_per_minute`. It is `null` if the book has
/// no stored position or if the backend cannot estimate it.
pub(crate) fn show(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let api = ctx.api()?;
    let book = ctx.book(0)?;
    let detail = api.book(&library.id, book)?;
    let mut answer = json::detail(&detail);
    // The time left from the stored position. A book without a position, or a book whose
    // time the backend cannot estimate, has none: the details do not fail for it.
    let time_left = api
        .open_position(&library.id, book)
        .ok()
        .flatten()
        .and_then(|position| api.reading_time_left(&library.id, book, &position).ok());
    answer["time_left"] = time_left.map_or(Value::Null, |left| {
        json!({
            "chapter_seconds": left.chapter_seconds,
            "book_seconds": left.book_seconds,
            "words_per_minute": left.words_per_minute,
        })
    });
    Ok(Output::Json(answer))
}

/// A file of the command line as an absolute path: the server may run in another folder. It
/// has no `..`: the match with an allowed folder compares the parts of the paths.
pub(crate) fn absolute(file: &str) -> PathBuf {
    let path = std::path::absolute(file).unwrap_or_else(|_| PathBuf::from(file));
    let parts: Vec<Component> = path.components().collect();
    let Some(last) = parts.iter().rposition(|p| *p == Component::ParentDir) else {
        return path;
    };
    let (folders, rest) = parts.split_at(last + 1);
    // `link/..` is the parent of the target of the link, so the system resolves it first.
    let mut path = folders
        .iter()
        .collect::<PathBuf>()
        .canonicalize()
        .unwrap_or_else(|_| {
            folders.iter().fold(PathBuf::new(), |mut path, part| {
                if *part == Component::ParentDir {
                    path.pop();
                } else {
                    path.push(part);
                }
                path
            })
        });
    path.extend(rest);
    path
}

pub(crate) fn add_action(text: &str) -> CliResult<MatchAction> {
    Ok(match text {
        "add-to" => |m| {
            if m.can_add_to {
                AddAction::AddTo { book: m.book.id }
            } else {
                AddAction::Skip
            }
        },
        "new" => |_| AddAction::NewBook,
        "skip" => |_| AddAction::Skip,
        _ => {
            return Err(CliError::usage(format!(
                "no action {text}: add-to, new, or skip"
            )));
        }
    })
}

/// `book add`. A path is made absolute ([`absolute`]). `add-to` of `--if-matched` skips a
/// file whose book has its format (`can_add_to`). A skipped file stays in `review`
/// ([`decide`]).
pub(crate) fn add(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = ctx.library()?;
    let action = ctx.value("--if-matched").map(add_action).transpose()?;
    let files: Vec<PathBuf> = ctx.args_from(0).iter().map(|f| absolute(f)).collect();
    // In the App Sandbox, a file in a folder that the user did not allow fails with a
    // message that names the folder.
    let (files, refused) = crate::user_files::readable(files);
    let mut report = if files.is_empty() {
        AddReport::default()
    } else {
        api.add_books(&library.id, &files)?
    };
    report.failed.extend(refused);
    decide(api, &library.id, &mut report, action)?;
    Ok(Output::Json(add_report(&report)))
}

/// What to do with a file that looks like a book of the library.
pub(crate) type MatchAction = fn(&ryn_api::health::AddMatch) -> AddAction;

/// Does the action of `--if-matched` with each file that waits in the review of `report`. A
/// skipped file stays in the review: the answer names each file that did not come in, and
/// the book that it matched.
pub(crate) fn decide(
    api: &dyn ryn_api::Backend,
    library: &ryn_api::LibraryId,
    report: &mut AddReport,
    action: Option<MatchAction>,
) -> CliResult<()> {
    let Some(action) = action else {
        return Ok(());
    };
    let choices: Vec<AddChoice> = report
        .review
        .iter()
        .map(|m| AddChoice {
            path: m.path.clone(),
            action: action(m),
        })
        .filter(|choice| choice.action != AddAction::Skip)
        .collect();
    if !choices.is_empty() {
        let reviewed = api.add_reviewed(library, &choices)?;
        report.review.retain(|m| action(m) == AddAction::Skip);
        report.append(reviewed);
    }
    Ok(())
}

pub(crate) fn add_report(report: &AddReport) -> Value {
    let pairs = |list: &[(PathBuf, ryn_api::BookId)]| -> Vec<Value> {
        list.iter()
            .map(|(file, book)| json!({ "file": file, "book": book.0 }))
            .collect()
    };
    json!({
        "added": report.added.iter().map(|b| b.0).collect::<Vec<_>>(),
        "duplicates": pairs(&report.duplicates),
        "added_to": pairs(&report.added_to),
        "failed": report.failed.iter()
            .map(|(file, error)| json!({ "file": file, "error": error }))
            .collect::<Vec<_>>(),
        "skipped": report.skipped.iter()
            .map(|(file, reason)| json!({ "file": file, "reason": json::value(reason) }))
            .collect::<Vec<_>>(),
        "review": report.review.iter().map(|m| json!({
            "file": m.path,
            "title": m.title,
            "authors": m.authors,
            "format": m.format,
            "matches": json::row(&m.book),
            "can_add_to": m.can_add_to,
        })).collect::<Vec<_>>(),
    })
}

pub(crate) fn remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let books = ctx.books_from(0)?;
    ctx.require_yes("removal")?;
    ctx.api()?.remove_books(&library.id, &books)?;
    Ok(Output::Json(
        json!({ "removed": books.iter().map(|b| b.0).collect::<Vec<_>>() }),
    ))
}

/// Empty text of an option that removes a value.
fn text_or_none(text: &str) -> Option<String> {
    let trimmed = text.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}

/// The names of `--NAME`, `--add-NAME`, and `--remove-NAME` as one change of the names
/// of each book: replace, add, or remove (`NamesChange`).
fn names_change(ctx: &Ctx<'_>, name: &str) -> CliResult<Option<NamesChange>> {
    let owned = |option: &str| -> Vec<String> {
        ctx.values(option).into_iter().map(str::to_owned).collect()
    };
    let replace = owned(&format!("--{name}"));
    let add = owned(&format!("--add-{name}"));
    let remove = owned(&format!("--remove-{name}"));
    let given = [!replace.is_empty(), !add.is_empty(), !remove.is_empty()];
    if given.iter().filter(|g| **g).count() > 1 {
        return Err(CliError::usage(format!(
            "give one of --{name}, --add-{name}, and --remove-{name}"
        )));
    }
    Ok(if !replace.is_empty() {
        Some(NamesChange::Replace(replace))
    } else if !add.is_empty() {
        Some(NamesChange::Add(add))
    } else if !remove.is_empty() {
        Some(NamesChange::Remove(remove))
    } else {
        None
    })
}

/// The options of `book edit` that change one book only.
const ONE_BOOK_OPTIONS: [&str; 4] = ["--title", "--description", "--identifier", "--pages"];

/// `book edit`. `--series-index` without `--series` keeps the series of the book, and
/// `--series` without `--series-index` keeps its number. Empty text removes a value. With
/// many books, `--series-index` numbers the books in order from the number ("Number in
/// order"). `--add-tag`, `--remove-tag`, `--add-author`, `--remove-author`, `--add-genre`,
/// and `--remove-genre` change the list of each book (`NamesChange`); with `--tag`,
/// `--author`, or `--genre` of the same list they are a usage error. An edit without a
/// change is a usage error.
pub(crate) fn edit(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let books = ctx.books_from(0)?;
    if let [book] = books[..] {
        return edit_one(ctx, book);
    }
    if let Some(option) = ONE_BOOK_OPTIONS.iter().find(|o| ctx.has(o)) {
        return Err(CliError::usage(format!(
            "{option} changes one book: give one book ID"
        )));
    }
    let api = ctx.api()?;
    let library = ctx.library()?;
    let mut edit = BooksEdit {
        authors: names_change(ctx, "author")?,
        genres: names_change(ctx, "genre")?,
        tags: names_change(ctx, "tag")?,
        publisher: ctx.value("--publisher").map(text_or_none),
        language: ctx.value("--language").map(text_or_none),
        ..BooksEdit::default()
    };
    if ctx.flag("--no-tags") {
        edit.tags = Some(NamesChange::Replace(Vec::new()));
    }
    if let Some(date) = ctx.value("--published") {
        edit.pubdate = Some(ryn_api::details::parse_pubdate(date).map_err(CliError::usage)?);
    }
    if ctx.flag("--no-series") {
        edit.series = Some(None);
    } else {
        if let Some(name) = ctx.value("--series") {
            edit.series = Some(Some(name.to_owned()));
        }
        // With many books, the number is the number of the first book: each next book
        // gets the next number ("Number in order").
        edit.number_from = ctx.number::<f64>("--series-index")?;
    }
    if edit.is_empty() {
        return Err(CliError::usage(
            "nothing to change: give an option, for example --tag",
        ));
    }
    let report = api.edit_books(&library.id, &books, &edit)?;
    Ok(Output::Json(json!({
        "books": books.iter().map(|b| b.0).collect::<Vec<_>>(),
        "books_changed": report.books_changed,
        "records": report.records,
    })))
}

/// `book edit` of one book. The values that replace the stored ones go in one `BookEdit`
/// (`edit_details`). A change that keeps a part of the stored value goes through
/// `edit_books`: the backend reads the book and writes the change under one lock of the
/// library, so a change that another command or the app makes at the same time stays. Each
/// such change is a call of its own, because the answer of `edit_books` counts the changed
/// fields and does not name them.
fn edit_one(ctx: &Ctx<'_>, book: BookId) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = ctx.library()?;
    let mut edit = BookEdit {
        title: ctx.value("--title").map(str::to_owned),
        publisher: ctx.value("--publisher").map(text_or_none),
        description: ctx
            .value("--description")
            .map(|text| text_or_none(text).as_deref().map(stored_description)),
        language: ctx.value("--language").map(text_or_none),
        ..BookEdit::default()
    };
    // Each change that keeps a part of the stored value, with the name of its field.
    let mut partial: Vec<(&str, BooksEdit)> = Vec::new();
    for (field, name) in [("authors", "author"), ("genres", "genre"), ("tags", "tag")] {
        let Some(change) = names_change(ctx, name)? else {
            continue;
        };
        if let NamesChange::Replace(names) = change {
            match field {
                "authors" => edit.authors = Some(names),
                "genres" => edit.genres = Some(names),
                _ => edit.tags = Some(names),
            }
            continue;
        }
        let mut part = BooksEdit::default();
        match field {
            "authors" => part.authors = Some(change),
            "genres" => part.genres = Some(change),
            _ => part.tags = Some(change),
        }
        partial.push((field, part));
    }
    if ctx.flag("--no-tags") {
        edit.tags = Some(Vec::new());
        // It wins over an add and a remove, as in an edit of many books.
        partial.retain(|(field, _)| *field != "tags");
    }
    if let Some(date) = ctx.value("--published") {
        edit.pubdate = Some(ryn_api::details::parse_pubdate(date).map_err(CliError::usage)?);
    }
    if let Some(pages) = ctx.number::<u32>("--pages")? {
        edit.page_count = Some((pages > 0).then_some(pages));
    }
    if ctx.flag("--no-series") {
        edit.series = Some(None);
    } else {
        let name = ctx.value("--series").map(str::to_owned);
        match (name, ctx.number::<f64>("--series-index")?) {
            (Some(name), Some(index)) => edit.series = Some(Some(SeriesRef { name, index })),
            // The name or the number alone keeps the other one.
            (Some(name), None) => partial.push((
                "series",
                BooksEdit {
                    series: Some(Some(name)),
                    ..BooksEdit::default()
                },
            )),
            (None, Some(index)) => {
                if api.book(&library.id, book)?.row.series.is_none() {
                    return Err(CliError::usage("the book has no series: give --series"));
                }
                partial.push((
                    "series",
                    BooksEdit {
                        number_from: Some(index),
                        ..BooksEdit::default()
                    },
                ));
            }
            (None, None) => {}
        }
    }
    let mut identifiers = BTreeMap::new();
    for pair in ctx.values("--identifier") {
        let (scheme, value) = pair
            .split_once('=')
            .ok_or_else(|| CliError::usage(format!("--identifier {pair}: give SCHEME=VALUE")))?;
        identifiers.insert(scheme.trim().to_lowercase(), text_or_none(value));
    }
    edit.identifiers = identifiers;
    if edit.is_empty() && partial.is_empty() {
        return Err(CliError::usage(
            "nothing to change: give an option, for example --title",
        ));
    }
    // First the edit that can be refused, for example an empty title: then nothing changes.
    let mut changed = if edit.is_empty() {
        Vec::new()
    } else {
        api.edit_details(&library.id, book, &edit)?.changed_fields
    };
    for (field, change) in &partial {
        if api.edit_books(&library.id, &[book], change)?.records > 0 {
            changed.push((*field).to_owned());
        }
    }
    Ok(Output::Json(json!({ "book": book.0, "changed": changed })))
}

/// The books and the value of `book status ID... [VALUE]`: the last argument is the value
/// if it is no book ID and no `-`.
fn books_and_value<'a>(ctx: &'a Ctx<'_>) -> CliResult<(Vec<BookId>, Option<&'a str>)> {
    let args = ctx.args_from(0);
    match args.split_last() {
        Some((last, rest)) if last != "-" && last.parse::<u64>().is_err() => {
            if rest.is_empty() {
                // `book status read`: the book is missing, and `read` is no book ID.
                crate::commands::book_id(last)?;
            }
            Ok((ctx.books_in(rest)?, Some(last.as_str())))
        }
        _ => Ok((ctx.books_in(args)?, None)),
    }
}

/// The books and the value of `book rate ID... STARS`: the last argument is the value.
fn books_then_value<'a>(ctx: &'a Ctx<'_>) -> CliResult<(Vec<BookId>, &'a str)> {
    let args = ctx.args_from(0);
    let Some((last, rest)) = args.split_last() else {
        return Err(CliError::usage("give the book IDs and the value"));
    };
    Ok((ctx.books_in(rest)?, last.as_str()))
}

/// The answer of a change of one book, or a list of the answers for many books. With many
/// books, a command that changes them prints a list: one answer for each book, in the form
/// of the answer for one book. With one book, it prints that answer alone.
fn one_or_many(answers: Vec<Value>) -> Output {
    match <[Value; 1]>::try_from(answers) {
        Ok([one]) => Output::Json(one),
        Err(many) => Output::List(Value::Array(many), &[""]),
    }
}

/// `book status`. Without STATUS, it prints the status. The last argument is STATUS if it
/// is no book ID and no `-` ([`books_and_value`]).
pub(crate) fn status(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = ctx.library()?;
    let (books, value) = books_and_value(ctx)?;
    if let Some(text) = value {
        let status = parse_status(text)?;
        match books[..] {
            [book] => api.set_status(&library.id, book, status)?,
            _ => api.set_books_status(&library.id, &books, status)?,
        }
    }
    let mut answers = Vec::new();
    for book in books {
        let row = api.book(&library.id, book)?.row;
        answers.push(json!({ "book": book.0, "status": json::status(row.status) }));
    }
    Ok(one_or_many(answers))
}

/// `book rate`. `none` or `0` removes the rating. The last argument is STARS.
pub(crate) fn rate(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let (books, text) = books_then_value(ctx)?;
    let rating = if text == "none" || text == "0" {
        None
    } else {
        let stars: f64 = text
            .parse()
            .map_err(|_| CliError::usage(format!("{text} is not a number of stars")))?;
        Some(ryn_api::rating::from_stars(stars).ok_or_else(|| {
            CliError::usage("a rating is 0.25 to 5 stars in quarter stars, or none")
        })?)
    };
    let api = ctx.api()?;
    let mut answers = Vec::new();
    for book in books {
        api.set_rating(&library.id, book, rating)?;
        answers.push(json!({ "book": book.0, "stars": json::stars(rating) }));
    }
    Ok(one_or_many(answers))
}

/// `book review`. `--spoilers` and `--no-spoilers` mark the review, with a text or alone.
pub(crate) fn review(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let spoilers = match (ctx.flag("--spoilers"), ctx.flag("--no-spoilers")) {
        (true, true) => {
            return Err(CliError::usage(
                "give --spoilers or --no-spoilers, not both",
            ));
        }
        (true, false) => Some(true),
        (false, true) => Some(false),
        (false, false) => None,
    };
    let review = match (ctx.flag("--clear"), ctx.opt_arg(1)) {
        (true, None) => Some(None),
        (false, Some("-")) => Some(text_or_none(&ctx.input()?)),
        (false, Some(text)) => Some(text_or_none(text)),
        (false, None) if spoilers.is_some() => None,
        _ => {
            return Err(CliError::usage(
                "give the review TEXT, -, --clear, --spoilers, or --no-spoilers",
            ));
        }
    };
    let api = ctx.api()?;
    let mut answer = json!({ "book": book.0 });
    if let Some(review) = review {
        api.set_review(&library.id, book, review.clone())?;
        answer["review"] = json!(review);
    }
    if let Some(spoilers) = spoilers {
        api.set_review_spoilers(&library.id, book, spoilers)?;
        answer["spoilers"] = json!(spoilers);
    }
    Ok(Output::Json(answer))
}

/// `book progress`. The last argument is PERCENT. With `--chapter N`, the position goes to
/// the start of chapter N (offset 0), and the progress follows the position, as in the
/// reader ([`progress_to_chapter`]).
pub(crate) fn progress(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    if let Some(chapter) = ctx.number::<usize>("--chapter")? {
        return progress_to_chapter(ctx, &library.id, chapter);
    }
    let (books, text) = books_then_value(ctx)?;
    let percent: f32 = text
        .trim_end_matches('%')
        .parse()
        .ok()
        .filter(|p| (0.0..=100.0).contains(p))
        .ok_or_else(|| CliError::usage(format!("{text} is not a percent from 0 to 100")))?;
    let api = ctx.api()?;
    let mut answers = Vec::new();
    for book in books {
        api.record_progress(&library.id, book, percent)?;
        answers.push(json!({ "book": book.0, "progress": percent }));
    }
    Ok(one_or_many(answers))
}

/// `book progress ID... --chapter N`: the reading position of each book goes to the start
/// of chapter N, as `book toc` numbers the chapters. The progress follows the position.
fn progress_to_chapter(ctx: &Ctx<'_>, library: &LibraryId, chapter: usize) -> CliResult<Output> {
    let books = ctx.books_from(0)?;
    let api = ctx.api()?;
    let mut answers = Vec::new();
    for book in books {
        let path = crate::reading::chapter_path(api, library, book, chapter)?;
        let position = ReadingPosition {
            chapter: path.clone(),
            offset: 0,
        };
        api.set_reading_position(library, book, &position)?;
        let progress = api.book(library, book)?.row.percent_read;
        answers.push(json!({
            "book": book.0,
            "chapter": chapter,
            "chapter_path": path,
            "progress": progress,
        }));
    }
    Ok(one_or_many(answers))
}

pub(crate) fn file(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let path = ctx.api()?.book_file(&library.id, book)?;
    Ok(Output::Json(json!({ "book": book.0, "path": path })))
}

pub(crate) fn cover(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    if ctx.flag("--taller") {
        return crate::details::taller_cover(ctx);
    }
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let row = ctx.api()?.book(&library.id, book)?.row;
    match row.cover_path {
        Some(path) => Ok(Output::Json(json!({ "book": book.0, "path": path }))),
        None => Err(CliError::not_found("the book has no cover")),
    }
}

pub(crate) fn fetch_details(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let report = ctx.api()?.fetch_metadata(&library.id, book)?;
    Ok(Output::Json(json!({
        "book": book.0,
        "sources": report.sources_used,
        "changed": report.changed_fields,
    })))
}

pub(crate) fn count_words(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let report = ctx.api()?.count_words(&library.id, book)?;
    Ok(Output::Json(
        json!({ "book": book.0, "words": report.words, "pages": report.pages }),
    ))
}

pub(crate) fn shelves(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let facets = ctx.api()?.facets(&library.id)?;
    Ok(Output::List(
        json!({
            "shelves": facets.shelves.iter()
                .map(|s| json!({ "name": s.value, "books": s.count }))
                .collect::<Vec<_>>(),
            "smart_shelves": facets.smart_shelves.iter()
                .map(|s| json!({ "id": s.id, "name": s.name, "books": s.count }))
                .collect::<Vec<_>>(),
        }),
        &["/shelves", "/smart_shelves"],
    ))
}

fn put_on_shelf(ctx: &mut Ctx<'_>, on: bool) -> CliResult<Output> {
    let library = ctx.library()?;
    let shelf = ctx.arg(0).to_owned();
    let books = ctx.books_from(1)?;
    ctx.api()?
        .set_books_shelf(&library.id, &books, &shelf, on)?;
    Ok(Output::Json(json!({
        "shelf": shelf,
        "books": books.iter().map(|b| b.0).collect::<Vec<_>>(),
        "on": on,
    })))
}

pub(crate) fn shelf_add(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    put_on_shelf(ctx, true)
}

pub(crate) fn shelf_remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    put_on_shelf(ctx, false)
}

/// Not found if the library has no shelf by hand `wanted`, exactly as it is written: a shelf
/// is there only while a book is on it. The backend takes an unknown name as a shelf without
/// a book, so a command that names a shelf to change checks it first.
fn check_shelf(ctx: &Ctx<'_>, library: &LibraryId, wanted: &str) -> CliResult<()> {
    let shelves = ctx.api()?.facets(library)?.shelves;
    if shelves.iter().any(|shelf| shelf.value == wanted) {
        return Ok(());
    }
    let names: Vec<&str> = shelves.iter().map(|shelf| shelf.value.as_str()).collect();
    Err(CliError::not_found(if names.is_empty() {
        format!("no shelf {wanted}: the library has no shelf")
    } else {
        format!("no shelf {wanted}. The shelves: {}", names.join(", "))
    }))
}

pub(crate) fn shelf_rename(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    check_shelf(ctx, &library.id, ctx.arg(0))?;
    ctx.api()?
        .rename_shelf(&library.id, ctx.arg(0), ctx.arg(1))?;
    Ok(Output::Json(
        json!({ "shelf": ctx.arg(1), "was": ctx.arg(0) }),
    ))
}

pub(crate) fn shelf_delete(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    check_shelf(ctx, &library.id, ctx.arg(0))?;
    ctx.require_yes("deletion")?;
    ctx.api()?.remove_shelf(&library.id, ctx.arg(0))?;
    Ok(Output::Json(json!({ "deleted": ctx.arg(0) })))
}

pub(crate) fn facets(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let facets = ctx.api()?.facets(&library.id)?;
    let values = |list: &[ryn_api::FacetValue]| -> Value {
        list.iter()
            .map(|v| json!({ "value": v.value, "books": v.count }))
            .collect()
    };
    let all = json!({
        "total": facets.total,
        "statuses": facets.statuses.iter()
            .map(|(s, n)| json!({ "value": s.as_str(), "books": n }))
            .collect::<Vec<_>>(),
        "shelves": values(&facets.shelves),
        "authors": values(&facets.authors),
        "series": values(&facets.series),
        "languages": values(&facets.languages),
        "kinds": facets.kinds.iter()
            .map(|(k, n)| json!({ "value": k.value(), "books": n }))
            .collect::<Vec<_>>(),
        "genres": values(&facets.genres),
        "tags": values(&facets.tags),
    });
    match ctx.opt_arg(0) {
        None => Ok(Output::Json(all)),
        Some(kind) => all.get(kind).cloned().map(Output::Json).ok_or_else(|| {
            CliError::usage(format!(
                "no facets {kind}: statuses, shelves, authors, series, languages, kinds, genres, or tags"
            ))
        }),
    }
}

/// `series`. A series without a book is not found.
pub(crate) fn series(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let page = ctx.api()?.series_page(&library.id, ctx.arg(0))?;
    if page.books == 0 {
        return Err(CliError::not_found(format!("no series {}", ctx.arg(0))));
    }
    Ok(Output::List(json::value(&page), &["/places"]))
}
