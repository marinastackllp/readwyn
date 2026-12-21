//! A stranger in a Windows VM (docs/platforms/vm-linux.md, "The strangers" and
//! "A Windows seat"). The MCP server of the strangers is `ryn-linux-box strangers mcp`
//! (`tools/linux-driver`). This driver does the parts that need the Windows VM:
//!
//! - `seat CODE OUT` makes the VM of the lease the seat of a stranger: a new VM (`fresh`),
//!   the test package of the app installed for the user of the session, the books of the
//!   strangers, the screen of the strangers, no website and no repository of the app, the
//!   tree hidden from the user, and the Kobo and the Kindle. Then it writes the seat file
//!   `.strangers/seats/<CODE>.json`.
//! - `act VM PNG [WORDS...]` runs the words of `ryn-win-session do` in the desktop session
//!   of the VM, and copies a capture of the screen after them to the file PNG of this
//!   machine. The VM must be the VM of the lease: the lease of the checkout keeps the seat
//!   while the stranger acts.
//! - `free CODE` undoes the changes of the seat that another holder would meet (the drives,
//!   the hosts file, the hidden tree), and marks the seat file. The VM stays: it belongs to
//!   the pool, and `fresh` makes it new at the next seat.
//!
//! The steps for one Windows stranger, each as a background task:
//! 1. `tools/readwyn-windows strangers seat CODE OUT`.
//! 2. `tools/readwyn-linux box strangers agent PROMPT OUT/agent.json`, at once after the
//!    seat. The prompt names CODE.
//! 3. `tools/readwyn-linux box strangers free CODE`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Value, json};

use crate::incus::{Incus, Result};
use crate::{TREE, devices, lease, linux, package, ps, scratch, testvm, win_vm, xwin};

const USAGE: &str = "usage: readwyn-windows strangers COMMAND [ARGS]

  seat CODE OUT         make the VM of the lease the seat of a stranger: a new VM, the test
                        package installed for the user, the books of the strangers, the screen
                        1280 x 800, no website, and the Kobo and the Kindle; the stranger that
                        starts with CODE writes into the folder OUT
  act VM PNG [WORDS...] the words of ryn-win-session do in the session of the VM, then a PNG
                        of the screen to the file PNG (the MCP server of the strangers runs it)
  free CODE             give the VM of the seat back to the pool";

/// The books of the strangers: the list of the Linux seats, one list for both systems.
const BOOKS: &str = include_str!("../../linux-driver/strangers/books.json");

/// The hosts that a stranger cannot reach: the website and the repository of the app, as
/// on a Linux seat (`tools/linux-driver/guest/strangers-image.sh`).
pub const BLOCKED: [&str; 4] = [
    "readwyn.com",
    "www.readwyn.com",
    "github.com",
    "www.github.com",
];

/// The end of each line that a seat adds to the hosts file: `free` removes these lines.
pub const MARK: &str = "# readwyn strangers";

/// The hosts file of Windows.
const HOSTS: &str = r"C:\Windows\System32\drivers\etc\hosts";

/// The screen of a seat: under 1.15 megapixels and 1568 px, a model sees a screenshot at
/// its own size, so a point of the image is a point of the screen (docs/platforms/vm-linux.md, "The
/// strangers").
pub const SCREEN: (u32, u32) = (1280, 800);

/// How long an action waits for its run in the session.
const ACT_LIMIT: Duration = Duration::from_secs(120);

pub fn run(incus: &Incus, rest: &[String]) -> Result<i32> {
    match rest {
        [command, code, out] if command == "seat" => seat(incus, code, Path::new(out)),
        [command, vm, png, words @ ..] if command == "act" => act(incus, vm, Path::new(png), words),
        [command, code] if command == "free" => free(incus, code),
        _ => {
            eprintln!("{USAGE}");
            Ok(2)
        }
    }
}

/// True if `strangers REST` builds in a work container: `seat` makes the package.
pub fn builds(rest: &[String]) -> bool {
    rest.first().is_some_and(|c| c == "seat")
}

/// True if the command `ARGS` of the driver ends the lease of the VM when it ends:
/// `strangers free`.
pub fn releases(args: &[String]) -> bool {
    matches!(args, [command, sub, ..] if command == "strangers" && sub == "free")
}

fn valid_code(code: &str) -> Result<()> {
    if !code.is_empty()
        && code.len() <= 24
        && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        Ok(())
    } else {
        Err(format!(
            "`{code}` is not a code: letters, digits, and dashes"
        ))
    }
}

/// The folder of the seat files of the checkout.
fn seats_dir() -> Result<PathBuf> {
    let repo = crate::repo()
        .canonicalize()
        .map_err(|e| format!("the repository: {e}"))?;
    Ok(repo.join(".strangers").join("seats"))
}

/// The pairs of [`BOOKS`]: the folder of the home of a Linux seat, and the file of the
/// private files (`ryn_test_rules::private`).
pub fn books() -> Result<Vec<(String, String)>> {
    let folders: BTreeMap<String, Vec<String>> =
        serde_json::from_str(BOOKS).map_err(|e| format!("strangers/books.json: {e}"))?;
    Ok(folders
        .into_iter()
        .flat_map(|(folder, files)| files.into_iter().map(move |f| (folder.clone(), f)))
        .collect())
}

/// The folder of the home of the user of Windows for a folder of the home of a Linux seat.
pub fn windows_folder(folder: &str) -> Option<&'static str> {
    match folder {
        "Books" => Some(r"Documents\Books"),
        "Downloads" => Some("Downloads"),
        _ => None,
    }
}

/// The PowerShell lines that write the hosts file without the lines of a seat, and with
/// them if `block`. With `block`, the script checks the file again after 10 s: Defender can
/// take back a change of the hosts file.
pub fn hosts_script(block: bool) -> String {
    let added: Vec<String> = if block {
        BLOCKED
            .iter()
            .flat_map(|host| {
                ["0.0.0.0", "::"].map(|address| ps::quote(&format!("{address} {host} {MARK}")))
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut script = format!(
        r#"$hosts = {hosts}
$kept = @(Get-Content -LiteralPath $hosts | Where-Object {{ -not $_.EndsWith({mark}) }})
$added = @({added})
Set-Content -LiteralPath $hosts -Value ($kept + $added) -Encoding Ascii
$ErrorActionPreference = "Continue"
& ipconfig.exe /flushdns | Out-Null
$ErrorActionPreference = "Stop""#,
        hosts = ps::quote(HOSTS),
        mark = ps::quote(MARK),
        added = added.join(", "),
    );
    if block {
        script.push_str(&format!(
            r#"
Start-Sleep -Seconds 10
if (-not (Get-Content -LiteralPath $hosts -Raw).Contains({first})) {{
    Write-Output "the hosts file lost the lines of the seat"
    exit 4
}}"#,
            first = ps::quote(&format!("0.0.0.0 {}", BLOCKED[0])),
        ));
    }
    script
}

/// The PowerShell lines that hide the tree and the programs of the driver from the user of
/// the session (`hide`), or show them again. `C:\work` and `C:\var` get the attributes
/// Hidden and System, which Explorer does not show by default, and the user of the session
/// may not read the tree (`C:\work\readwyn`: the code and the documents of the app) and the
/// private files (`C:\work\readwyn-private`: more books than the seat has). The
/// helper of the session and the files of the runs stay readable. Until `free`, the `cd` of
/// each `run` fails, and the command runs in another folder.
pub fn hide_script(hide: bool) -> String {
    let attributes = if hide {
        "$item.Attributes -bor [IO.FileAttributes]'Hidden, System'"
    } else {
        "$item.Attributes -band (-bnot [IO.FileAttributes]'Hidden, System')"
    };
    let access = if hide {
        format!(
            "/deny {}",
            ps::quote(&format!("{}:(OI)(CI)(RX)", testvm::USER))
        )
    } else {
        format!("/remove:d {}", ps::quote(testvm::USER))
    };
    format!(
        r#"foreach ($path in 'C:\work', 'C:\var') {{
    if (Test-Path -LiteralPath $path) {{
        $item = Get-Item -LiteralPath $path -Force
        $item.Attributes = {attributes}
    }}
}}
$ErrorActionPreference = "Continue"
foreach ($path in {tree}, {private}) {{
    if (Test-Path -LiteralPath $path) {{
        & icacls.exe $path {access} | Out-Null
        if ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}
    }}
}}
$ErrorActionPreference = "Stop""#,
        tree = ps::quote(TREE),
        private = ps::quote(&xwin::vm_path(ryn_test_rules::private::WORK)),
    )
}

/// The script (as `SYSTEM`) that gives the user of the session the books of the strangers
/// (`Documents\Books` and `Downloads`, from `private`, the folder of the private files in
/// the VM), blocks the website and the repository of the app, and hides the tree. It
/// deletes no file.
pub fn home_script(private: &str) -> Result<String> {
    let home = format!(r"C:\Users\{}", testvm::USER);
    let mut folders: Vec<String> = Vec::new();
    let mut copies: Vec<String> = Vec::new();
    for (folder, file) in books()? {
        let into = windows_folder(&folder)
            .ok_or_else(|| format!("no folder of Windows for `{folder}` of books.json"))?;
        let dir = format!(r"{home}\{into}");
        if !folders.contains(&dir) {
            folders.push(dir.clone());
        }
        copies.push(format!(
            "Copy-Item -Force -LiteralPath {} -Destination {}",
            ps::quote(&format!(r"{private}\{}", file.replace('/', "\\"))),
            ps::quote(&dir),
        ));
    }
    let mut lines: Vec<String> = folders
        .iter()
        .map(|dir| {
            format!(
                "New-Item -ItemType Directory -Force -Path {} | Out-Null",
                ps::quote(dir)
            )
        })
        .collect();
    lines.extend(copies);
    lines.push(hosts_script(true));
    lines.push(hide_script(true));
    lines.push("exit 0".into());
    Ok(lines.join("\n"))
}

/// The script (as `SYSTEM`) of `free`: it ends the app, takes the lines of the seat out of
/// the hosts file, and shows the tree again. The app and the books stay until `fresh`.
pub fn free_script() -> String {
    format!(
        "Get-Process -Name readwyn -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue\n{}\n{}\nexit 0",
        hosts_script(false),
        hide_script(false),
    )
}

/// The command line of the session that installs the test package of `package-test` for
/// the user, as a user installs a package (docs/platforms/vm-windows.md, "`package-test`"). It has no
/// `"` and no `%`, which a line of `cmd.exe` would change.
pub fn install_command() -> String {
    let script = format!(
        "$ErrorActionPreference = 'Stop'; $package = Get-ChildItem -LiteralPath {dir} -Filter '*-test.msix' | Select-Object -First 1; if (-not $package) {{ exit 3 }}; Add-AppxPackage -Path $package.FullName; exit 0",
        dir = ps::quote(testvm::PACKAGE_DIR),
    );
    testvm::cmd_line(&[
        "powershell".to_owned(),
        "-NoProfile".to_owned(),
        "-NonInteractive".to_owned(),
        "-Command".to_owned(),
        script,
    ])
}

/// The command line of the session that sets the screen of the strangers.
pub fn display_command() -> String {
    testvm::cmd_line(&[
        testvm::helper(),
        "do".to_owned(),
        "display".to_owned(),
        SCREEN.0.to_string(),
        SCREEN.1.to_string(),
    ])
}

/// The seat file of a Windows seat (`tools/linux-driver/src/strangers/seat_file.rs` reads
/// it).
pub fn seat_json(vm: &str, remote: &str, out: &Path) -> Value {
    json!({"kind": "windows", "vm": vm, "remote": remote, "out": out})
}

/// The code of the seat file of `seats` that holds the VM `vm` of `remote` and is not freed.
pub fn seat_of_vm(seats: &Path, remote: &str, vm: &str) -> Option<String> {
    let entries = std::fs::read_dir(seats).ok()?;
    entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|path| path.extension().is_some_and(|x| x == "json"))
        .find_map(|path| {
            let seat: Value = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
            let held = seat["kind"] == "windows"
                && seat["vm"] == vm
                && seat["remote"] == remote
                && seat["freed"] != true;
            if held {
                path.file_stem().map(|s| s.to_string_lossy().into_owned())
            } else {
                None
            }
        })
}

/// A step of the seat: an error, or a status other than 0, ends the seat.
fn step(what: &str, status: Result<i32>) -> Result<()> {
    match status? {
        0 => Ok(()),
        code => Err(format!("{what} ended with {code}")),
    }
}

/// `seat CODE OUT`: the VM of the lease becomes the seat of the stranger CODE.
fn seat(incus: &Incus, code: &str, out: &Path) -> Result<i32> {
    valid_code(code)?;
    let vm = win_vm();
    let seats = seats_dir()?;
    if let Some(other) = seat_of_vm(&seats, incus.remote(), &vm) {
        return Err(format!(
            "{vm} is the seat of {other}; run `strangers free {other}` first"
        ));
    }
    let out = std::path::absolute(out).map_err(|e| format!("{}: {e}", out.display()))?;
    step("fresh", testvm::fresh(incus))?;
    step(
        "package --test",
        package::package(incus, &["--test".to_owned()]),
    )?;
    step("package-test", package::package_test(incus))?;
    step("the copy of the helper", crate::push_test(incus, &[]))?;
    let private = crate::send_to_vm_with_private(incus, &linux::container(), Vec::new())?;
    let home = home_script(&private)?;
    step(
        "the install of the app",
        testvm::run_in_session(incus, &vm, &install_command(), Duration::from_secs(900)),
    )?;
    step(
        "the screen",
        testvm::run_in_session(incus, &vm, &display_command(), Duration::from_secs(120)),
    )?;
    for device in [devices::KOBO, devices::KINDLE] {
        if devices::volume_exists(incus, device.volume) {
            step(device.name, devices::attach(incus, &device, &vm))?;
        } else {
            eprintln!(
                "no volume {}: the seat has no {}",
                device.volume, device.name
            );
        }
    }
    step("the home of the user", incus.ps(&vm, &home, &scratch()?))?;
    std::fs::create_dir_all(&seats).map_err(|e| format!("{}: {e}", seats.display()))?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let file = seats.join(format!("{code}.json"));
    let text = seat_json(&vm, incus.remote(), &out).to_string();
    std::fs::write(&file, format!("{text}\n")).map_err(|e| format!("{}: {e}", file.display()))?;
    println!("{code}: {vm}, record in {}", out.display());
    Ok(0)
}

/// `act VM PNG [WORDS...]`: one action of the stranger of the seat in the VM `vm`.
fn act(incus: &Incus, vm: &str, png: &Path, words: &[String]) -> Result<i32> {
    let leased = win_vm();
    if leased != vm {
        return Err(format!(
            "the lease of this checkout holds {leased}, not {vm} of the seat: the seat is lost"
        ));
    }
    let pool = std::env::var("DC_LEASE_POOL").ok();
    let new = std::env::var("DC_LEASE_NEW").ok();
    if lease::is_new(pool.as_deref(), new.as_deref()) {
        eprintln!(
            "lease: {vm} came back after the end of the lease of this checkout; another holder may have changed it"
        );
    }
    testvm::do_and_shot(incus, vm, words, png, ACT_LIMIT)
}

/// `free CODE`: the VM of the seat goes back to the pool.
fn free(incus: &Incus, code: &str) -> Result<i32> {
    valid_code(code)?;
    let file = seats_dir()?.join(format!("{code}.json"));
    let bytes = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut seat: Value =
        serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", file.display()))?;
    if seat["kind"] != "windows" {
        return Err(format!(
            "{code} is not a Windows seat: run `tools/readwyn-linux box strangers free {code}`"
        ));
    }
    let vm = seat["vm"].as_str().unwrap_or_default().to_owned();
    let leased = win_vm();
    if leased == vm {
        crate::up(incus, &vm)?;
        for device in [devices::KOBO, devices::KINDLE] {
            devices::detach(incus, &device, &vm)?;
        }
        step(
            "the end of the seat",
            incus.ps(&vm, &free_script(), &scratch()?),
        )?;
    } else {
        eprintln!("the lease of this checkout holds {leased}, not {vm}: {vm} stays as it is");
    }
    seat["freed"] = json!(true);
    std::fs::write(&file, format!("{seat}\n")).map_err(|e| format!("{}: {e}", file.display()))?;
    println!("{code}: freed; {vm} goes back to the pool");
    Ok(0)
}

#[cfg(test)]
#[path = "strangers_tests.rs"]
mod tests;
