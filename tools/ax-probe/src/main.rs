//! An accessibility client for the checks of `docs/ui/accessibility.md`. It reads the tree of
//! a running app as a screen reader reads it, and presses its elements.
//!
//! `ryn-ax-probe [--pid PID | --name NAME] COMMAND [ARGS]`, where COMMAND is one of:
//!
//! - `tree [DEPTH]`: print the tree of the app, one element per line.
//! - `focused`: print the element that has the keyboard focus.
//! - `press TEXT [ROLE]`: press the first element whose name or value is TEXT.
//! - `unnamed`: print each control that has no name, and exit with status 1 if one has none.
//! - `wait TEXT [SECONDS]`: wait until an element with the name or value TEXT exists.
//! - `walk [LIMIT]`: press Tab until the focus comes back to the first stop, and print each
//!   stop; exit with status 1 if a stop comes twice in one cycle.
//! - `syswalk [LIMIT]`: as `walk`, with Tab as a key of the keyboard for the whole system,
//!   so that Full Keyboard Access moves its focus.
//! - `actionless`: print each control of the windows that has no action for Voice Control
//!   and Switch Control (`AXPress`; `AXIncrement` for a slider), and exit with status 1 if
//!   one has none.
//! - `switch LABEL [on|off]`: the switch in the row of the text LABEL (System Settings);
//!   turn it on or off, and print its state.
//! - `key KEY...`: press each key (for example `tab`, `shift-tab`, `cmd-k`), then print the
//!   focused element.
//! - `syskey KEY...`: press each key as a key of the keyboard for the whole system, not for
//!   the app: VoiceOver hears it (for example `ctrl-alt-a`, read all).
//! - `search KEY [previous]`: ask the window and the elements of its first two levels for
//!   the search of the rotor of VoiceOver (`AXUIElementsForSearchPredicate`) with the search
//!   key KEY, for example `AXHeadingSearchKey`, and print what each gives.
//! - `attr NAME`: print the attribute NAME of the focused element, as Core Foundation
//!   describes it, and the parameterized attributes of the element.
//! - `move X Y`, `click X Y`: move the pointer to the point X, Y of the screen (in points, from
//!   the top left), and click there, as the mouse does. It needs no VNC.
//!
//! On Linux the probe has `tree`, `press`, `key`, and `type`, through AT-SPI.
//!
//! On macOS the probe needs the Accessibility permission (`tools/readwyn-vm ax` grants it
//! in the guest). The default NAME is `readwyn`.

use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut pid = None;
    let mut name = "readwyn".to_owned();
    while args.first().is_some_and(|a| a.starts_with("--")) {
        let flag = args.remove(0);
        let Some(value) = (!args.is_empty()).then(|| args.remove(0)) else {
            eprintln!("{flag} needs a value");
            return ExitCode::from(2);
        };
        match flag.as_str() {
            "--pid" => pid = value.parse::<i32>().ok(),
            "--name" => name = value,
            _ => {
                eprintln!("unknown option {flag}");
                return ExitCode::from(2);
            }
        }
    }
    let pid = match pid.or_else(|| find_pid(&name)) {
        Some(pid) => pid,
        None => {
            eprintln!("no process named {name}");
            return ExitCode::from(2);
        }
    };
    run(pid, &args)
}

fn find_pid(name: &str) -> Option<i32> {
    let out = std::process::Command::new("pgrep")
        .args(["-n", "-x", name])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

#[cfg(target_os = "macos")]
fn run(pid: i32, args: &[String]) -> ExitCode {
    ryn_ax_probe::mac::run(pid, args)
}

/// On Linux the probe has `tree`, `press TEXT [ROLE]`, `key KEY...`, and `type TEXT`,
/// through AT-SPI (`ryn_ax_probe::linux`). It turns on the accessibility of the session
/// first.
#[cfg(target_os = "linux")]
fn run(pid: i32, args: &[String]) -> ExitCode {
    match linux(pid, args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(target_os = "linux")]
fn linux(pid: i32, args: &[String]) -> Result<(), String> {
    ryn_ax_probe::linux::enable()?;
    let pid = u32::try_from(pid).map_err(|e| e.to_string())?;
    let app = ryn_ax_probe::App::connect(pid)?;
    let tree = app.snapshot()?;
    match args.first().map_or("tree", String::as_str) {
        "tree" => print!("{}", tree.render()),
        "press" => {
            let text = args.get(1).ok_or("press needs a text")?;
            let role = args.get(2);
            let node = tree
                .find(&|n| (&n.name == text) && role.is_none_or(|r| &n.role == r))
                .ok_or_else(|| format!("no element named {text}"))?;
            println!("{}", node.line());
            app.press(node.id)?;
        }
        "key" => {
            for spec in &args[1..] {
                app.key(spec)?;
            }
        }
        "type" => app.type_text(args.get(1).ok_or("type needs a text")?)?,
        other => return Err(format!("unknown command {other}")),
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn run(_pid: i32, _args: &[String]) -> ExitCode {
    eprintln!("ryn-ax-probe reads the tree on macOS and Linux only");
    ExitCode::from(2)
}
