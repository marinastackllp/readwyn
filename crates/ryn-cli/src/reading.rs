//! The commands of the text of a book, the search in it, the highlights, the bookmarks, My
//! Words, and the dictionary.

use std::collections::HashSet;

use ryn_api::calls::Backend;
use ryn_api::{
    Annotation, BookId, BookMatch, BookQuery, ErrorKind, ExportFormat, HighlightChange,
    HighlightColor, LibraryId, NewHighlight, ReaderBook, ReadingPosition, WordBook, word_key,
};
use ryn_view::book::BookTarget;
use ryn_view::book::highlights::ReaderLayoutPages;
use ryn_view::notebook::state::ExportRequest;
use serde_json::{Value, json};

use crate::commands::Ctx;
use crate::markdown::{self, Style};
use crate::{CliError, CliResult, Output, PROGRAM, json};

/// A book open for the text, the search, or a place in it (`ReaderCalls::reader_book`). It is
/// no reading session: a command records no reading time, and the reading of the same book in
/// the app goes on.
struct Open<'a> {
    api: &'a dyn Backend,
    library: LibraryId,
    book: BookId,
    reader: ReaderBook,
}

impl<'a> Open<'a> {
    fn new(api: &'a dyn Backend, library: &LibraryId, book: BookId) -> CliResult<Open<'a>> {
        let reader = api.reader_book(library, book)?;
        Ok(Open {
            api,
            library: library.clone(),
            book,
            reader,
        })
    }

    /// Match `occurrence` (from 1) of `text`, in reading order: the place of `highlight add`
    /// and `bookmark add`, the first match of `--text`, or match `--occurrence N`. It uses
    /// the search of the reader (`search_book`), which ignores case, not accents.
    fn find(&self, text: &str, occurrence: usize) -> CliResult<BookMatch> {
        let found = self.api.search_book(&self.library, self.book, text)?;
        let count = found.matches.len();
        found
            .matches
            .into_iter()
            .nth(occurrence.saturating_sub(1))
            .ok_or_else(|| {
                CliError::not_found(match count {
                    0 => format!("“{text}” is not in the book"),
                    n => format!("“{text}” is in the book {n} times, not {occurrence}"),
                })
            })
    }
}

/// The path in the EPUB of chapter `index`, as `book toc` numbers the chapters.
pub(crate) fn chapter_path(
    api: &dyn Backend,
    library: &LibraryId,
    book: BookId,
    index: usize,
) -> CliResult<String> {
    let open = Open::new(api, library, book)?;
    let count = open.reader.chapters.len();
    open.reader.chapters.get(index).cloned().ok_or_else(|| {
        CliError::usage(format!(
            "the book has no chapter {index}: its chapters are 0 to {}, as `{PROGRAM} book toc {}` gives them",
            count.saturating_sub(1),
            book.0
        ))
    })
}

/// `book toc`. It gives each chapter with its length in characters. A chapter number is the
/// index in the spine, as `book toc` gives it in `chapters` and in each entry of `toc`.
pub(crate) fn toc(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let open = Open::new(ctx.api()?, &library.id, book)?;
    let reader = &open.reader;
    let chapters: Vec<Value> = reader
        .chapters
        .iter()
        .enumerate()
        .map(|(index, path)| {
            json!({
                "index": index,
                "path": path,
                "length": reader.chapter_lengths.get(index),
            })
        })
        .collect();
    let toc: Vec<Value> = reader
        .toc
        .iter()
        .map(|e| json!({ "title": e.title, "depth": e.depth, "chapter": e.chapter, "offset": e.offset }))
        .collect();
    Ok(Output::Json(json!({
        "book": book.0,
        "title": reader.title,
        "language": reader.language,
        "chapters": chapters,
        "toc": toc,
    })))
}

/// A usage error for a comic: it has no text, and `comic page` gives its pages.
fn no_comic(ctx: &Ctx<'_>, library: &LibraryId, book: BookId) -> CliResult<()> {
    if ctx.api()?.book(library, book)?.is_comic() {
        return Err(CliError::usage(format!(
            "the book {} is a comic and has no text: `{PROGRAM} comic page {} N --out FILE` gives the image of page N",
            book.0, book.0
        )));
    }
    Ok(())
}

/// `book text`. It needs `--chapter N` or `--all`, so that a whole book does not go into
/// the context of an agent by mistake. A chapter number is the index in the spine, as `book
/// toc` gives it. The text comes from the render tree of the reader (the module doc of
/// `markdown`).
pub(crate) fn text(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    no_comic(ctx, &library.id, book)?;
    let style = match ctx.value("--format").unwrap_or("markdown") {
        "markdown" => Style::Markdown,
        "plain" => Style::Plain,
        other => {
            return Err(CliError::usage(format!(
                "no format {other}: markdown or plain"
            )));
        }
    };
    let wanted: Vec<u32> = ctx
        .values("--chapter")
        .into_iter()
        .map(|text| {
            text.parse()
                .map_err(|_| CliError::usage(format!("--chapter {text} is not a number")))
        })
        .collect::<CliResult<_>>()?;
    if wanted.is_empty() && !ctx.flag("--all") {
        return Err(CliError::usage(format!(
            "give --chapter N or --all. `{PROGRAM} book toc {}` lists the chapters with their lengths.",
            book.0
        )));
    }
    let api = ctx.api()?;
    let open = Open::new(api, &library.id, book)?;
    let count = open.reader.chapters.len() as u32;
    let chapters: Vec<u32> = if ctx.flag("--all") {
        (0..count).collect()
    } else {
        wanted
    };
    if let Some(past) = chapters.iter().find(|&&c| c >= count) {
        return Err(CliError::usage(format!(
            "the book has the chapters 0 to {}, not {past}",
            count.saturating_sub(1)
        )));
    }
    let mut parts = Vec::new();
    for index in chapters {
        let chapter = api.reader_chapter(&library.id, book, index)?;
        let text = markdown::chapter(&chapter, style);
        parts.push((index, chapter.path, text));
    }
    if ctx.flag("--json") {
        let list: Vec<Value> = parts
            .iter()
            .map(|(index, path, text)| json!({ "index": index, "path": path, "text": text }))
            .collect();
        return Ok(Output::Json(json!({
            "book": book.0,
            "title": open.reader.title,
            "chapters": list,
        })));
    }
    let texts: Vec<&str> = parts
        .iter()
        .map(|(_, _, text)| text.as_str())
        .filter(|text| !text.trim().is_empty())
        .collect();
    Ok(Output::Text(texts.join("\n\n")))
}

/// The server refuses a call of `match_contexts` with more than 4096 matches.
const CONTEXTS_AT_ONCE: usize = 1024;

pub(crate) fn search(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    no_comic(ctx, &library.id, book)?;
    let query = ctx.arg(1).to_owned();
    let limit = ctx.number::<usize>("--limit")?.unwrap_or(50);
    let api = ctx.api()?;
    let _open = Open::new(api, &library.id, book)?;
    let found = api.search_book(&library.id, book, &query)?;
    let shown: Vec<BookMatch> = found.matches.iter().take(limit).copied().collect();
    let mut contexts = Vec::with_capacity(shown.len());
    for part in shown.chunks(CONTEXTS_AT_ONCE) {
        contexts.extend(api.match_contexts(&library.id, book, part)?);
    }
    let matches: Vec<Value> = shown
        .iter()
        .zip(contexts.iter())
        .map(|(m, c)| {
            json!({
                "chapter": m.chapter,
                "start": m.start,
                "end": m.end,
                "chapter_title": c.chapter_title,
                "percent": c.percent,
                "before": c.before,
                "text": c.text,
                "after": c.after,
            })
        })
        .collect();
    Ok(Output::Json(json!({
        "book": book.0,
        "query": query,
        "total": found.matches.len(),
        "matches": matches,
    })))
}

pub(crate) fn highlights(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = ctx.library()?;
    let only = ctx.book_option("--book")?;
    let mut list = Vec::new();
    if let Some(query) = ctx.value("--search") {
        for hits in api.search_highlights(&library.id, query)? {
            if only.is_some_and(|b| b != hits.book) || hits.annotations.is_empty() {
                continue;
            }
            list.push(json!({
                "book": json::book_ref(hits.book.0, &hits.title, &hits.authors),
                "highlights": hits.annotations.iter().map(json::highlight).collect::<Vec<_>>(),
            }));
        }
        return Ok(Output::List(Value::Array(list), &[""]));
    }
    let books = match only {
        Some(book) => vec![book],
        None => api
            .list_books(&library.id, &BookQuery::highlighted())?
            .iter()
            .map(|row| row.id)
            .collect(),
    };
    for book in books {
        let detail = api.book(&library.id, book)?;
        if detail.annotations.is_empty() {
            continue;
        }
        let row = &detail.row;
        list.push(json!({
            "book": json::book_ref(row.id.0, &row.title, &row.authors),
            "highlights": detail.annotations.iter().map(json::highlight).collect::<Vec<_>>(),
        }));
    }
    Ok(Output::List(Value::Array(list), &[""]))
}

pub(crate) fn export(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let format = match ctx.value("--format").unwrap_or("markdown") {
        "markdown" => ExportFormat::Markdown,
        "plain" => ExportFormat::PlainText,
        other => {
            return Err(CliError::usage(format!(
                "no format {other}: markdown or plain"
            )));
        }
    };
    let api = ctx.api()?;
    let target = BookTarget {
        library: library.id,
        book,
    };
    let kept = ryn_view::book::actions::load_page_starts(api, &target)?;
    let request = ExportRequest {
        library: target.library,
        book,
        format,
        pages: kept.as_ref().map(ReaderLayoutPages::from_starts),
    };
    let export = ryn_view::notebook::actions::export_notebook_book(api, &request)?;
    if ctx.flag("--json") {
        return Ok(Output::Json(
            json!({ "book": book.0, "file_name": export.file_name, "text": export.text }),
        ));
    }
    Ok(Output::Text(export.text))
}

fn color(text: &str) -> CliResult<HighlightColor> {
    Ok(match text {
        "yellow" => HighlightColor::Yellow,
        "pink" => HighlightColor::Pink,
        "blue" => HighlightColor::Blue,
        "green" => HighlightColor::Green,
        _ => {
            return Err(CliError::usage(format!(
                "no color {text}: yellow, pink, blue, or green"
            )));
        }
    })
}

fn wanted_text<'c>(ctx: &'c Ctx<'_>) -> CliResult<(&'c str, usize)> {
    let text = ctx
        .value("--text")
        .filter(|t| !t.trim().is_empty())
        .ok_or_else(|| CliError::usage("give the text with --text"))?;
    let occurrence = ctx.number::<usize>("--occurrence")?.unwrap_or(1).max(1);
    Ok((text, occurrence))
}

pub(crate) fn highlight_add(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let (text, occurrence) = wanted_text(ctx)?;
    let color = ctx
        .value("--color")
        .map_or(Ok(HighlightColor::Yellow), color)?;
    let api = ctx.api()?;
    let open = Open::new(api, &library.id, book)?;
    let found = open.find(text, occurrence)?;
    let made = api.create_highlight(
        &library.id,
        book,
        &NewHighlight {
            chapter: found.chapter,
            start: found.start,
            end: found.end,
            color,
            note: ctx.value("--note").map(str::to_owned),
        },
    )?;
    let mut value = json::highlight(&made);
    value["book"] = json!(book.0);
    Ok(Output::Json(value))
}

pub(crate) fn highlight_edit(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let id = ctx.arg(1);
    let note = if ctx.flag("--no-note") {
        Some(None)
    } else {
        ctx.value("--note").map(|n| Some(n.to_owned()))
    };
    let change = HighlightChange {
        note,
        color: ctx.value("--color").map(color).transpose()?,
    };
    if change == HighlightChange::default() {
        return Err(CliError::usage("give --color, --note, or --no-note"));
    }
    ctx.api()?
        .update_highlight(&library.id, book, id, &change)?;
    Ok(Output::Json(json!({ "book": book.0, "highlight": id })))
}

pub(crate) fn highlight_delete(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let api = ctx.api()?;
    let id = ctx.arg(1);
    // The highlight in full, with its place: `highlight restore` takes it back.
    let annotation = api
        .book(&library.id, book)?
        .annotations
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| CliError::not_found(format!("the book {} has no highlight {id}", book.0)))?;
    api.delete_highlight(&library.id, book, id)?;
    Ok(Output::OnlyCopy(
        json!({ "book": book.0, "deleted": json::value(&annotation) }),
    ))
}

pub(crate) fn highlight_restore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let text = ctx.file_or_input(ctx.arg(1))?;
    let mut value: Value = serde_json::from_str(&text)
        .map_err(|e| CliError::usage(format!("the highlight is no JSON: {e}")))?;
    // The output of `highlight delete` holds the highlight in "deleted".
    if let Some(deleted) = value.get("deleted").filter(|d| d.is_object()) {
        value = deleted.clone();
    }
    let annotation: Annotation = serde_json::from_value(value).map_err(|e| {
        CliError::usage(format!(
            "the input is not a highlight as `{PROGRAM} highlight delete` prints it: {e}"
        ))
    })?;
    ctx.api()?
        .restore_highlight(&library.id, book, &annotation)?;
    Ok(Output::Json(
        json!({ "book": book.0, "restored": json::highlight(&annotation) }),
    ))
}

pub(crate) fn bookmarks(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let detail = ctx.api()?.book(&library.id, ctx.book(0)?)?;
    Ok(Output::List(
        detail.bookmarks.iter().map(json::bookmark).collect(),
        &[""],
    ))
}

pub(crate) fn bookmark_add(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let (text, occurrence) = wanted_text(ctx)?;
    let api = ctx.api()?;
    let open = Open::new(api, &library.id, book)?;
    let found = open.find(text, occurrence)?;
    let chapter = open
        .reader
        .chapters
        .get(found.chapter as usize)
        .cloned()
        .ok_or_else(|| CliError::not_found("the chapter of the match is gone"))?;
    let position = ReadingPosition {
        chapter,
        offset: found.start,
    };
    let made = api.add_bookmark(&library.id, book, &position)?;
    let mut value = json::bookmark(&made);
    value["book"] = json!(book.0);
    Ok(Output::Json(value))
}

/// Sends the changes that wait for the server of another computer. Only a change sends them: a
/// read before it does not show them.
fn send_waiting_changes(api: &dyn Backend) -> CliResult<()> {
    Ok(api.remove_words(&[])?)
}

pub(crate) fn bookmark_remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let api = ctx.api()?;
    let id = ctx.arg(1);
    // Without that computer, the bookmarks of the copy count, with the changes that wait.
    let _ = send_waiting_changes(api);
    if !api
        .book(&library.id, book)?
        .bookmarks
        .iter()
        .any(|b| b.id == id)
    {
        return Err(CliError::not_found(format!(
            "the book {} has no bookmark {id}",
            book.0
        )));
    }
    api.remove_bookmark(&library.id, book, id)?;
    Ok(Output::Json(json!({ "book": book.0, "removed": id })))
}

pub(crate) fn words(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let book = match ctx.book_option("--book")? {
        Some(book) => Some(WordBook {
            library: ctx.library()?.id,
            book,
        }),
        None => None,
    };
    let words = match ctx.value("--search") {
        Some(query) => api.search_words(book.as_ref(), query)?,
        None => api.my_words(book.as_ref())?,
    };
    let mut list = Vec::new();
    for group in &words.groups {
        for saved in &group.terms {
            let book = saved.book.as_ref().map_or(
                Value::Null,
                |b| json!({ "library": b.library, "id": b.book.0, "title": saved.book_title }),
            );
            list.push(json!({
                "term": saved.term,
                "headword": group.headword,
                "book": book,
                "saved": json::time(Some(saved.saved_at)),
            }));
        }
    }
    Ok(Output::List(
        json!({ "total": words.total, "words": list }),
        &["/words"],
    ))
}

pub(crate) fn word_save(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx
        .book_option("--book")?
        .ok_or_else(|| CliError::usage("give the book of the word with --book ID"))?;
    let term = ctx.arg(0).trim().to_owned();
    let api = ctx.api()?;
    match api.book(&library.id, book) {
        // Without the server of another computer, the save waits in the queue.
        Err(error) if error.kind != ErrorKind::Network => return Err(error.into()),
        _ => api.save_word(&term, &library.id, book)?,
    }
    Ok(Output::Json(json!({ "saved": term, "book": book.0 })))
}

pub(crate) fn word_remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let terms: Vec<String> = ctx.args_from(0).to_vec();
    let api = ctx.api()?;
    send_waiting_changes(api)?;
    let words = api.my_words(None)?;
    let saved: HashSet<String> = words
        .groups
        .iter()
        .flat_map(|group| &group.terms)
        .map(|saved| word_key(&saved.term))
        .collect();
    let missing: Vec<String> = terms
        .iter()
        .filter(|term| !saved.contains(&word_key(term)))
        .map(|term| format!("“{term}”"))
        .collect();
    if !missing.is_empty() {
        return Err(CliError::not_found(format!(
            "My Words does not have {}, and no word was removed",
            missing.join(", ")
        )));
    }
    api.remove_words(&terms)?;
    Ok(Output::Json(json!({ "removed": terms })))
}

/// `define`. Without a dictionary that has the word, the error names `dictionary download`.
pub(crate) fn define(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let word = ctx.arg(0);
    let paragraph = ctx.value("--context").unwrap_or(word);
    let position = ryn_dict::lookup::position_of(paragraph, word)
        .ok_or_else(|| CliError::usage(format!("the context does not have “{word}”")))?;
    match ctx.api()?.look_up(paragraph, position)? {
        // No dictionary is ready: the lookup has the word only (`Lookup::no_dictionary`).
        Some(found) if found.no_dictionary() => Err(CliError::not_found(format!(
            "no dictionary is ready. `{PROGRAM} dictionaries` lists the dictionaries, and `{PROGRAM} dictionary download NAME` downloads one."
        ))),
        Some(found) => Ok(Output::Json(json::value(&found))),
        None => Err(CliError::not_found(format!(
            "no dictionary has “{word}”. `{PROGRAM} dictionaries` lists the dictionaries, and `{PROGRAM} dictionary download NAME` downloads one."
        ))),
    }
}
