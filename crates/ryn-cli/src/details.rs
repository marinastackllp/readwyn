//! The commands of the details and the covers from the metadata sources: the fetch runs as
//! jobs, the review of what they found, and its use.
//!
//! - `details fetch` and `covers find` start the jobs of "Fetch missing details" and "Find
//!   better covers". They store nothing. `details found JOB` and `covers found JOB` give
//!   the review, and `details apply JOB` and `covers apply JOB` store it, as the review
//!   sheets do.
//! - An image goes to a file, not into the JSON: `covers found` gives the files of the
//!   cache of the server, and `book lookup --cover-out FILE` writes the found cover.

use ryn_api::health::{DetailField, FieldPick};
use ryn_api::{BookEdit, CoverImage, FetchQuery};
use serde_json::{Value, json};

use crate::commands::{Ctx, choice};
use crate::other::job_id;
use crate::{CliError, CliResult, Output, json};

pub(crate) fn fetch(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let books = ctx.books_from(0)?;
    let job = ctx.api()?.start_fetch_details(&library.id, &books)?;
    ctx.job_result(job)
}

/// `details found`. The fields of a change are fields that the book has no value in, so a
/// change has no current value.
pub(crate) fn found(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = ctx.api()?.found_details(job_id(ctx.arg(0))?)?;
    Ok(Output::List(json::value(&found), &["/changes", "/kept"]))
}

pub(crate) fn apply(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let job = job_id(ctx.arg(0))?;
    let fields: Vec<DetailField> = ctx
        .values("--field")
        .into_iter()
        .map(|text| choice(text, &DetailField::ALL, "field"))
        .collect::<CliResult<_>>()?;
    let books = ctx
        .values("--book")
        .into_iter()
        .map(crate::commands::book_id)
        .collect::<CliResult<Vec<_>>>()?;
    let found = api.found_details(job)?;
    let picks: Vec<FieldPick> = found
        .changes
        .iter()
        .filter(|change| books.is_empty() || books.contains(&change.book))
        .flat_map(|change| {
            change.fields.iter().map(|f| FieldPick {
                book: change.book,
                field: f.field,
            })
        })
        .filter(|pick| fields.is_empty() || fields.contains(&pick.field))
        .collect();
    let applied = if picks.is_empty() {
        0
    } else {
        api.apply_found_details(job, &picks)?
    };
    Ok(Output::Json(json!({
        "job": job.0,
        "picked": json::value(&picks),
        "books_changed": applied,
    })))
}

/// A cover image without its bytes: its format, its size, and the size of the cover it
/// replaces. With `out`, the bytes go to that file, and its path is in the answer.
fn cover(image: &CoverImage, out: Option<&str>) -> CliResult<Value> {
    let mut value = json!({
        "format": image.extension,
        "width": image.width,
        "height": image.height,
        "origin": json::value(&image.origin),
        "replaces": json::value(&image.replaces),
    });
    if let Some(out) = out {
        let path = crate::books::absolute(out);
        crate::user_files::open(&path);
        std::fs::write(&path, &image.bytes).map_err(|e| {
            let other = CliError::usage(format!("cannot write {}: {e}", path.display()));
            crate::user_files::error(&path, &e, other)
        })?;
        value["path"] = json!(path);
    }
    Ok(value)
}

/// `book lookup`. `FetchQuery` has no ISBN. To ask by another ISBN, change it with `book
/// edit --identifier isbn=...` first.
pub(crate) fn lookup(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let api = ctx.api()?;
    let query = if ctx.has("--title") || ctx.has("--author") {
        let row = api.book(&library.id, book)?.row;
        let authors = ctx.values("--author");
        Some(FetchQuery {
            title: ctx.value("--title").map_or(row.title, str::to_owned),
            authors: if authors.is_empty() {
                row.authors
            } else {
                authors.into_iter().map(str::to_owned).collect()
            },
        })
    } else {
        None
    };
    let found = api.lookup_metadata(&library.id, book, query.as_ref())?;
    let cover = found
        .cover
        .as_ref()
        .map(|image| cover(image, ctx.value("--cover-out")))
        .transpose()?;
    Ok(Output::Json(json!({
        "book": book.0,
        "sources": found.sources_used,
        "description": found.description,
        "pages": found.page_count,
        "genres": found.genres,
        "identifiers": found.identifiers,
        "cover": cover,
        "field_sources": found.field_sources,
    })))
}

pub(crate) fn covers_find(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let books = ctx.books_from(0)?;
    let job = ctx.api()?.start_find_covers(&library.id, &books)?;
    ctx.job_result(job)
}

pub(crate) fn covers_found(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = ctx.api()?.found_covers(job_id(ctx.arg(0))?)?;
    Ok(Output::List(json::value(&found), &["/changes", "/kept"]))
}

pub(crate) fn covers_apply(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let job = job_id(ctx.arg(0))?;
    let books = if ctx.args_from(1).is_empty() {
        api.found_covers(job)?
            .changes
            .iter()
            .map(|c| c.book)
            .collect()
    } else {
        ctx.books_from(1)?
    };
    let replaced = if books.is_empty() {
        0
    } else {
        api.apply_found_covers(job, &books)?
    };
    Ok(Output::Json(json!({
        "job": job.0,
        "books": books.iter().map(|b| b.0).collect::<Vec<_>>(),
        "covers_replaced": replaced,
    })))
}

/// `book cover ID --taller`: the tallest cover of the sources replaces the cover if it is
/// taller. A cover that the user chose stays.
pub(crate) fn taller_cover(ctx: &Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let api = ctx.api()?;
    let Some(image) = api.fetch_taller_cover(&library.id, book)? else {
        return Ok(Output::Json(json!({ "book": book.0, "replaced": false })));
    };
    let answer = cover(&image, None)?;
    let edit = BookEdit {
        cover: Some(Some(image)),
        ..BookEdit::default()
    };
    api.edit_details(&library.id, book, &edit)?;
    let path = api.book(&library.id, book)?.row.cover_path;
    Ok(Output::Json(json!({
        "book": book.0,
        "replaced": true,
        "cover": answer,
        "path": path,
    })))
}
