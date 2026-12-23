//! The commands of the state, the stats, the jobs and the import, the e-readers, the reading
//! services, Library health, Readwyn server, and the app.

use std::path::PathBuf;

use ryn_api::{
    ApiError, BookLink, DeviceInfo, ErrorKind, ImportInto, JobId, Level, StatsQuery, StatsRange,
    StatsScope, Timestamp,
};
use serde_json::{Value, json};

use crate::commands::Ctx;
use crate::{CliError, CliResult, Output, PROGRAM, books, json};

/// `version`. It runs without the libraries.
pub(crate) fn version(_: &mut Ctx<'_>) -> CliResult<Output> {
    Ok(Output::Json(
        json!({ "version": env!("CARGO_PKG_VERSION") }),
    ))
}

/// `status`. `holder` is `app` if the app or the background server holds the libraries,
/// `command-host` if the command host holds them. `command_host_pid` gives the process ID
/// of the command host, else `null`.
pub(crate) fn status(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let libraries: Vec<Value> = api.libraries()?.iter().map(json::library).collect();
    Ok(Output::Json(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "holder": ctx.env.holder.name(),
        "command_host_pid": ctx.env.holder.pid(),
        "connection": json::value(&api.connection()?),
        "libraries": libraries,
    })))
}

pub(crate) fn host_stop(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let stop = ctx.env.stop_host.as_ref().ok_or_else(|| {
        CliError::from(ryn_api::ApiError::other(
            "this program cannot reach the command host",
        ))
    })?;
    Ok(Output::Json(json!({ "stopped": stop()? })))
}

pub(crate) fn open(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let book = ctx.book(0)?;
    // A book that is not there is an error here, before the app comes to the front.
    ctx.api()?.book_file(&library.id, book)?;
    let link = BookLink {
        library: library.id,
        book,
    };
    let show = ctx.env.show.as_ref().ok_or_else(|| {
        CliError::from(ryn_api::ApiError::other(
            "this program cannot start the app",
        ))
    })?;
    show(&[link.url()])?;
    Ok(Output::Json(json!({ "opened": book.0 })))
}

fn range(text: &str) -> CliResult<StatsRange> {
    Ok(match text {
        "week" => StatsRange::Week,
        "month" => StatsRange::Month,
        "year" => StatsRange::Year,
        "all" => StatsRange::AllTime,
        _ => {
            return Err(CliError::usage(format!(
                "no range {text}: week, month, year, or all"
            )));
        }
    })
}

fn scope(ctx: &Ctx<'_>) -> CliResult<StatsScope> {
    Ok(if ctx.flag("--all-libraries") {
        StatsScope::All
    } else {
        StatsScope::Library(ctx.library()?.id)
    })
}

pub(crate) fn stats(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let query = StatsQuery {
        scope: scope(ctx)?,
        range: range(ctx.value("--range").unwrap_or("month"))?,
        day: None,
        zone: None,
        years_of: None,
    };
    let stats = ctx.api()?.reading_stats(&query)?;
    Ok(Output::Json(json::value(&stats)))
}

/// The year of `now` on this computer. `offset_at` is [`ryn_api::local_offset`].
fn this_year(now: Timestamp, offset_at: impl Fn(i64) -> i64) -> i32 {
    let utc = now.0.div_euclid(1000);
    let local = Timestamp::from_seconds(utc + offset_at(utc));
    local.to_datetime().year()
}

pub(crate) fn year_review(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let year = match ctx.opt_arg(0) {
        Some(text) => text
            .parse()
            .map_err(|_| CliError::usage(format!("{text} is not a year")))?,
        None => this_year(Timestamp::now(), ryn_api::local_offset),
    };
    let query = StatsQuery {
        scope: scope(ctx)?,
        range: StatsRange::Year,
        day: None,
        zone: None,
        years_of: None,
    };
    let review = ctx.api()?.year_review(&query, year)?;
    Ok(Output::Json(json::value(&review)))
}

pub(crate) fn jobs(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    Ok(Output::List(json::value(&ctx.api()?.jobs()?), &[""]))
}

pub(crate) fn job_id(text: &str) -> CliResult<JobId> {
    text.parse().map(JobId).map_err(|_| {
        CliError::usage(format!(
            "{text} is not a job ID. `{PROGRAM} jobs` lists them."
        ))
    })
}

pub(crate) fn job_wait(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let job = ctx.wait_job(job_id(ctx.arg(0))?)?;
    Ok(Output::Json(json::value(&job)))
}

pub(crate) fn job_stop(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let id = job_id(ctx.arg(0))?;
    ctx.api()?.stop_job(id)?;
    Ok(Output::Json(json!({ "stopped": id.0 })))
}

/// The calibre library folder of the command. In the App Sandbox, the process that holds
/// the libraries reads it through the folders that the user allowed: a folder that the
/// sandbox refuses fails here with a message that names it.
fn calibre_source(ctx: &Ctx<'_>) -> CliResult<Option<PathBuf>> {
    let Some(folder) = ctx.opt_arg(0).map(books::absolute) else {
        return Ok(None);
    };
    crate::user_files::open(&folder);
    if let Err(error) = std::fs::read_dir(&folder)
        && let Some(message) = crate::user_files::refused(&folder, &error)
    {
        return Err(ApiError::new(ErrorKind::Io, message).into());
    }
    Ok(Some(folder))
}

/// `calibre scan`. `in_library` of each calibre book tells whether the library of the
/// command has it already, by the match of "Import from calibre".
pub(crate) fn calibre_scan(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let library = ctx.library()?;
    let scan = api.scan_calibre(calibre_source(ctx)?)?;
    // A match with the books of the library: "Import from calibre" of the app skips them.
    let matches = if scan.list.is_empty() {
        Vec::new()
    } else {
        api.calibre_matches(&library.id, &scan.list)?
    };
    let list: Vec<Value> = scan
        .list
        .iter()
        .enumerate()
        .map(|(index, book)| {
            json!({
                "id": book.id.0,
                "title": book.title,
                "authors": book.authors,
                "in_library": matches.get(index).copied().unwrap_or(false),
            })
        })
        .collect();
    Ok(Output::List(
        json!({
            "source": scan.source,
            "books": scan.books,
            "bytes": scan.bytes,
            "seconds": scan.seconds,
            "library": { "id": library.id, "name": library.name },
            "books_in_library": matches.iter().filter(|m| **m).count(),
            "list": list,
        }),
        &["/list"],
    ))
}

/// `import calibre`. The name of the new library is the name that the import sheet gives
/// (`ryn_view::import::free_library_name`).
pub(crate) fn import_calibre(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let source = calibre_source(ctx)?;
    let libraries = api.libraries()?;
    let into = match (ctx.value("--into"), ctx.value("--new-library")) {
        (Some(_), Some(_)) => {
            return Err(CliError::usage("give --into or --new-library, not both"));
        }
        (Some(library), None) => {
            let library = books::find_library(&libraries, library)?;
            if api.library_stats(&library.id)?.had_books {
                return Err(CliError::usage(format!(
                    "the library {} had books: --into takes a library that has never had a book. \
                     Import into a new library with --new-library NAME.",
                    library.name
                )));
            }
            ImportInto::Library(library.id)
        }
        (None, Some(name)) => ImportInto::NewLibrary(name.trim().to_owned()),
        (None, None) => {
            let folder = source
                .clone()
                .unwrap_or_else(|| api.default_calibre_library());
            let name = ryn_api::import_library_name(&folder);
            ImportInto::NewLibrary(ryn_view::import::free_library_name(&name, &libraries))
        }
    };
    let job = api.start_import(source, &into, &[])?;
    ctx.job_result(job)
}

fn device_json(device: &DeviceInfo) -> Value {
    json!({
        "name": device.name,
        "kind": json::value(&device.kind),
        "folder": device.mount_point,
        "model": device.model,
        "firmware": device.firmware,
        "key": device.key,
        "books": device.book_count,
        "free_bytes": device.free_bytes,
        "capacity_bytes": device.capacity_bytes,
        "needs_access": device.needs_access,
    })
}

pub(crate) fn devices(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let api = ctx.api()?;
    let connected: Vec<Value> = api.detect_devices()?.iter().map(device_json).collect();
    let known = api.known_devices()?;
    Ok(Output::List(
        json!({ "connected": connected, "known": json::value(&known) }),
        &["/connected", "/known"],
    ))
}

/// The e-reader of `--device`, else the first one that is connected.
pub(crate) fn device(ctx: &Ctx<'_>) -> CliResult<DeviceInfo> {
    let devices = ctx.api()?.detect_devices()?;
    let wanted = ctx.value("--device");
    let found = devices
        .into_iter()
        .find(|d| wanted.is_none_or(|w| d.mount_point == books::absolute(w)));
    found.ok_or_else(|| match wanted {
        Some(folder) => CliError::not_found(format!("no e-reader is mounted at {folder}")),
        None => CliError::not_found("no e-reader is connected"),
    })
}

pub(crate) fn device_books(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let device = device(ctx)?;
    let library = ctx.library()?;
    let contents = ctx
        .api()?
        .mounted_device_books(&library.id, &device.mount_point)?;
    Ok(Output::List(
        json::value(&contents),
        &["/in_library", "/not_in_library"],
    ))
}

pub(crate) fn device_send(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let device = device(ctx)?;
    let library = ctx.library()?;
    let books = ctx.books_from(0)?;
    let api = ctx.api()?;
    let report = api.send_to_mounted_device(&library.id, &books, &device.mount_point)?;
    Ok(Output::Json(json!({
        "copied": report.copied.iter().map(|b| b.0).collect::<Vec<_>>(),
        "already_on_device": report.already_on_device.iter().map(|b| b.0).collect::<Vec<_>>(),
        "skipped": report.skipped.iter()
            .map(|(b, why)| json!({ "book": b.0, "reason": why }))
            .collect::<Vec<_>>(),
    })))
}

pub(crate) fn device_eject(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let device = device(ctx)?;
    ctx.api()?.eject_device(&device.mount_point)?;
    Ok(Output::Json(json!({ "ejected": device.mount_point })))
}

pub(crate) fn services(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    Ok(Output::List(json::value(&ctx.api()?.services()?), &[""]))
}

/// `service sync`. With `--apply`, it sends the changes that start with a tick
/// (`ServiceSyncPreview::picked`), in both directions: it has no tabs. Without `--apply`,
/// it prints the preview.
pub(crate) fn service_sync(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let library = ctx.library()?;
    let service = ctx.arg(0);
    let api = ctx.api()?;
    let preview = api.preview_service_sync(&library.id, service)?;
    if !ctx.flag("--apply") {
        return Ok(Output::Json(
            json!({ "applied": false, "preview": json::value(&preview) }),
        ));
    }
    let report = api.sync_service(&library.id, service, &preview.picked())?;
    Ok(Output::Json(
        json!({ "applied": true, "report": json::value(&report) }),
    ))
}

pub(crate) fn server_status(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    Ok(Output::Json(json::value(&ctx.api()?.server_status()?)))
}

pub(crate) fn server_code(ctx: &mut Ctx<'_>) -> CliResult<Output> {
    let level: Level = match ctx.opt_arg(0) {
        Some(text) => text
            .parse()
            .map_err(|_| CliError::usage(format!("no level {text}: guest, reading, or admin")))?,
        None => Level::Reading,
    };
    let code = ctx.api()?.new_pairing_code(level)?;
    Ok(Output::Json(json::value(&code)))
}

#[cfg(test)]
#[path = "other_tests.rs"]
mod tests;
