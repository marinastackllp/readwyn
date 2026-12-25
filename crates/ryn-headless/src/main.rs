//! `ryn-server`: the headless Readwyn server, for a machine without a display, for example a Linux
//! NAS or a home server.
//! It keeps its secrets in a file (`FileSecrets`), because a machine without a display has no
//! Secret Service.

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
allow DEVICE LEVEL | allow DEVICE NUMBER [LEVEL] | deny DEVICE | level DEVICE LEVEL | \
guests [status|progress|rating on|off] | remove DEVICE | listen all|local [PORT] | version]";

fn main() {
    ryn_formats::svg::process::start(&std::env::args_os().collect::<Vec<_>>());
    let Some(home) = std::env::home_dir() else {
        fail("no home folder");
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Before the first text of the server. The server draws nothing, so each language draws.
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

fn core(paths: Paths) -> Arc<Core> {
    let secrets = Arc::new(FileSecrets::new(paths.secrets_file()));
    match Core::production_with_secrets(paths, secrets) {
        Ok(core) => Arc::new(core),
        Err(error) => fail(&format!("cannot start: {}", error.message)),
    }
}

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

fn network_lines(status: &ServerStatus) -> Vec<String> {
    if status.enabled && status.listen == ListenAddress::ThisMac && status.listen_error.is_none() {
        return vec![status.listen_label()];
    }
    status
        .networks
        .iter()
        .map(|network| (network, format!("{}:{}", network.ip, status.port)))
        .filter(|(_, address)| status.addresses.contains(address))
        .map(|(network, address)| format!("{} · {address}", network.name))
        .collect()
}

fn serve(home: &Path) -> ! {
    let core = core(Paths::for_home(home));
    let app_support = core.paths().app_support.clone();
    if let Err(error) = turn_on(&app_support) {
        fail(&error.message);
    }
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
    // The service manager does not start the server again after a clean exit.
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

fn not_running(places: &[Paths]) -> ! {
    let mut folders: Vec<String> = places
        .iter()
        .map(|paths| paths.app_support.display().to_string())
        .collect();
    folders.dedup();
    fail(&format!(
        "Readwyn server is not running: no server uses {}. Start it with: \
         systemctl start readwyn-server@$USER",
        folders.join(" or ")
    ));
}

fn control(home: &Path, command: &str, args: &[String]) -> ApiResult<()> {
    let places = [Paths::for_home(home), Paths::default_for_home(home)];
    let Some(paths) = places
        .iter()
        .find(|paths| ryn_client::start::server_answers(&paths.app_support))
    else {
        not_running(&places);
    };
    let core = core(paths.clone());
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: ryn_server::config::mac_name(),
    };
    let Some(server) = ryn_client::find_running_server(&core, &identity)? else {
        not_running(&places);
    };
    let arg = |i: usize| -> &str {
        args.get(i)
            .map(String::as_str)
            .unwrap_or_else(|| fail(USAGE))
    };
    let level = |text: &str| -> Level {
        text.parse()
            .unwrap_or_else(|_| fail(&format!("no level {text}: guest, reading, or admin")))
    };
    let level_or = |i: usize, default: Level| args.get(i).map_or(default, |text| level(text));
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
        "allow" => {
            let device = arg(0);
            // `devices` prints the number in two groups of digits.
            let digits = |text: &&String| text.chars().all(|c| c.is_ascii_digit() || c == ' ');
            let groups = args[1..].iter().take_while(digits).count();
            let number: String = args[1..=groups].concat();
            let typed = args.get(1 + groups).map(|text| level(text));
            let macs = server.connected_macs()?;
            let access = macs.access_requests.iter().find(|r| r.id == device);
            if let Some(request) = access.filter(|_| number.is_empty()) {
                let asked = request.level;
                let Some(typed) = typed else {
                    fail(&format!(
                        "the device asks for the level {}. To allow it, name the level: \
                         ryn-server allow {device} LEVEL",
                        asked.as_str()
                    ));
                };
                if typed != asked {
                    fail(&format!(
                        "the device asks for the level {}. To give it another level, run: \
                         ryn-server level {device} {}",
                        asked.as_str(),
                        typed.as_str()
                    ));
                }
                server.answer_access_request(device, true, asked, request.at)?;
            } else if let Some(request) = macs.requests.iter().find(|r| r.id == device) {
                if number.is_empty() {
                    fail(&format!(
                        "the device is new. Give the pairing number that the device shows: \
                         ryn-server allow {device} NUMBER"
                    ));
                }
                if !request.has_number(&number) {
                    fail(
                        "the request has another pairing number. Allow it only if the device \
                         shows the same number as ryn-server devices",
                    );
                }
                let level = typed.unwrap_or(Level::Reading);
                server.answer_request(device, request.at, true, level)?;
            } else if access.is_some() {
                fail(&format!(
                    "the device is paired, so its request has no number. To allow it, name only \
                     the level: ryn-server allow {device} LEVEL"
                ));
            } else {
                return Err(ApiError::not_found("The request is no longer open."));
            }
        }
        "deny" => {
            let device = arg(0);
            let macs = server.connected_macs()?;
            if let Some(request) = macs.access_requests.iter().find(|r| r.id == device) {
                server.answer_access_request(device, false, request.level, request.at)?;
            } else if let Some(request) = macs.requests.iter().find(|r| r.id == device) {
                server.answer_request(device, request.at, false, Level::Reading)?;
            } else {
                return Err(ApiError::not_found("The request is no longer open."));
            }
        }
        "level" => server.set_mac_level(arg(0), level(arg(1)))?,
        "guests" => {
            let mut sees = server.server_status()?.guest_sees;
            if let Some(value) = args.first() {
                let on = match arg(1) {
                    "on" => true,
                    "off" => false,
                    other => fail(&format!("guests {value} {other}: on or off")),
                };
                match value.as_str() {
                    "status" => sees.status = on,
                    "progress" => sees.progress = on,
                    "rating" => sees.rating = on,
                    other => fail(&format!("guests {other}: status, progress, or rating")),
                }
                server.set_guest_sees(sees)?;
            }
            for (value, on) in [
                ("status", sees.status),
                ("progress", sees.progress),
                ("rating", sees.rating),
            ] {
                println!("{value}\t{}", if on { "on" } else { "off" });
            }
        }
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
