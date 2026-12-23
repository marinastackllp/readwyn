//! `ryn-server`: the headless Readwyn server, for a machine without a display, for
//! example a Linux NAS or a home server.
//!
//! `ryn-server` (or `ryn-server run`) holds the libraries of its user and serves the
//! Readwyn apps through the socket and TCP, as the background server of a Mac does: it
//! takes the lock of the libraries in the same way, and waits for it. It has the same
//! routes and the same levels as the server of a Mac. Reader apps cannot use it yet: no
//! command turns on the catalogue or adds a reader app, and Settings does not show "Reader
//! apps" while the app shows another device.
//! - At its first start (no `server.json`), it listens on every network
//!   (`ListenAddress::AllNetworks`) on port 7313, because the server is for the other
//!   devices. At each start it sets `enabled: true`. A `server.json` that does not read or
//!   parse stays as it is: sharing is off, and `run` and `status` print the message.
//! - It keeps its secrets (the tokens of the reading services and its key,
//!   `server-identity`) in `secrets.json` in the app folder, mode `0600` (`FileSecrets`),
//!   because a machine without a display has no Secret Service.
//! - `StopServer` from a Readwyn app of the same user stops it with status 0.
//! - The control commands (`ryn-server help`) talk to the server that runs, through its
//!   socket, as its user. Without a server that runs, they say so and exit with status 1.
//! - A service manager runs it: the packages install the systemd unit
//!   `readwyn-server@.service` (`linux/server/readwyn-server@.service`).
//!   `sudo systemctl enable --now readwyn-server@USER` runs the server of USER from the
//!   start of the system, without a login. `Restart=on-failure` starts it again after a
//!   crash, 5 s later, not after `StopServer`.
//! - The packages (`tools/make-linux-packages server`, `linux/server/units.sh`) reload
//!   systemd, restart the servers that run after an update, and stop and disable every
//!   instance before a removal. A removal keeps the libraries.
//!
//! The other commands talk to the server that runs, through its Unix socket, as its
//! user. The owner pairs a device with a code:
//!
//! ```text
//! ryn-server code
//! ```
//!
//! | Command | Does |
//! |---|---|
//! | `run` | Runs the server. It is the command without arguments. |
//! | `code [guest\|reading\|admin]` | A new pairing code, with the level Read by default. |
//! | `status` | The state of the server: its addresses and its devices. |
//! | `devices` | The paired devices, the requests to pair with their pairing numbers, and the access requests. |
//! | `allow DEVICE [LEVEL]` | Allows a request to pair, with the level Read by default, or an access request, with the level that the device asks for: another LEVEL changes nothing. |
//! | `deny DEVICE` | Denies a request to pair or an access request. |
//! | `level DEVICE LEVEL` | Changes the level of a device. |
//! | `remove DEVICE` | Removes a device. |
//! | `listen all\|local [PORT]` | Listens on every network or on this machine only. |
//! | `version` | The version of Readwyn. |

#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{ApiError, ApiResult, Level, ListenAddress, ServerStatus};
use ryn_client::Identity;
use ryn_core::config::Paths;
use ryn_core::{Core, FileSecrets};
use ryn_server::{LibraryLock, Server, ServerConfig};

const USAGE: &str = "usage: ryn-server [run | code [guest|reading|admin] | status | devices | \
allow DEVICE [LEVEL] | deny DEVICE | level DEVICE LEVEL | remove DEVICE | \
listen all|local [PORT] | version]";

fn main() {
    let Some(home) = std::env::home_dir() else {
        fail("no home folder");
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The language of the messages of the server, before its first text. The server
    // draws nothing, so each language draws.
    ryn_text::set_language(ryn_core::languages::decide(&Paths::for_home(&home), |_| {
        true
    }));
    let command = args.first().map(String::as_str).unwrap_or("run");
    match command {
        "run" => serve(&home),
        "version" | "--version" => println!("ryn-server {}", env!("CARGO_PKG_VERSION")),
        "help" | "--help" | "-h" => println!("{USAGE}"),
        _ => {
            if let Err(error) = control(&home, command, &args[1..]) {
                fail(&error.message);
            }
        }
    }
}

fn fail(message: &str) -> ! {
    eprintln!("ryn-server: {message}");
    std::process::exit(1);
}

/// The core with the secrets in the file of the app folder.
fn core(home: &Path) -> Arc<Core> {
    let secrets = Arc::new(FileSecrets::new(Paths::for_home(home).secrets_file()));
    match Core::production_with_secrets(home, secrets) {
        Ok(core) => Arc::new(core),
        Err(error) => fail(&format!("cannot start: {}", error.message)),
    }
}

/// Writes `enabled: true` to `server.json`. At the first start (no file), the server
/// listens on every network. A file that does not read or parse stays as it is
/// ([`ServerConfig::read`]): `Server::with_lock` reads it again, runs with sharing off, and
/// gives its message in the status.
fn turn_on(app_support: &Path) -> ApiResult<()> {
    let missing = matches!(ServerConfig::file(app_support).try_exists(), Ok(false));
    let mut config = if missing {
        ServerConfig {
            listen: ListenAddress::AllNetworks,
            ..ServerConfig::default()
        }
    } else {
        match ServerConfig::read(app_support) {
            Ok(config) => config,
            Err(_) => return Ok(()),
        }
    };
    config.enabled = true;
    config.save(app_support)
}

/// One line for each network whose address another device can enter
/// (`ServerStatus::addresses`): "Ethernet · 192.168.1.20:7313".
fn network_lines(status: &ServerStatus) -> Vec<String> {
    status
        .networks
        .iter()
        .map(|network| (network, format!("{}:{}", network.ip, status.port)))
        .filter(|(_, address)| status.addresses.contains(address))
        .map(|(network, address)| format!("{} · {address}", network.name))
        .collect()
}

/// Runs the server until a service manager stops it. The server is for the other
/// devices: each start turns it on ([`turn_on`]).
fn serve(home: &Path) -> ! {
    let core = core(home);
    let app_support = core.paths().app_support.clone();
    if let Err(error) = turn_on(&app_support) {
        fail(&error.message);
    }
    // Another process can hold the libraries for a moment. The command host of
    // `readwyn-cli` holds them while commands come: the server asks it for them every 5 s,
    // as the background server of the app does.
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let mut asked: Option<Instant> = None;
    let lock = loop {
        match LibraryLock::try_take(&app_support) {
            Ok(Some(lock)) => break lock,
            Ok(None) => {
                if asked.is_none_or(|at| at.elapsed() >= Duration::from_secs(5)) {
                    asked = Some(Instant::now());
                    ryn_client::stop_command_host(&core, &identity);
                }
                std::thread::sleep(Duration::from_millis(500));
            }
            Err(error) => fail(&error.message),
        }
    };
    let server = match Server::with_lock(
        core.clone(),
        Arc::new(ryn_store::SystemClock),
        lock,
        ryn_server::config::mac_name(),
    ) {
        Ok(server) => server,
        Err(error) => fail(&error.message),
    };
    server.set_headless();
    if let Err(error) = server.start() {
        fail(&format!("cannot listen: {}", error.message));
    }
    // `StopServer` from a Readwyn app of this user: the server stops; the service
    // manager does not start it again after a clean exit.
    server.set_on_stop({
        let server = server.clone();
        move || {
            server.release();
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_millis(300));
                std::process::exit(0);
            });
        }
    });
    let status = server.status();
    println!(
        "Readwyn server {} is running: {}",
        env!("CARGO_PKG_VERSION"),
        status.summary()
    );
    for line in network_lines(&status) {
        println!("  {line}");
    }
    if let Some(error) = &status.listen_error {
        eprintln!("ryn-server: {error}");
    }
    loop {
        std::thread::park();
    }
}

fn control(home: &Path, command: &str, args: &[String]) -> ApiResult<()> {
    let core = core(home);
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let Some(server) = ryn_client::start::running_server(&core, &identity) else {
        fail("Readwyn server is not running. Start it with: systemctl start readwyn-server@$USER");
    };
    let arg = |i: usize| -> &str {
        args.get(i)
            .map(String::as_str)
            .unwrap_or_else(|| fail(USAGE))
    };
    let level_or = |i: usize, default: Level| -> Level {
        args.get(i).map_or(default, |text| {
            text.parse()
                .unwrap_or_else(|_| fail(&format!("no level {text}: guest, reading, or admin")))
        })
    };
    match command {
        "code" => {
            let code = server.new_pairing_code(level_or(0, Level::Reading))?;
            println!("{}", code.code);
            println!(
                "The code gives the level {}. It works once, for 10 minutes.",
                code.level.label()
            );
        }
        "status" => {
            let status = server.server_status()?;
            println!("{}", status.summary());
            for line in network_lines(&status) {
                println!("{line}");
            }
            if let Some(error) = &status.listen_error {
                println!("{error}");
            }
        }
        "devices" => {
            let macs = server.connected_macs()?;
            for mac in &macs.macs {
                println!("{}\t{}\t{}", mac.id, mac.level.label(), mac.name);
            }
            for request in &macs.requests {
                println!(
                    "{}\tasks to connect\t{}\tpairing number {}",
                    request.id,
                    request.name,
                    request.grouped_number()
                );
            }
            for request in &macs.access_requests {
                println!(
                    "{}\tasks for {} access\t{}",
                    request.id,
                    request.level.label(),
                    request.name
                );
            }
        }
        // A paired device that asks for a higher level has an access request; another
        // device has a request to pair.
        "allow" | "deny" => {
            let allow = command == "allow";
            let device = arg(0);
            // The answer goes to the request that `devices` lists now: its level and its
            // time `at`. The server refuses it if another request replaced it since.
            let macs = server.connected_macs()?;
            if let Some(request) = macs.access_requests.iter().find(|r| r.id == device) {
                let asked = request.level;
                let typed = if allow { level_or(1, asked) } else { asked };
                if typed != asked {
                    fail(&format!(
                        "the device asks for the level {}. To give it another level, run: \
                         ryn-server level {device} {}",
                        asked.as_str(),
                        typed.as_str()
                    ));
                }
                server.answer_access_request(device, allow, asked, request.at)?;
            } else if let Some(request) = macs.requests.iter().find(|r| r.id == device) {
                server.answer_request(device, request.at, allow, level_or(1, Level::Reading))?;
            } else {
                return Err(ApiError::not_found("The request is no longer open."));
            }
        }
        "level" => server.set_mac_level(arg(0), level_or(1, Level::Reading))?,
        "remove" => server.remove_mac(arg(0))?,
        "listen" => {
            let address = match arg(0) {
                "all" => ListenAddress::AllNetworks,
                "local" => ListenAddress::ThisMac,
                other => fail(&format!("listen {other}: all or local")),
            };
            let port = match args.get(1) {
                Some(text) => text
                    .parse()
                    .unwrap_or_else(|_| fail(&format!("no port {text}"))),
                None => server.server_status()?.port,
            };
            server.set_listen(address, port)?;
            println!("{}", server.server_status()?.summary());
        }
        _ => fail(USAGE),
    }
    Ok(())
}

#[cfg(test)]
#[path = "start_keeps_settings_that_do_not_read_tests.rs"]
mod start_keeps_settings_that_do_not_read_tests;
