//! The commands of the e-readers that change them or their records, and of the accounts of
//! the reading services.
//!
//! - `--device FOLDER` of `device books`, `device send`, `device import`, `device sync`,
//!   `device remove`, `device restore`, and `device eject` names a connected e-reader by the folder where
//!   it is mounted. `--device DEVICE` of `device rename`, `device forget`, and `device
//!   options` names a known e-reader: its key, its name without regard to case, or its
//!   folder. Without `--device`, a command takes the first connected e-reader.
//! - A SERVICE is the ID of a reading service, or its name without regard to case.
//! - A secret never comes from an argument: an argument shows in the list of processes
//!   and in the history of the shell. The developer key of `service key` comes from the
//!   standard input.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

use ryn_api::{ApiError, ErrorKind, KnownDevice, ServiceKey, SyncChoices, SyncDirection, SyncRow};
use serde_json::{Value, json};

use crate::books::{add_action, add_report, decide};
use crate::commands::Ctx;
use crate::other::device;
use crate::{CliError, CliResult, Output, PROGRAM, json};

/// The e-reader of `--device` among the known e-readers: its key, its name without regard to
/// case, or the folder where it is mounted. Without `--device`, the first e-reader that is
/// connected.
fn known(ctx: &Ctx<'_>) -> CliResult<KnownDevice> {
    let api = ctx.api()?;
    let devices = api.known_devices()?;
    let Some(wanted) = ctx.value("--device") else {
        let connected = device(ctx)?;
        let key = connected.key.ok_or_else(|| {
            CliError::not_found(format!(
                "the e-reader {} has never synced: it has no record yet",
                connected.name
            ))
        })?;
        return devices.into_iter().find(|d| d.key == key).ok_or_else(|| {
            CliError::not_found(format!("the e-reader {} has no record yet", connected.name))
        });
    };
    let folder = std::path::absolute(wanted).ok();
    let name = wanted.trim().to_lowercase();
    let named: Vec<&KnownDevice> = devices
        .iter()
        .filter(|d| d.name.trim().to_lowercase() == name)
        .collect();
    let by_key = devices.iter().find(|d| d.key == wanted);
    if by_key.is_none() && named.len() > 1 {
        let list: Vec<String> = named.iter().map(|d| told_apart(d)).collect();
        return Err(CliError::usage(format!(
            "{} e-readers have the name {wanted}. Give the key of one: {}",
            named.len(),
            list.join(", ")
        )));
    }
    by_key
        .or_else(|| named.first().copied())
        .or_else(|| {
            devices
                .iter()
                .find(|d| d.connected.is_some() && d.connected == folder)
        })
        .cloned()
        .ok_or_else(|| {
            let names: Vec<String> = devices
                .iter()
                .map(|d| format!("{} ({})", d.name, d.key))
                .collect();
            CliError::not_found(if names.is_empty() {
                format!("no e-reader {wanted}: no e-reader has synced yet")
            } else {
                format!("no e-reader {wanted}. The e-readers: {}", names.join(", "))
            })
        })
}

fn told_apart(device: &KnownDevice) -> String {
    let seen = match (&device.connected, device.last_synced) {
        (Some(folder), _) => format!("connected at {}", folder.display()),
        (None, Some(at)) => format!("last synced {at}"),
        (None, None) => "never synced".to_owned(),
    };
    format!("{} ({seen})", device.key)
}

/// The ID of a change of `device sync`. The number of a row is only its place in one
/// preview: after another change is applied, the same number names another row.
fn row_id(row: &SyncRow, direction: SyncDirection, merge: bool) -> String {
    let mut hasher = DefaultHasher::new();
    (direction, merge, row.book, &row.item).hash(&mut hasher);
    format!("{:012x}", hasher.finish() >> 16)
}

/// The rows of `--only ROW...` or `--skip ROW...`, checked against the rows of the preview.
fn rows<'a>(ctx: &'a Ctx<'_>, name: &str, ids: &[String]) -> CliResult<Vec<&'a str>> {
    ctx.values(name)
        .into_iter()
        .flat_map(|text| text.split(','))
        .map(str::trim)
        .map(|row| {
            if ids.iter().any(|id| id == row) {
                Ok(row)
            } else {
                Err(CliError::usage(format!(
                    "the preview has no row {row}, or its change is not the same any more: see the `id` of each row of `{PROGRAM} device sync`, with the same --direction and --no-merge"
                )))
            }
        })
        .collect()
}

/// `device sync`. A row that the preview does not have is a usage error. The preview uses
/// the options of the e-reader. Its help starts with "Experimental.": the sync with an
/// e-reader is experimental in the beta.
pub(crate) fn sync(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let device = device(ctx)?;
    let library = ctx.library()?;
    let direction = match ctx.value("--direction").unwrap_or("from-device") {
        "from-device" => SyncDirection::FromDevice,
        "to-device" => SyncDirection::ToDevice,
        other => {
            return Err(CliError::usage(format!(
                "no direction {other}: from-device or to-device"
            )));
        }
    };
    if ctx.has("--only") && ctx.has("--skip") {
        return Err(CliError::usage("give --only or --skip, not both"));
    }
    let api = ctx.api()?;
    let mut options = match &device.key {
        Some(key) => api.device_options_for(key)?,
        None => api.device_options()?,
    };
    if ctx.flag("--no-merge") {
        options.merge = false;
    }
    let preview =
        api.preview_device_sync_with(&library.id, &device.mount_point, direction, &options)?;
    let ids: Vec<String> = preview
        .rows
        .iter()
        .map(|row| row_id(row, direction, options.merge))
        .collect();
    let only = rows(ctx, "--only", &ids)?;
    let skip = rows(ctx, "--skip", &ids)?;
    if !ctx.flag("--apply") {
        let mut shown = json::value(&preview);
        for (row, id) in shown["rows"].as_array_mut().into_iter().flatten().zip(&ids) {
            row["id"] = json!(id);
        }
        return Ok(Output::Json(json!({ "applied": false, "preview": shown })));
    }
    let left_out = |id: &str| {
        if ctx.has("--only") {
            !only.contains(&id)
        } else {
            skip.contains(&id)
        }
    };
    let unchecked: Vec<(u32, &String)> = preview
        .rows
        .iter()
        .map(|row| row.id)
        .zip(&ids)
        .filter(|(_, id)| left_out(id))
        .collect();
    let choices = SyncChoices {
        merge: options.merge,
        unchecked: unchecked.iter().map(|(number, _)| *number).collect(),
    };
    let report = api.apply_device_sync(&library.id, preview.id, &choices)?;
    Ok(Output::Json(json!({
        "applied": true,
        "skipped_rows": unchecked.iter().map(|(_, id)| id).collect::<Vec<_>>(),
        "report": json::value(&report),
    })))
}

pub(crate) fn remove(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let device = device(ctx)?;
    let library = ctx.library()?;
    let books = ctx.books_from(0)?;
    ctx.require_yes("removal from the e-reader")?;
    let api = ctx.api()?;
    let mut removed = Vec::new();
    let mut failed: Vec<(u64, ApiError)> = Vec::new();
    for book in &books {
        // The e-reader is gone: no later book can work.
        let gone = failed
            .last()
            .filter(|(_, error)| error.kind == ErrorKind::NotConnected);
        let result = match gone {
            Some((_, error)) => Err(error.clone()),
            None => api.remove_from_device(&library.id, *book, &device.mount_point),
        };
        match result {
            Ok(()) => removed.push(book.0),
            Err(error) => failed.push((book.0, error)),
        }
    }
    if let (true, Some((_, first))) = (removed.is_empty(), failed.first()) {
        let reasons: Vec<String> = failed
            .iter()
            .map(|(book, error)| format!("book {book}: {}", error.message))
            .collect();
        return Err(ApiError::new(first.kind, reasons.join(" ")).into());
    }
    Ok(Output::Json(json!({
        "device": device.mount_point,
        "removed": removed,
        "failed": failed.iter()
            .map(|(book, error)| json!({ "book": book, "reason": error.message }))
            .collect::<Vec<_>>(),
    })))
}

pub(crate) fn rename(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = known(ctx)?;
    let name = match (ctx.flag("--clear"), ctx.opt_arg(0)) {
        (true, None) => None,
        (false, Some(name)) if !name.trim().is_empty() => Some(name.trim()),
        _ => return Err(CliError::usage("give the NAME, or --clear")),
    };
    ctx.api()?.rename_device(&found.key, name)?;
    Ok(Output::Json(json!({ "key": found.key, "name": name })))
}

/// `device forget` needs `--device` and `--yes`. A connected e-reader is a usage error:
/// eject it first.
pub(crate) fn forget(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    if !ctx.has("--device") {
        return Err(CliError::usage(
            "name the e-reader to forget with --device: its key or its name",
        ));
    }
    let found = known(ctx)?;
    if let Some(folder) = &found.connected {
        return Err(CliError::usage(format!(
            "the e-reader {} is connected at {}: eject it first",
            found.name,
            folder.display()
        )));
    }
    ctx.require_yes("forgetting")?;
    ctx.api()?.forget_device(&found.key)?;
    Ok(Output::Json(
        json!({ "forgotten": { "key": found.key, "name": found.name } }),
    ))
}

pub(crate) fn backups(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    Ok(Output::List(
        json::value(&ctx.api()?.device_backups()?),
        &[""],
    ))
}

/// `device restore` needs `--yes`. The core refuses a backup of another kind of e-reader
/// and of another e-reader.
pub(crate) fn restore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let device = device(ctx)?;
    let backup = ctx.arg(0).to_owned();
    ctx.require_yes("restore to the e-reader")?;
    let report = ctx
        .api()?
        .restore_device_backup(&device.mount_point, &backup)?;
    Ok(Output::Json(json!({
        "device": device.mount_point,
        "restored": report.files,
        "backup": report.backup,
    })))
}

/// The value of an option `on` or `off`, if it is given.
fn switch(ctx: &Ctx<'_>, name: &str) -> CliResult<Option<bool>> {
    ctx.value(name)
        .map(|text| match text {
            "on" | "true" | "yes" => Ok(true),
            "off" | "false" | "no" => Ok(false),
            _ => Err(CliError::usage(format!(
                "{name} takes on or off, not {text}"
            ))),
        })
        .transpose()
}

pub(crate) fn options(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let found = known(ctx)?;
    let api = ctx.api()?;
    let mut options = api.device_options_for(&found.key)?;
    let changes = [
        ("--skip-finished", &mut options.skip_finished_when_reopened),
        ("--kepub", &mut options.convert_to_kepub),
        ("--merge", &mut options.merge),
    ];
    let mut changed = false;
    for (name, field) in changes {
        if let Some(on) = switch(ctx, name)? {
            *field = on;
            changed = true;
        }
    }
    if changed {
        api.set_device_options_for(&found.key, options)?;
    }
    Ok(Output::Json(json!({
        "key": found.key,
        "name": found.name,
        "changed": changed,
        "options": json::value(&options),
    })))
}

/// The ID of the reading service SERVICE: its ID, or its name without regard to case.
fn service(ctx: &Ctx<'_>) -> CliResult<String> {
    let wanted = ctx.arg(0);
    let services = ctx.api()?.services()?;
    services
        .iter()
        .find(|s| s.id == wanted || s.name.to_lowercase() == wanted.to_lowercase())
        .map(|s| s.id.clone())
        .ok_or_else(|| {
            let ids: Vec<&str> = services.iter().map(|s| s.id.as_str()).collect();
            CliError::not_found(format!(
                "no reading service {wanted}. The services: {}",
                ids.join(", ")
            ))
        })
}

/// The time that `service connect` waits for the sign-in by default.
const SIGN_IN_WAIT: Duration = Duration::from_secs(300);
/// The time between two checks of the sign-in.
const SIGN_IN_STEP: Duration = Duration::from_secs(2);

/// `service connect` prints the address of the sign-in on the standard error, opens it in
/// the browser if the standard output is a terminal, and asks every 2 s ([`SIGN_IN_STEP`])
/// until the sign-in is done, for at most 300 s ([`SIGN_IN_WAIT`]) or `--timeout`. An
/// `invalid` answer ends the wait at once.
pub(crate) fn connect(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let id = service(ctx)?;
    let api = ctx.api()?;
    if ctx.flag("--finish") {
        api.finish_connect(&id)?;
        return Ok(Output::Json(json!({ "service": id, "connected": true })));
    }
    let start = api.begin_connect(&id)?;
    if ctx.flag("--no-wait") {
        return Ok(Output::Json(
            json!({ "service": id, "url": start.url, "connected": false }),
        ));
    }
    eprintln!("Open this address and allow Readwyn: {}", start.url);
    if ctx.env.pretty {
        open_in_browser(&start.url);
    }
    let deadline = Instant::now() + ctx.timeout()?.unwrap_or(SIGN_IN_WAIT);
    loop {
        // Until the sign-in, the service refuses the exchange; a refusal of the request
        // itself (`invalid`) ends the wait at once.
        let error = match api.finish_connect(&id) {
            Ok(()) => return Ok(Output::Json(json!({ "service": id, "connected": true }))),
            Err(error) if error.kind == ErrorKind::Invalid => return Err(error.into()),
            Err(error) => error,
        };
        if Instant::now() >= deadline {
            return Err(CliError::timeout(format!(
                "no sign-in before the limit: {}. Run `{PROGRAM} service connect {id}` again.",
                error.message
            )));
        }
        std::thread::sleep(SIGN_IN_STEP);
    }
}

/// Opens `url` in the browser of the user, if the standard output is a terminal. A failure
/// changes nothing: the address is on the standard error.
fn open_in_browser(url: &str) {
    let command = if cfg!(target_os = "macos") {
        Some(("open", vec![url]))
    } else if cfg!(target_os = "windows") {
        Some(("rundll32", vec!["url.dll,FileProtocolHandler", url]))
    } else if cfg!(unix) {
        Some(("xdg-open", vec![url]))
    } else {
        None
    };
    if let Some((program, args)) = command {
        let _ = std::process::Command::new(program)
            .args(args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
}

/// The developer key of the standard input: a JSON object with `key` and `secret`, or the
/// key and the secret on two lines.
fn read_key(text: &str) -> CliResult<ServiceKey> {
    let trimmed = text.trim();
    if trimmed.starts_with('{') {
        let value: Value = serde_json::from_str(trimmed)
            .map_err(|e| CliError::usage(format!("the key is no JSON: {e}")))?;
        let field = |name: &str| value.get(name).and_then(Value::as_str).map(str::to_owned);
        return match (field("key"), field("secret")) {
            (Some(key), Some(secret)) => Ok(ServiceKey { key, secret }),
            _ => Err(CliError::usage("the JSON of the key needs key and secret")),
        };
    }
    let mut lines = trimmed.lines().map(str::trim).filter(|l| !l.is_empty());
    match (lines.next(), lines.next(), lines.next()) {
        (Some(key), Some(secret), None) => Ok(ServiceKey {
            key: key.to_owned(),
            secret: secret.to_owned(),
        }),
        _ => Err(CliError::usage(
            "give the key and the secret on the standard input: two lines, or {\"key\":...,\"secret\":...}",
        )),
    }
}

pub(crate) fn key(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let id = service(ctx)?;
    let api = ctx.api()?;
    if ctx.flag("--remove") {
        api.remove_service_key(&id)?;
        return Ok(Output::Json(json!({ "service": id, "key": "removed" })));
    }
    let key = read_key(&ctx.input()?)?;
    api.set_service_key(&id, &key)?;
    Ok(Output::Json(json!({ "service": id, "key": "saved" })))
}

pub(crate) fn disconnect(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let id = service(ctx)?;
    ctx.api()?.disconnect_service(&id)?;
    Ok(Output::Json(json!({ "service": id, "connected": false })))
}

pub(crate) fn history(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let id = service(ctx)?;
    let library = ctx.library()?;
    let limit = ctx.number::<u32>("--limit")?.unwrap_or(20);
    let peer = format!("service:{id}");
    let api = ctx.api()?;
    // The records of the library hold the devices too: ask for more, and keep the service.
    let mut asked = limit.saturating_mul(4).max(50);
    let records: Vec<Value> = loop {
        let all = api.recent_syncs(&library.id, asked)?;
        let of_service = all.iter().filter(|r| r.peer == peer);
        let found: Vec<Value> = of_service.take(limit as usize).map(json::value).collect();
        if found.len() >= limit as usize || all.len() < asked as usize {
            break found;
        }
        asked = asked.saturating_mul(2);
    };
    Ok(Output::List(Value::Array(records), &[""]))
}

#[cfg(test)]
#[path = "devices_tests.rs"]
mod tests;

/// `device import`. Without a KEY and without `--all`, it lists the books of the e-reader
/// that the library does not have (`Backend::device_import_books`). The e-reader is only
/// read. `not_imported` gives the books that did not come in, each with its reason, and
/// `stopped_by` the fault that ended the import: the books that were in by then stay.
pub(crate) fn import(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let device = device(ctx)?;
    let library = ctx.library()?;
    let action = ctx.value("--if-matched").map(add_action).transpose()?;
    let api = ctx.api()?;
    let list = api.device_import_books(&library.id, &device.mount_point)?;
    let mut keys = ctx.args_from(0).to_vec();
    if ctx.flag("--all") {
        if !keys.is_empty() {
            return Err(CliError::usage("give KEY or --all, not both"));
        }
        keys = list
            .books
            .iter()
            .filter(|b| b.cannot.is_none())
            .map(|b| b.key.clone())
            .collect();
    } else if keys.is_empty() {
        return Ok(Output::List(json::value(&list), &["/books"]));
    }
    if let Some(key) = keys
        .iter()
        .find(|k| list.books.iter().all(|b| b.key != **k))
    {
        return Err(CliError::not_found(format!(
            "no book {key} on the e-reader that the library does not have"
        )));
    }
    let mut done = api.import_device_books(&library.id, &device.mount_point, &keys)?;
    decide(api, &library.id, &mut done.report, action)?;
    let mut result = add_report(&done.report);
    result["not_imported"] = done
        .not_imported
        .iter()
        .map(|(title, reason)| json!({ "title": title, "reason": json::value(reason) }))
        .collect();
    result["stopped_by"] = json!(done.fault);
    Ok(Output::Json(result))
}
