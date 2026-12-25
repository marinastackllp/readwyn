//! A secret never comes from an argument: an argument shows in the list of processes and in the
//! history of the shell.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

use ryn_api::calls::Backend;
use ryn_api::{
    ApiError, DeviceInfo, DeviceKind, ErrorKind, KnownDevice, ServiceKey, SyncChoices,
    SyncDirection, SyncRow,
};
use serde_json::{Value, json};

use crate::books::{add_action, add_report, decide};
use crate::commands::Ctx;
use crate::other::device;
use crate::{CliError, CliResult, Output, PROGRAM, json, reached};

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
    let folder = crate::books::absolute(wanted);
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
                .find(|d| d.connected.as_ref() == Some(&folder))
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

/// After a change is applied, the number of a row names another row, so the number is no ID.
fn row_id(row: &SyncRow, direction: SyncDirection, merge: bool) -> String {
    let mut hasher = DefaultHasher::new();
    (direction, merge, row.book, &row.item).hash(&mut hasher);
    format!("{:012x}", hasher.finish() >> 16)
}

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

/// No command reaches an e-reader over MTP: only the process of the app opens one.
fn needs_the_app(api: &dyn Backend, backup: &str) -> CliResult<bool> {
    let backups = api.device_backups()?;
    let Some(backup) = backups.into_iter().find(|b| b.name == backup) else {
        return Ok(false);
    };
    let is_other = |drive: &DeviceInfo| {
        let id = drive.id.as_deref().and_then(ryn_api::backup_device);
        drive.kind != backup.kind
            || (id.is_some() && backup.device.is_some() && id != backup.device)
    };
    Ok(backup.kind != DeviceKind::Kobo && api.detect_devices()?.iter().all(is_other))
}

pub(crate) fn restore(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let backup = ctx.arg(0).to_owned();
    if needs_the_app(ctx.api()?, &backup)? {
        return Err(ApiError::invalid(format!(
            "no e-reader for the backup {backup} is connected as a drive. `{PROGRAM}` does not reach an e-reader that connects over MTP (a newer Kindle, or a Tolino with Android): use Settings > E-readers in the app for this device"
        ))
        .into());
    }
    let device = device(ctx)?;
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

pub(crate) fn switch(ctx: &Ctx<'_>, name: &str) -> CliResult<Option<bool>> {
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

pub(crate) fn service(ctx: &Ctx<'_>) -> CliResult<String> {
    let wanted = ctx.arg(0);
    let api = ctx.api()?;
    let services = reached(api, api.services())?;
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

const SIGN_IN_WAIT: Duration = Duration::from_secs(300);
const SIGN_IN_STEP: Duration = Duration::from_secs(2);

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
    let deadline = ctx
        .deadline()?
        .unwrap_or_else(|| Instant::now() + SIGN_IN_WAIT);
    loop {
        // Until the sign-in, the service refuses the exchange.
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
    // The records of the library hold the devices too: ask for more.
    let mut asked = limit.saturating_mul(4).max(50);
    let records: Vec<Value> = loop {
        let all = reached(api, api.recent_syncs(&library.id, asked))?;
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
