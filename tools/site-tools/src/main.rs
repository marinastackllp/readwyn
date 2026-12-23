//! The tools of the website readwyn.com.

mod assets;
mod check;
mod crates;
mod resolve;
mod seo;
mod share;
mod style;
mod text;
mod vitals;

use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    ryn_test_rules::tree::tool_root()
}

const USAGE: &str = "usage: ryn-site assets MAC LINUX | help CAPTURES | help-screens | crates [--check] | share | seo DIR [--live URL] | style [FILE...] | check BASE OUT PAGE... | vitals BASE OUT PAGE...";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("assets") if args.len() == 3 => {
            assets::run(&repo(), Path::new(&args[1]), Path::new(&args[2]))
        }
        Some("help") if args.len() == 2 => assets::help(&repo(), Path::new(&args[1])),
        Some("help-screens") if args.len() == 1 => {
            println!("{}", assets::HELP_SCREENS.join(" "));
            Ok(true)
        }
        Some("crates") if args.len() == 1 => crates::run(&repo(), false),
        Some("crates") if args.len() == 2 && args[1] == "--check" => crates::run(&repo(), true),
        Some("share") => share::run(&repo()),
        Some("seo") => match seo_args(&args[1..]) {
            Some((dir, live)) => seo::run(&dir, live.as_deref()),
            None => usage(),
        },
        Some("style") => {
            let files: Vec<PathBuf> = args[1..].iter().map(PathBuf::from).collect();
            style::run(&repo(), &files)
        }
        Some("check") if args.len() >= 4 => check::run(&args[1], Path::new(&args[2]), &args[3..]),
        Some("vitals") if args.len() >= 4 => vitals::run(&args[1], Path::new(&args[2]), &args[3..]),
        _ => usage(),
    };
    match result {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
}

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn seo_args(args: &[String]) -> Option<(PathBuf, Option<String>)> {
    let mut dir = None;
    let mut live = None;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--live" {
            live = Some(rest.next()?.trim_end_matches('/').to_string());
        } else if dir.is_none() {
            dir = Some(PathBuf::from(arg));
        } else {
            return None;
        }
    }
    Some((dir?, live))
}
