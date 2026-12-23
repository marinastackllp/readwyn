//! The commands of another computer: the server that the app shows, the pairing, the
//! computers that connect to this one, and the books that this computer keeps offline.
//!
//! - `computers` and `computer allow|deny|level|remove` work on the server of this
//!   computer: the computers that connect to it.
//! - `offline` and its commands apply while the app shows the libraries of another
//!   computer. With the libraries of this computer, a book is always on this computer.

use ryn_api::{AccessRequest, Connection, Level, PairRequest, PairedMac};
use serde_json::json;

use crate::commands::Ctx;
use crate::{CliError, CliResult, Output, PROGRAM, json};

fn level(text: &str) -> CliResult<Level> {
    text.parse()
        .map_err(|_| CliError::usage(format!("no level {text}: guest, reading, or admin")))
}

fn connection(connection: &Connection) -> Output {
    Output::Json(json::value(connection))
}

pub(crate) fn connect(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    match (ctx.flag("--this-computer"), ctx.opt_arg(0)) {
        (true, None) => Ok(connection(&api.use_this_mac()?)),
        (false, Some(address)) => {
            ctx.require_yes("change of the libraries that the app shows")?;
            Ok(connection(&api.connect_to(address)?))
        }
        _ => Err(CliError::usage(
            "give the ADDRESS of the server, or --this-computer",
        )),
    }
}

pub(crate) fn pair(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    match ctx.arg(0) {
        "ask" => Ok(connection(&api.ask_to_pair()?)),
        code => Ok(connection(&api.pair_with_code(code)?)),
    }
}

pub(crate) fn server_forget(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    ctx.require_yes("forgetting of the server")?;
    Ok(connection(&ctx.api()?.forget_server(ctx.arg(0))?))
}

pub(crate) fn computers(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let macs = ctx.api()?.connected_macs()?;
    Ok(Output::List(
        json::value(&macs),
        &["/macs", "/requests", "/access_requests"],
    ))
}

/// A request of the computers that connect to this one: a request to pair, or a paired
/// computer that asks for another level.
enum Request {
    Pair(PairRequest),
    Access(AccessRequest),
}

fn request(ctx: &Ctx<'_>, id: &str) -> CliResult<Request> {
    let macs = ctx.api()?.connected_macs()?;
    if let Some(found) = macs.requests.into_iter().find(|r| r.id == id) {
        return Ok(Request::Pair(found));
    }
    macs.access_requests
        .into_iter()
        .find(|r| r.id == id)
        .map(Request::Access)
        .ok_or_else(|| {
            CliError::not_found(format!(
                "no request {id}. `{PROGRAM} computers` lists the requests."
            ))
        })
}

fn answer(ctx: &Ctx<'_>, allow: bool) -> CliResult<Output> {
    let api = ctx.api()?;
    let wanted = ctx.value("--level").map(level).transpose()?;
    let id = ctx.arg(0);
    let level = match request(ctx, id)? {
        Request::Pair(found) => {
            let level = wanted.unwrap_or(Level::Reading);
            api.answer_request(&found.id, found.at, allow, level)?;
            level
        }
        Request::Access(found) => {
            let level = wanted.unwrap_or(found.level);
            api.answer_access_request(&found.id, allow, level, found.at)?;
            level
        }
    };
    let mut answer = json!({ "request": id, "allowed": allow });
    if allow {
        answer["level"] = json::value(&level);
    }
    Ok(Output::Json(answer))
}

pub(crate) fn computer_allow(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    answer(ctx, true)
}

pub(crate) fn computer_deny(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    answer(ctx, false)
}

/// The paired computer named `wanted`: its ID, else its name without regard to case.
fn paired(ctx: &Ctx<'_>, wanted: &str) -> CliResult<PairedMac> {
    let macs = ctx.api()?.connected_macs()?.macs;
    if let Some(found) = macs.iter().find(|m| m.id == wanted) {
        return Ok(found.clone());
    }
    let name = wanted.trim().to_lowercase();
    let named: Vec<&PairedMac> = macs
        .iter()
        .filter(|m| m.name.to_lowercase() == name)
        .collect();
    match named[..] {
        [] => Err(CliError::not_found(format!(
            "no paired computer {wanted}. `{PROGRAM} computers` lists them."
        ))),
        [found] => Ok(found.clone()),
        _ => {
            let list: Vec<String> = named.iter().map(|m| told_apart(m)).collect();
            Err(CliError::usage(format!(
                "{} paired computers have the name {wanted}. Give the ID of one: {}",
                named.len(),
                list.join(", ")
            )))
        }
    }
}

fn told_apart(mac: &PairedMac) -> String {
    let level = json::value(&mac.level);
    let seen = match mac.last_connected {
        _ if mac.connected => "connected now".to_owned(),
        Some(at) => format!("last connected {at}"),
        None => "never connected".to_owned(),
    };
    format!(
        "{} ({}, {seen})",
        mac.id,
        level.as_str().unwrap_or_default()
    )
}

/// `computer level`. COMPUTER is the ID of a paired computer, or its name in any letter
/// case.
pub(crate) fn computer_level(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = paired(ctx, ctx.arg(0))?;
    let level = level(ctx.arg(1))?;
    ctx.api()?.set_mac_level(&found.id, level)?;
    Ok(Output::Json(
        json!({ "computer": found.id, "name": found.name, "level": json::value(&level) }),
    ))
}

pub(crate) fn computer_remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = paired(ctx, ctx.arg(0))?;
    ctx.require_yes("removal of the computer")?;
    ctx.api()?.remove_mac(&found.id)?;
    Ok(Output::Json(
        json!({ "removed": { "computer": found.id, "name": found.name } }),
    ))
}

pub(crate) fn offline(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let api = ctx.api()?;
    let books: Vec<u64> = api
        .offline_books(&library.id)?
        .iter()
        .map(|b| b.0)
        .collect();
    let storage = api.offline_storage()?;
    Ok(Output::List(
        json!({
            "library": library.id,
            "books": books,
            "all_libraries": { "books": storage.books, "bytes": storage.bytes },
        }),
        &["/books"],
    ))
}

fn keep_offline(ctx: &Ctx<'_>, on: bool) -> CliResult<Output> {
    let library = ctx.library()?;
    let books = ctx.books_from(0)?;
    let api = ctx.api()?;
    for book in &books {
        api.set_available_offline(&library.id, *book, on)?;
    }
    Ok(Output::Json(json!({
        "books": books.iter().map(|b| b.0).collect::<Vec<_>>(),
        "offline": on,
    })))
}

pub(crate) fn offline_add(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    keep_offline(ctx, true)
}

pub(crate) fn offline_remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    keep_offline(ctx, false)
}

pub(crate) fn offline_clear(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    ctx.require_yes("removal of every offline copy")?;
    let api = ctx.api()?;
    api.remove_offline_books()?;
    let storage = api.offline_storage()?;
    Ok(Output::Json(json!({
        "cleared": true,
        "all_libraries": { "books": storage.books, "bytes": storage.bytes },
    })))
}

#[cfg(test)]
#[path = "remote_tests.rs"]
mod tests;
