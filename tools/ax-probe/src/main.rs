use std::process::ExitCode;

fn main() -> ExitCode {
    let options = match ryn_ax_probe::process::options(std::env::args().skip(1).collect()) {
        Ok(options) => options,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    let pid = match options.pid.or_else(|| find_pid(&options.name)) {
        Some(pid) => pid,
        None => {
            eprintln!("no process named {}", options.name);
            return ExitCode::from(2);
        }
    };
    run(pid, &options.command)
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
