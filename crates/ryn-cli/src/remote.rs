use ryn_api::{AccessRequest, Connection, Level, LinkState, PairRequest, PairedMac, Target};
use serde_json::json;

use crate::commands::Ctx;
use crate::{CliError, CliResult, Output, PROGRAM, json};

const ASK: &str = "ask";

fn level(text: &str) -> CliResult<Level> {
    text.parse()
        .map_err(|_| CliError::usage(format!("no level {text}: guest, reading, or admin")))
}

fn connection(connection: &Connection) -> Output {
    let mut answer = json::value(connection);
    let next = next_commands(connection);
    if !next.is_empty() {
        answer["next"] = json!(next);
    }
    Output::Json(answer)
}

fn next_commands(connection: &Connection) -> Vec<String> {
    let Target::AnotherMac { address } = &connection.target else {
        return Vec::new();
    };
    if let Some(server) = &connection.refused_pin {
        return vec![format!("{PROGRAM} server forget {address} {server} --yes")];
    }
    if connection.must_pair() || connection.state == LinkState::Waiting {
        return ["CODE", ASK]
            .map(|how| format!("{PROGRAM} pair {address} {how}"))
            .to_vec();
    }
    Vec::new()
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

/// The client keeps the server to pair with, and the server whose key it refused, only in its
/// memory: a command connects again before it answers one of them.
pub(crate) fn pair(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let found = api.connect_to(ctx.arg(0))?;
    let settled = matches!(found.state, LinkState::Connected | LinkState::NoAnswer);
    if settled || found.refused_pin.is_some() {
        return Ok(connection(&found));
    }
    match ctx.arg(1) {
        ASK => Ok(connection(&api.ask_to_pair()?)),
        code => Ok(connection(&api.pair_with_code(code)?)),
    }
}

pub(crate) fn server_forget(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    ctx.require_yes("forgetting of the server")?;
    let api = ctx.api()?;
    let found = api.connect_to(ctx.arg(0))?;
    if found.refused_pin.is_none() {
        return Ok(connection(&found));
    }
    Ok(connection(&api.forget_server(ctx.arg(1))?))
}

pub(crate) fn computers(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let macs = ctx.api()?.connected_macs()?;
    Ok(Output::List(
        json::value(&macs),
        &["/macs", "/requests", "/access_requests"],
    ))
}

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
