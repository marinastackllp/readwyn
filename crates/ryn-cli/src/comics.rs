//! The commands of the comics: the pages, and the image of a page as a file.
//!
//! - A comic has no text. `book text` and `book search` on a comic are a usage error that
//!   names `comic page`.
//! - An agent with vision reads a page as an image, and a script uses a file. So `comic
//!   page` gives a file: `--out FILE` copies the image that the server extracted, and
//!   `--out -` writes its bytes to the standard output.

use ryn_api::calls::Backend;
use ryn_api::{BookId, ComicBook, LibraryId};
use serde_json::json;

use crate::commands::Ctx;
use crate::{CliError, CliResult, Output, PROGRAM, json};

/// A comic open for its pages. It closes when it drops. The open records no reading time:
/// a session records time only after a stored position, and these commands store none.
struct Open<'a> {
    api: &'a dyn Backend,
    library: LibraryId,
    book: BookId,
    comic: ComicBook,
}

impl<'a> Open<'a> {
    fn new(api: &'a dyn Backend, library: &LibraryId, book: BookId) -> CliResult<Open<'a>> {
        if !api.book(library, book)?.is_comic() {
            return Err(CliError::usage(format!(
                "the book {} is no comic: `{PROGRAM} book text {}` prints its text",
                book.0, book.0
            )));
        }
        let comic = api.open_comic(library, book)?;
        Ok(Open {
            api,
            library: library.clone(),
            book,
            comic,
        })
    }
}

impl Drop for Open<'_> {
    fn drop(&mut self) {
        let _ = self.api.close_reader(&self.library, self.book);
    }
}

/// `comic pages`. A book that is no comic is a usage error.
pub(crate) fn pages(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let open = Open::new(ctx.api()?, &library.id, ctx.book(0)?)?;
    let pages: Vec<_> = open
        .comic
        .pages
        .iter()
        .enumerate()
        .map(|(index, page)| {
            json!({
                "page": index,
                "name": page.name,
                "width": page.width,
                "height": page.height,
                "spread": page.spread,
            })
        })
        .collect();
    Ok(Output::List(
        json!({
            "book": open.book.0,
            "title": open.comic.title,
            "direction": json::value(&open.comic.direction),
            "count": pages.len(),
            "pages": pages,
        }),
        &["/pages"],
    ))
}

/// `comic page`. A book that is no comic is a usage error.
pub(crate) fn page(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let index: u32 = ctx
        .arg(1)
        .parse()
        .map_err(|_| CliError::usage(format!("{} is not a page number", ctx.arg(1))))?;
    let out = ctx
        .value("--out")
        .ok_or_else(|| CliError::usage("give the file of the image with --out FILE, or --out -"))?;
    let api = ctx.api()?;
    let open = Open::new(api, &library.id, book)?;
    let count = open.comic.pages.len();
    let Some(page) = open.comic.pages.get(index as usize) else {
        return Err(CliError::usage(format!(
            "the comic has no page {index}: its pages are 0 to {}",
            count.saturating_sub(1)
        )));
    };
    let file = api.comic_page(&library.id, book, index)?;
    let bytes = std::fs::read(&file).map_err(|e| ryn_api::fault::io_error(&file, &e))?;
    if out == "-" {
        return Ok(Output::Bytes(bytes));
    }
    let path = crate::books::absolute(out);
    crate::user_files::open(&path);
    std::fs::write(&path, &bytes).map_err(|e| {
        let other = CliError::usage(format!("cannot write {}: {e}", path.display()));
        crate::user_files::error(&path, &e, other)
    })?;
    let format = file
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_lowercase);
    Ok(Output::Json(json!({
        "book": book.0,
        "page": index,
        "path": path,
        "format": format,
        "width": page.width,
        "height": page.height,
        "bytes": bytes.len(),
    })))
}
