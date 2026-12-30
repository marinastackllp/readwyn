use ryn_api::{ApiError, AudiobookState, DictionaryInfo, DictionaryState, SplitPart, SplitRequest};
use ryn_view::listen::actions as listen;
use ryn_view::listen::model::voice_that_narration_hides;
use ryn_view::open_stores::OpenStores;
use serde_json::{Value, json};

use crate::background::Work;
use crate::commands::{Ctx, Waited};
use crate::{CliError, CliResult, Output, PROGRAM, json};

pub(crate) fn audiobook(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let state = ctx.api()?.audiobook(&library.id, book)?;
    Ok(Output::Json(
        json!({ "book": book.0, "audiobook": json::value(&state) }),
    ))
}

pub(crate) fn audiobook_create(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let api = ctx.api()?;
    let again = format!(
        "the audiobook is not ready at the limit of --timeout; its creation goes on. `{PROGRAM} audiobook {}` shows it.",
        book.0
    );
    let step = || match api.audiobook(&library.id, book)? {
        AudiobookState::Creating { percent, .. } => {
            Ok(Waited::Running(format!("audiobook {}: {percent}%", book.0)))
        }
        AudiobookState::Failed { message, .. } => Err(ApiError::other(message).into()),
        done => Ok(Waited::Done(done)),
    };
    let create = || {
        let state = api.audiobook(&library.id, book)?;
        let detail = api.book(&library.id, book)?;
        let voice = voice_that_narration_hides(&detail, &state).filter(|_| !listen::read_only(api));
        let stores = OpenStores::default();
        let voice = voice.map(|voice| {
            let (library, voice) = (library.id.clone(), Some(voice.to_owned()));
            listen::begin_voice_of_book(&stores, library, book, voice)
        });
        listen::create_audiobook_in(api, &library.id, book, voice)?;
        Ok(())
    };
    let id = book.0.to_string();
    let ended = ctx.work(Work {
        here: create,
        forget_failure: || Ok(api.stop_audiobook(&library.id, book)?),
        runs: || {
            let state = api.audiobook(&library.id, book);
            matches!(state, Ok(AudiobookState::Creating { voice: Some(voice), voice_id, .. })
                if voice.id == voice_id)
        },
        step,
        args: &["--library", &library.id.0, "audiobook", "create", &id],
        again: &again,
    })?;
    let state = ended.map_or_else(|| api.audiobook(&library.id, book), Ok)?;
    Ok(Output::Json(
        json!({ "book": book.0, "audiobook": json::value(&state) }),
    ))
}

pub(crate) fn audiobook_stop(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let api = ctx.api()?;
    api.stop_audiobook(&library.id, book)?;
    let state = api.audiobook(&library.id, book)?;
    Ok(Output::Json(
        json!({ "book": book.0, "audiobook": json::value(&state) }),
    ))
}

pub(crate) fn audiobook_remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    ctx.require_yes("removal of the audiobook")?;
    ctx.api()?.remove_audiobook(&library.id, book)?;
    Ok(Output::Json(json!({ "book": book.0, "removed": true })))
}

pub(crate) fn library_convert(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let report = ctx.api()?.convert_library(&library.id)?;
    Ok(Output::Json(json!({
        "library": library.id,
        "converted": report.converted.iter().map(|b| b.0).collect::<Vec<_>>(),
        "failed": report.failed.iter()
            .map(|(b, why)| json!({ "book": b.0, "reason": why }))
            .collect::<Vec<_>>(),
    })))
}

fn parts(ctx: &Ctx<'_>, outline: &ryn_api::SplitOutline) -> CliResult<Vec<SplitPart>> {
    let mut parts: Vec<SplitPart> = Vec::new();
    for text in ctx.values("--part") {
        let (entry, title) = match text.split_once('=') {
            Some((entry, title)) => (entry, Some(title.trim())),
            None => (text, None),
        };
        let index: usize = entry
            .trim()
            .parse()
            .map_err(|_| CliError::usage(format!("--part {text}: give ENTRY or ENTRY=TITLE")))?;
        let found = outline.entries.get(index).ok_or_else(|| {
            CliError::usage(format!(
                "the outline has no entry {index}: `{PROGRAM} book split ID` lists them"
            ))
        })?;
        if !found.splittable {
            return Err(CliError::usage(format!(
                "a new book cannot start at entry {index}: it starts no file of the book"
            )));
        }
        let title = title
            .filter(|t| !t.is_empty())
            .unwrap_or(&found.label)
            .to_owned();
        parts.push(SplitPart {
            entry: index as u32,
            title,
        });
    }
    parts.sort_by_key(|p| p.entry);
    parts.dedup_by_key(|p| p.entry);
    Ok(parts)
}

pub(crate) fn book_split(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    let api = ctx.api()?;
    let outline = api.split_outline(&library.id, book)?;
    let entries: Vec<Value> = outline
        .entries
        .iter()
        .enumerate()
        .map(|(index, e)| {
            json!({
                "entry": index,
                "label": e.label,
                "depth": e.depth,
                "words_before": e.words_before,
                "splittable": e.splittable,
                "front_page": e.front_page,
            })
        })
        .collect();
    let parts = parts(ctx, &outline)?;
    if parts.is_empty() {
        if ctx.flag("--apply") {
            return Err(CliError::usage(
                "give the parts with --part ENTRY or --part ENTRY=TITLE",
            ));
        }
        return Ok(Output::List(
            json!({ "book": book.0, "words": outline.words, "entries": entries }),
            &["/entries"],
        ));
    }
    let apply = ctx.flag("--apply");
    let remove_book = ctx.flag("--remove-book");
    let words_in_no_new_book = parts
        .iter()
        .filter_map(|p| outline.entries.get(p.entry as usize))
        .map(|e| e.words_before)
        .min();
    let mut answer = json!({
        "book": book.0,
        "applied": apply,
        "parts": json::value(&parts),
        "words_in_no_new_book": words_in_no_new_book,
        "remove_book": remove_book,
    });
    if apply {
        if remove_book {
            ctx.require_yes("removal of the book")?;
        }
        let request = SplitRequest {
            book,
            parts,
            remove_book,
        };
        let report = api.split_book(&library.id, &request)?;
        answer["books"] = json!(report.books.iter().map(|b| b.0).collect::<Vec<_>>());
    }
    Ok(Output::Json(answer))
}

fn dictionary(ctx: &Ctx<'_>, wanted: &str) -> CliResult<DictionaryInfo> {
    let all = ctx.api()?.dictionaries()?;
    all.iter()
        .find(|d| d.name.to_lowercase() == wanted.trim().to_lowercase())
        .cloned()
        .ok_or_else(|| {
            let names: Vec<&str> = all.iter().map(|d| d.name.as_str()).collect();
            CliError::not_found(format!(
                "no dictionary {wanted}. The dictionaries: {}",
                names.join(", ")
            ))
        })
}

pub(crate) fn dictionaries(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let all = ctx.api()?.dictionaries()?;
    Ok(Output::List(json::value(&all), &[""]))
}

pub(crate) fn dictionary_download(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = dictionary(ctx, ctx.arg(0))?;
    if !found.downloadable {
        return Err(CliError::usage(format!(
            "{} is no dictionary that Readwyn downloads",
            found.name
        )));
    }
    let api = ctx.api()?;
    let again = format!(
        "the download of {} goes on at the limit of --timeout. `{PROGRAM} dictionaries` shows it.",
        found.name
    );
    let step = || {
        let info = dictionary(ctx, &found.name)?;
        match &info.state {
            DictionaryState::Downloading { done, total, .. } => Ok(Waited::Running(match total {
                Some(total) if *total > 0 => {
                    format!("{}: {}%", info.name, done.saturating_mul(100) / total)
                }
                _ => format!("{}: {done} bytes", info.name),
            })),
            DictionaryState::Finishing { .. } => Ok(Waited::Running(format!(
                "{}: building the index",
                info.name
            ))),
            DictionaryState::Failed { message } => Err(ApiError::other(message.clone()).into()),
            _ => Ok(Waited::Done(info)),
        }
    };
    let ended = ctx.work(Work {
        here: || Ok(api.download_dictionary(&found.name)?),
        forget_failure: || Ok(api.stop_dictionary_download(&found.name)?),
        runs: || matches!(step(), Ok(Waited::Running(_))),
        step,
        args: &["dictionary", "download", &found.name],
        again: &again,
    })?;
    let info = ended.map_or_else(|| dictionary(ctx, &found.name), Ok)?;
    Ok(Output::Json(json::value(&info)))
}

pub(crate) fn dictionary_stop(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = dictionary(ctx, ctx.arg(0))?;
    ctx.api()?.stop_dictionary_download(&found.name)?;
    Ok(Output::Json(json::value(&dictionary(ctx, &found.name)?)))
}

pub(crate) fn dictionary_remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = dictionary(ctx, ctx.arg(0))?;
    ctx.require_yes("removal of the dictionary")?;
    ctx.api()?.remove_dictionary(&found.name)?;
    Ok(Output::Json(json!({ "removed": found.name })))
}

pub(crate) fn dictionary_order(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let mut names: Vec<String> = Vec::new();
    for wanted in ctx.args_from(0) {
        let name = dictionary(ctx, wanted)?.name;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let api = ctx.api()?;
    api.set_dictionary_order(&names)?;
    Ok(Output::List(json::value(&api.dictionaries()?), &[""]))
}
