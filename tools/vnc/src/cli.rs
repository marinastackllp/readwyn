//! `ryn-vnc`: the VNC client of the tart VMs (docs/platforms/vm-macos.md, "The VNC client").
//!
//! ```text
//! ryn-vnc do SERVER PASSWORD ACTION...      one connection for the actions
//! ryn-vnc serve SERVER PASSWORD SOCKET      hold one connection; prints "ready"
//! ryn-vnc send SOCKET ACTION...             run actions over the held connection
//! ryn-vnc capture VM SERVER PASSWORD OUT THEME:SCREEN...
//! ryn-vnc read-capture VM SERVER PASSWORD OUT
//! ryn-vnc monkey SOCKET LOG --seed N --area X,Y,W,H [--round R] [--seconds S] [--limit N] [--skip N] [--vm VM]
//! ```
//!
//! SERVER is `HOST:PORT` (or `HOST::PORT`). The actions are those of
//! `ryn_vnc::actions`: `move X Y`, `click N`, `mousedown N`, `mouseup N`, `key NAME`,
//! `keydown NAME`, `keyup NAME`, `type TEXT`, `pause S`, `capture PATH`.

use std::path::Path;
use std::process::exit;
use std::time::Duration;

use ryn_vnc::actions;
use ryn_vnc::rfb::Client;
use ryn_vnc::{capture, hold, monkey, read_capture};

const USAGE: &str = "usage:
  ryn-vnc do SERVER PASSWORD ACTION...
  ryn-vnc serve SERVER PASSWORD SOCKET
  ryn-vnc send SOCKET ACTION...
  ryn-vnc capture VM SERVER PASSWORD OUT THEME:SCREEN...
  ryn-vnc read-capture VM SERVER PASSWORD OUT
  ryn-vnc monkey SOCKET LOG --seed N --area X,Y,W,H [--round R] [--seconds S] [--limit N] [--skip N] [--vm VM]
actions: move X Y, click N, mousedown N, mouseup N, key NAME, keydown NAME, keyup NAME,
         type TEXT, pause S, capture PATH";

fn usage() -> ! {
    eprintln!("{USAGE}");
    exit(2)
}

fn connect(server: &str, password: &str) -> Client {
    match Client::connect(server, Some(password), Duration::from_secs(120)) {
        Ok(client) => client,
        Err(error) => {
            eprintln!("ryn-vnc: no VNC connection to {server}: {error}");
            exit(1)
        }
    }
}

/// Runs the words over the held connection at `socket` and exits with its answer.
fn send(socket: &str, words: &[String]) -> ! {
    match hold::send(Path::new(socket), words) {
        Ok(answer) => {
            println!("{answer}");
            exit(if answer == "ok" { 0 } else { 1 });
        }
        Err(error) => {
            eprintln!("ryn-vnc: no held connection at {socket}: {error}");
            exit(1);
        }
    }
}

pub fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(command) = args.first() else { usage() };
    let rest = &args[1..];
    match command.as_str() {
        "do" if rest.len() >= 2 => {
            let list = actions::parse(&rest[2..]).unwrap_or_else(|message| {
                eprintln!("ryn-vnc: {message}");
                exit(2)
            });
            let mut client = connect(&rest[0], &rest[1]);
            if let Err(failure) = actions::run(&mut client, &list) {
                eprintln!("ryn-vnc: {failure}");
                exit(1);
            }
        }
        "serve" if rest.len() == 3 => {
            let client = connect(&rest[0], &rest[1]);
            if let Err(error) = hold::serve(client, Path::new(&rest[2])) {
                eprintln!("ryn-vnc: {error}");
                exit(1);
            }
        }
        "send" if !rest.is_empty() => {
            let base = std::env::current_dir().unwrap_or_default();
            let words = actions::absolute_paths(&rest[1..], &base).unwrap_or_else(|message| {
                eprintln!("ryn-vnc: {message}");
                exit(2)
            });
            send(&rest[0], &words)
        }
        "capture" if rest.len() >= 4 => {
            let pairs: Vec<(String, String)> = rest[4..]
                .iter()
                .map(|pair| match pair.split_once(':') {
                    Some((theme, screen)) => (theme.to_string(), screen.to_string()),
                    None => {
                        eprintln!("ryn-vnc: not THEME:SCREEN: {pair}");
                        exit(2)
                    }
                })
                .collect();
            exit(capture::run(
                &rest[0],
                &rest[1],
                &rest[2],
                Path::new(&rest[3]),
                &pairs,
            ));
        }
        "read-capture" if rest.len() == 4 => {
            exit(read_capture::run(
                &rest[0],
                &rest[1],
                &rest[2],
                Path::new(&rest[3]),
            ));
        }
        "monkey" if rest.len() >= 2 => {
            let options = monkey_options(&rest[2..]).unwrap_or_else(|message| {
                eprintln!("ryn-vnc: {message}");
                exit(2)
            });
            match monkey::run(Path::new(&rest[0]), Path::new(&rest[1]), &options) {
                Ok(steps) => println!("steps {steps}"),
                Err(error) => {
                    eprintln!("ryn-vnc: monkey: {error}");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }
}

/// The options of `ryn-vnc monkey`: `--seed` and `--area` are required; `--seconds`
/// (default 60), `--round` (0), `--limit`, `--skip` (0), and `--vm` are not.
fn monkey_options(words: &[String]) -> Result<monkey::Options, String> {
    let mut seed = None;
    let mut area = None;
    let mut options = monkey::Options {
        seed: 0,
        round: 0,
        area: monkey::Area {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
        seconds: 60.0,
        limit: None,
        skip: 0,
        vm: None,
    };
    let mut words = words.iter();
    while let Some(flag) = words.next() {
        let value = words
            .next()
            .ok_or_else(|| format!("{flag} needs a value"))?;
        let number = || {
            value
                .parse::<u64>()
                .map_err(|_| format!("{flag}: not a number: {value}"))
        };
        match flag.as_str() {
            "--seed" => seed = Some(number()?),
            "--round" => options.round = number()?,
            "--limit" => options.limit = Some(number()?),
            "--skip" => options.skip = number()?,
            "--area" => area = Some(monkey::Area::parse(value)?),
            "--vm" => options.vm = Some(value.clone()),
            "--seconds" => {
                options.seconds = value
                    .parse::<f64>()
                    .ok()
                    .filter(|s| s.is_finite() && *s >= 0.0)
                    .ok_or_else(|| format!("--seconds: not a number of seconds: {value}"))?;
            }
            other => return Err(format!("unknown option: {other}")),
        }
    }
    options.seed = seed.ok_or("monkey needs --seed")?;
    options.area = area.ok_or("monkey needs --area")?;
    Ok(options)
}
