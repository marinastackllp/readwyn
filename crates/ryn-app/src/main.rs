//! The Readwyn app. It builds the business logic and hands it to the UI.
//!
//! `readwyn` runs the app. The app shows the libraries of the server of this Mac: the
//! background server if it runs (Readwyn server is on), else the app holds the
//! libraries itself. `readwyn --server` runs the background server (see `agent`).
//! `readwyn-cli` (a link to `readwyn`) and `readwyn --cli` run the command-line program
//! (`ryn_cli`, `docs/engine/cli.md`), and `readwyn --cli-host` runs its command host.

#![cfg_attr(not(test), warn(clippy::unwrap_used))]
// A release build of Windows opens no console window: the app and the background server
// (`--server`) are programs of the desktop. A debug build keeps the console for its log.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod agent;
#[cfg(windows)]
mod instance;
mod logger;
mod login_item;
mod server_log;
mod start_failure;

use std::path::Path;
use std::sync::Arc;

use ryn_client::{Client, Identity};
use ryn_core::{Core, system_secrets};

fn main() {
    // The command-line program prints to the terminal and opens no window. It comes first:
    // it writes no log of the app and no crash report for the card of the app.
    let args: Vec<String> = std::env::args().collect();
    // The command host of `readwyn-cli` (`docs/engine/cli.md`, "The command host"): it holds
    // the libraries for the commands, without a window. It comes before the check of the
    // name: on macOS a command started through the link `readwyn-cli` starts it.
    if ryn_cli::host::wanted(&args) {
        logger::install();
        let Some(home) = std::env::home_dir() else {
            std::process::exit(1);
        };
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
    let server = std::env::args().any(|a| a == "--server");
    // The background server has no terminal: its errors go to `server.log`.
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
    let args: Vec<String> = std::env::args().collect();
    let cwd = std::env::current_dir().unwrap_or_default();
    let urls = urls_to_open(&args, &cwd);
    if hand_over(&urls, &core, &identity) {
        return;
    }
    ryn_ui::OPEN_URLS.lock().extend(urls);
    // The copies of the book files of an earlier run: a crash or a quit left them.
    core.clear_opened_files();
    // The app holds the sessions with the e-readers that connect over MTP
    // (`docs/devices/kindle.md`, "Kindles that connect over MTP").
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
    // A background server of another build, for example of the build before an update,
    // starts again with the binary of this build (`docs/engine/server.md`, "Versions"). If
    // it does not start, the app holds the libraries, and Settings › Other devices says so.
    if let Err(error) = client.restart_server_of_another_build() {
        eprintln!("readwyn: {error}");
    }
    ryn_ui::run(Arc::new(client), start_failure::fail);
}

/// Chooses the language of the app and of the background server before their first text
/// (`docs/ui/text.md`, "The language of the app"). A language whose script has neither a
/// Readwyn font nor a font of the system gives English. The background server takes the
/// language at its own start: after "Restart now", the app starts in the new language at
/// once, and the background server at its next start (a login, or Readwyn server off and
/// on).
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

/// Writes a report of a panic that closes the app or the background server, for the card of
/// the next start (`crates/ryn-platform/src/crash.rs`, `install`).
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
}

/// A second start of the app on Linux hands its files and links to the app that runs, and
/// ends. The server of this computer carries them: the window reads them with its status
/// (`docs/platforms/linux.md`, "A book file from the file manager"). macOS has one app: it gives the
/// files to the app that runs.
///
/// The start finds the app in `/proc`, as the background server does (`docs/engine/server.md`,
/// "The background server on Linux"), and connects to the socket of the server of this
/// computer: the server in the app, or the background server. `Call::ShowUrls` sets
/// `ServerStatus::show`. The window reads it at its check every 2 s, so the file opens
/// within 2 s. If no app runs, or if the socket does not answer, the start opens its own
/// window.
#[cfg(target_os = "linux")]
fn hand_over(urls: &[String], core: &Arc<Core>, identity: &Identity) -> bool {
    if urls.is_empty() || !agent::app_runs() {
        return false;
    }
    ryn_client::running_server(core, identity).is_some_and(|server| server.show_urls(urls).is_ok())
}

/// A second start of the app on Windows hands its files and links to the app that runs, and
/// ends. Without a file or a link, it hands `readwyn://`: the app that runs comes to the front.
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

/// What the app opens at launch: each URL after `--open` (the menu bar icon and the tray
/// icon start the app with `--open readwyn://server`, and the background server with the
/// book files that the system gave it), and each other argument: a `readwyn://` link or a
/// file, as a URL or as a path. On Linux, the desktop starts `readwyn URL...`
/// (`Exec=readwyn %U` of `linux/app/com.readwyn.Readwyn.desktop`).
fn urls_to_open(args: &[String], cwd: &Path) -> Vec<String> {
    let mut urls = Vec::new();
    let mut rest = args.iter().skip(1);
    while let Some(arg) = rest.next() {
        if arg == "--open" {
            urls.extend(rest.next().cloned());
        } else if arg.starts_with("readwyn://") || arg.starts_with("file://") {
            urls.push(arg.clone());
        } else if !arg.starts_with('-') {
            urls.push(ryn_api::file_url(&cwd.join(arg)));
        }
    }
    urls
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
