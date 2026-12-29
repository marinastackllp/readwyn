//! The parts of the time of a step of the gate, from its log. The clock of a step alone does not
//! show if a slow step compiled, linked, or ran, or if the server was busy.

/// `tools/readwyn-linux box` writes these lines (`container_script` of `tools/linux-driver`).
const LOAD: &str = "load of the server: ";
const LINKS: &str = "links: ";

pub fn note(log: &str) -> Option<String> {
    let find = |f: &dyn Fn(&str) -> Option<String>| log.lines().find_map(f);
    let last = |f: &dyn Fn(&str) -> Option<String>| log.lines().rev().find_map(f);
    let parts: Vec<String> = [
        last(&compile).map(|t| format!("compile {t}")),
        last(&|l| l.trim().strip_prefix(LINKS).map(|t| format!("links {t}"))),
        last(&tests),
        find(&|l| {
            let load = l.trim().strip_prefix(LOAD)?;
            Some(format!("load {}", load.split_whitespace().next()?))
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(", "))
}

/// "Finished `test` profile [unoptimized + debuginfo] target(s) in 4m 17s"
fn compile(line: &str) -> Option<String> {
    let time = line
        .trim()
        .strip_prefix("Finished ")?
        .rsplit_once(" target(s) in ")?
        .1;
    let mut seconds = 0.0;
    for part in time.split_whitespace() {
        let (number, unit) = part.split_at(part.len() - 1);
        let number: f64 = number.parse().ok()?;
        seconds += match unit {
            "h" => number * 3600.0,
            "m" => number * 60.0,
            "s" => number,
            _ => return None,
        };
    }
    Some(format!("{seconds:.0} s"))
}

/// "Summary [ 122.345s] 11704 tests run: 11704 passed, 1 skipped"
fn tests(line: &str) -> Option<String> {
    let (time, rest) = line.trim().strip_prefix("Summary [")?.split_once("s]")?;
    let seconds: f64 = time.trim().parse().ok()?;
    let count = rest.split_whitespace().next()?;
    Some(format!("{count} tests {seconds:.0} s"))
}

#[cfg(test)]
#[path = "times_tests.rs"]
mod tests;
