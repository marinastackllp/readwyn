use std::process::Command;
use std::time::Duration;

use ryn_api::child;

const PROGRAM_LIMIT: Duration = Duration::from_secs(10);
const WINDOWLESS: [&str; 4] = ["--server", "--cli", "--cli-host", "--start-failed"];

#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    pub pid: Option<i32>,
    pub name: String,
    pub command: Vec<String>,
}

pub fn options(mut args: Vec<String>) -> Result<Options, String> {
    let mut pid = None;
    let mut name = "readwyn".to_owned();
    while args.first().is_some_and(|a| a.starts_with("--")) {
        let flag = args.remove(0);
        if args.is_empty() {
            return Err(format!("{flag} needs a value"));
        }
        let value = args.remove(0);
        match flag.as_str() {
            "--pid" => match value.parse::<i32>() {
                Ok(id) if id > 0 => pid = Some(id),
                _ => return Err(format!("--pid needs a process ID, not {value:?}")),
            },
            "--name" => name = value,
            _ => return Err(format!("unknown option {flag}")),
        }
    }
    Ok(Options {
        pid,
        name,
        command: args,
    })
}

pub fn find(name: &str) -> Result<i32, String> {
    let pids = output("pgrep", &["-x", name])?;
    let pids: Vec<&str> = pids.lines().collect();
    if pids.is_empty() {
        return Err(format!("no process named {name}"));
    }
    // Without `-ww`, `ps` of macOS cuts each line to 79 columns if it has no terminal.
    let columns = ["-ww", "-o", "pid=", "-o", "etime=", "-o", "args=", "-p"];
    let ps = output("ps", &[&columns[..], &[&pids.join(",")]].concat())?;
    newest_app(&ps).ok_or_else(|| format!("no process named {name} has a window"))
}

fn output(program: &str, args: &[&str]) -> Result<String, String> {
    let out = child::run(Command::new(program).args(args), None, PROGRAM_LIMIT)
        .map_err(|e| format!("{program}: {e}"))?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn newest_app(ps: &str) -> Option<i32> {
    ps.lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            let pid: i32 = words.next()?.parse().ok()?;
            let age = seconds(words.next()?)?;
            let windowless = words.any(|arg| WINDOWLESS.contains(&arg));
            (!windowless).then_some((age, pid))
        })
        .min_by_key(|&(age, pid)| (age, -pid))
        .map(|(_, pid)| pid)
}

/// `etime` is `[[days-]hours:]minutes:seconds`.
fn seconds(etime: &str) -> Option<u64> {
    let mut total = 0;
    for (part, unit) in etime.rsplit([':', '-']).zip([1, 60, 3600, 86400]) {
        total += part.parse::<u64>().ok()? * unit;
    }
    Some(total)
}

#[cfg(test)]
#[path = "process_tests.rs"]
mod tests;
