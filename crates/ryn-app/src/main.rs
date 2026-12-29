//! The Readwyn app. It builds the business logic and hands it to the UI.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod agent;
#[cfg(windows)]
mod instance;
mod logger;
mod login_item;
#[cfg(target_os = "linux")]
mod notification_linux;
mod server_log;
mod start_failure;
#[cfg(any(windows, test))]
mod tray;

use std::ffi::OsString;
use std::path::Path;
use std::sync::Arc;

use ryn_client::{Client, Identity};
use ryn_core::{Core, system_secrets};

fn main() {
    let args: Vec<OsString> = std::env::args_os().collect();
    ryn_formats::svg::process::start(&args);
    // The command-line program comes first: it writes no log of the app and no crash report for the
    // card of the app.
    #[cfg(target_os = "linux")]
    start_failure::show_if_wanted(&args);
    // Before the check of the name: on macOS a command started through the link `readwyn-cli`
    // starts the command host.
    if ryn_cli::host::wanted(&args) {
        logger::install();
        let Some(home) = std::env::home_dir() else {
            std::process::exit(1);
        };
        choose_language(&ryn_core::config::Paths::for_home(&home));
        std::process::exit(ryn_cli::host::run(&home));
    }
    if ryn_cli::wanted(&args) {
        std::process::exit(ryn_cli::main(args, Arc::new(login_item::LoginItem)));
    }
    logger::install();
    let Some(home) = std::env::home_dir() else {
        eprintln!("readwyn: no home folder");
        std::process::exit(1);
    };
    let paths = ryn_core::config::Paths::for_home(&home);
    let server = args.iter().any(|a| a == "--server");
    if server {
        server_log::redirect_stderr(&paths.app_support);
    }
    install_panic_hook(&paths, server);
    choose_language(&paths);
    if server {
        agent::run(&home);
    }
    ryn_ui::library3d::set_light_cache(paths.light_cache());
    let core = match Core::production(&home) {
        Ok(core) => Arc::new(core),
        Err(error) => start_failure::fail(&error.message),
    };
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let cwd = std::env::current_dir().unwrap_or_default();
    let urls = urls_to_open(&args, &cwd);
    if hand_over(&urls, &core, &identity) {
        return;
    }
    ryn_ui::OPEN_URLS.lock().extend(urls);
    core.clear_opened_files();
    core.use_usb_for_mtp();
    let host = match ryn_client::host_of_this_mac(&core, &identity, &login_item::LoginItem) {
        Ok(host) => host,
        Err(error) => start_failure::fail(&error.message),
    };
    let client = Client::new(
        core,
        host,
        identity,
        system_secrets(&paths),
        Arc::new(login_item::LoginItem),
    );
    if let Err(error) = client.restart_server_of_another_build() {
        eprintln!("readwyn: {error}");
    }
    let client = Arc::new(client);
    if let Err(error) = client.start_book_downloads_of_last_run() {
        log::warn!("the book downloads do not go on: {error}");
    }
    ryn_ui::run(client, start_failure::fail);
    #[cfg(target_os = "linux")]
    end_without_exit_handlers();
}

/// `exit` and the end of `main` run the C++ destructors of ONNX Runtime while a stopped voice can
/// still load its model on another thread: that thread then crashes the process.
#[cfg(target_os = "linux")]
fn end_without_exit_handlers() -> ! {
    // SAFETY: `_exit` takes a status and only ends the process.
    unsafe { libc::_exit(0) }
}

/// Call it before the first text of the process.
fn choose_language(paths: &ryn_core::config::Paths) {
    let decision = ryn_core::languages::decide(paths, |language| {
        ryn_text::Script::of_language(language).is_none_or(|script| {
            ryn_core::script_fonts::ready(paths, script)
                || ryn_ui::languages::system_fonts::system_font(script).is_some()
        })
    });
    ryn_core::languages::use_in_process(&decision.language);
    ryn_text::set_language(decision);
}

fn install_panic_hook(paths: &ryn_core::config::Paths, server: bool) {
    let (_, build) = ryn_ui::about::bundle_version();
    ryn_core::crash::install(
        paths,
        ryn_core::crash::About {
            process: if server { "server" } else { "app" },
            version: ryn_core::updates::VERSION,
            build,
            image: ryn_core::crash::main_image(),
        },
    );
    #[cfg(target_os = "linux")]
    ryn_ui::report_no_end_of_display();
}

#[cfg(target_os = "linux")]
fn hand_over(urls: &[String], core: &Arc<Core>, identity: &Identity) -> bool {
    if urls.is_empty() || !agent::older_app_runs() {
        return false;
    }
    ryn_client::running_server(core, identity).is_some_and(|server| server.show_urls(urls).is_ok())
}

#[cfg(windows)]
fn hand_over(urls: &[String], core: &Arc<Core>, identity: &Identity) -> bool {
    if !instance::another_runs() {
        return false;
    }
    instance::allow_foreground();
    let front = ["readwyn://".to_owned()];
    let urls = if urls.is_empty() { &front[..] } else { urls };
    ryn_client::running_server(core, identity).is_some_and(|server| server.show_urls(urls).is_ok())
}

#[cfg(not(any(target_os = "linux", windows)))]
fn hand_over(_: &[String], _: &Arc<Core>, _: &Identity) -> bool {
    false
}

fn urls_to_open(args: &[OsString], cwd: &Path) -> Vec<String> {
    let mut urls = Vec::new();
    let mut rest = args.iter().skip(1);
    while let Some(arg) = rest.next() {
        if arg == "--open" {
            urls.extend(rest.next().and_then(|url| url.to_str()).map(str::to_owned));
        } else if let Some(url) = arg.to_str().filter(|text| is_url(text)) {
            urls.push(url.to_owned());
        } else if !arg.as_encoded_bytes().starts_with(b"-") {
            urls.push(ryn_api::file_url(&cwd.join(arg)));
        }
    }
    urls
}

fn is_url(text: &str) -> bool {
    text.starts_with("readwyn://") || text.starts_with("file://")
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
