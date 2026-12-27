//! Makes the book list of Readwyn Classics with its files (`build`), and publishes them on the
//! download server (`upload`).

mod access;
mod bucket;
mod build;
mod layout;
mod upload;

#[cfg(test)]
#[path = "main_support_tests.rs"]
mod support;

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use ryn_http::{SystemPaceClock, UreqClient};

use crate::layout::Layout;

const USAGE: &str =
    "usage: ryn-publish-books build LIST OUT | ryn-publish-books upload OUT [--remove-entries]";

/// For the upload of an EPUB file of some 50 MB on a slow line.
const REQUEST_LIMIT: Duration = Duration::from_secs(15 * 60);

fn run_build(list: &Path, out: &Path) -> Result<(), String> {
    let entries = build::build(&Layout::of_the_app()?, list, out).map_err(|e| e.to_string())?;
    for entry in entries.iter().filter(|entry| entry.year.is_none()) {
        eprintln!("note: \"{}\" has no year (`dc:date`)", entry.title);
    }
    println!("{} books in {}", entries.len(), out.display());
    Ok(())
}

fn run_upload(out: &Path, may_remove: bool) -> Result<(), String> {
    let layout = Layout::of_the_app()?;
    let entries = upload::read_out(&layout, out)?;
    let access = access::of_the_stack(&ryn_test_rules::tree::tool_root())?;
    let http = UreqClient::with_request_limit(REQUEST_LIMIT);
    let bucket = bucket::Bucket::new(&http, &SystemPaceClock, access);
    let upload = upload::Upload {
        layout: &layout,
        bucket: &bucket,
        web: &http,
        clock: &SystemPaceClock,
        today: ryn_api::Timestamp::now().date_string(),
        may_remove,
    };
    upload.run(out, entries, &mut |line| println!("{line}"))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let result = match args.as_slice() {
        ["build", list, out] => run_build(Path::new(list), Path::new(out)),
        ["upload", out] => run_upload(Path::new(out), false),
        ["upload", out, "--remove-entries"] | ["upload", "--remove-entries", out] => {
            run_upload(Path::new(out), true)
        }
        _ => Err(USAGE.to_owned()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ryn-publish-books: {e}");
            ExitCode::FAILURE
        }
    }
}
