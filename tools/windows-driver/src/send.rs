//! Copies files of the build container into the Windows VM, over the network of the server
//! (docs/platforms/vm-windows.md, "The copy into the VM"). A path of the container is the same path on
//! `C:` in the VM ([`crate::xwin::vm_path`]).
//!
//! The VM keeps the SHA-256 sum of each file that it got in [`MANIFEST`], so a copy sends
//! only the files whose sum changed. The container packs them as one tar file and serves
//! it over HTTP with `nc`, and the VM reads it with `curl.exe` until its sum is the sum of
//! the container, then unpacks it with `tar.exe`. The list goes last: after a failed copy,
//! the next one sends the files again.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::xwin::vm_path;
use crate::{linux, ps, scratch};

/// The sums of the files that the VM got: lines `<sum> <path of the container>`.
pub const MANIFEST: &str = r"C:\work\sent.sums";

/// The folder of the files of a copy in the VM.
const COPY_DIR: &str = r"C:\work\copy";

/// The ports of the copies: each copy takes one port of this range ([`Copy::new`]). The
/// Linux driver serves its copies on 7070 to 8069 in the same containers.
const COPY_PORTS: (u16, u16) = (8100, 9100);

/// The start of the names of the files of a copy in `/tmp` of the container.
const TAG_PREFIX: &str = "readwyn-wincopy-";

/// Sums by path.
pub type Sums = BTreeMap<String, String>;

/// The lines of `sha256sum` (`<sum>  <path>`, the paths relative to `/`) or of
/// [`MANIFEST`] (`<sum> <path>`) as sums by absolute path.
pub fn parse_sums(text: &str) -> Sums {
    let mut out = Sums::new();
    for line in text.lines() {
        let line = line.trim_start_matches('\u{feff}').trim_end_matches('\r');
        let Some((sum, path)) = line.split_once(' ') else {
            continue;
        };
        if sum.len() != 64 || !sum.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let path = path.trim_start_matches(' ').trim_start_matches('*');
        if path.is_empty() {
            continue;
        }
        let path = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        out.insert(path, sum.to_ascii_lowercase());
    }
    out
}

/// The text of [`MANIFEST`].
pub fn render_sums(sums: &Sums) -> String {
    sums.iter()
        .map(|(path, sum)| format!("{sum} {path}\n"))
        .collect()
}

/// What a copy does: the files to send, and the files of the VM to remove.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub send: Vec<String>,
    pub remove: Vec<String>,
}

/// The files of `new` whose sum the VM does not have, and the files of `old` below a
/// folder of `complete` that `new` no longer has. `complete` names the folders whose whole
/// content the copy gives (the tree); a file below another folder stays.
pub fn plan(old: &Sums, new: &Sums, complete: &[&str]) -> Plan {
    let send = new
        .iter()
        .filter(|(path, sum)| old.get(*path) != Some(sum))
        .map(|(path, _)| path.clone())
        .collect();
    let remove = old
        .keys()
        .filter(|path| !new.contains_key(*path))
        .filter(|path| complete.iter().any(|root| path.starts_with(root)))
        .cloned()
        .collect();
    Plan { send, remove }
}

/// The folders of the VM that the files of `paths` need: `tar.exe` of Windows (bsdtar 3.8)
/// does not make a folder above a file of the archive ("Can't create '\\?\C:\var\…': No
/// such file or directory").
pub fn folders(paths: &[String]) -> Vec<String> {
    let mut out = BTreeSet::new();
    for path in paths {
        if let Some((parent, _)) = path.rsplit_once('/')
            && !parent.is_empty()
        {
            out.insert(vm_path(parent));
        }
    }
    out.into_iter().collect()
}

/// One copy: its port and the names of its files are its own, so a copy of a driver that
/// a timeout killed does not take or cut the stream of this one. Two copies into one
/// instance, or a copy and a sync of the container, can run at one time, and so can two
/// scripts: each file of a copy (the tag) or of a script (the process ID, `Incus::ps`) has a
/// name of its own.
pub struct Copy {
    pub port: u16,
    pub tag: String,
}

impl Copy {
    pub fn new(pid: u32, seconds: u64) -> Copy {
        let span = u32::from(COPY_PORTS.1 - COPY_PORTS.0);
        let port = COPY_PORTS.0 + u16::try_from(pid % span).unwrap_or(0);
        Copy {
            port,
            tag: format!("{TAG_PREFIX}{pid}-{seconds}"),
        }
    }

    /// In the container: the sums of the files of the list `/tmp/<tag>.list` (paths
    /// relative to `/`). A file that is missing has no line.
    pub fn sums_script(&self) -> String {
        format!(
            "cd / && xargs -r -d '\\n' -a /tmp/{tag}.list sha256sum -- 2>/dev/null; true",
            tag = self.tag
        )
    }

    /// In the container: ends the server of each older copy, packs the files of the list
    /// `/tmp/<tag>.send` (paths relative to `/`) as one tar file, and prints its SHA-256.
    pub fn pack_script(&self) -> String {
        format!(
            r#"set -euo pipefail
{STOP_OLD_COPIES}
tar -cf /tmp/{tag}.tar -C / -T /tmp/{tag}.send
sha256sum /tmp/{tag}.tar"#,
            tag = self.tag
        )
    }

    /// In the container: serves the tar file over HTTP to each reader, at most 5 times of
    /// 15 minutes, in its own process group, whose id is in its pid file.
    pub fn serve_script(&self) -> String {
        let inner = format!(
            r#"echo $$ >/tmp/{tag}.pid; size=$(stat -c %s /tmp/{tag}.tar); for _ in 1 2 3 4 5; do {{ printf "HTTP/1.0 200 OK\r\nContent-Length: %s\r\nContent-Type: application/x-tar\r\n\r\n" "$size"; cat /tmp/{tag}.tar; }} | timeout --foreground 900 nc -N -l {port} >/dev/null || true; done"#,
            tag = self.tag,
            port = self.port
        );
        format!(
            "setsid nohup bash -c {} </dev/null >/dev/null 2>&1 &\nsleep 1",
            linux::bash_line("", &[inner]).trim_start()
        )
    }

    /// In the container, after the copy: ends the server and removes the files of the copy.
    pub fn stop_script(&self) -> String {
        format!(
            r#"kill -TERM -- -"$(cat /tmp/{tag}.pid 2>/dev/null)" 2>/dev/null || true
rm -f /tmp/{tag}.pid /tmp/{tag}.tar /tmp/{tag}.list /tmp/{tag}.send"#,
            tag = self.tag
        )
    }

    /// In the VM: makes the folders of the files, reads the tar file from `address` until
    /// its sum is `sum`, unpacks it on `C:`, and removes the files of the list
    /// `<tag>.remove`.
    pub fn receive_script(&self, address: &str, sum: &str) -> String {
        format!(
            r#"$ErrorActionPreference = "Continue"
$dir = {copy_dir}
foreach ($folder in Get-Content (Join-Path $dir "{tag}.dirs")) {{
    if ($folder) {{ New-Item -ItemType Directory -Force -Path $folder | Out-Null }}
}}
$file = Join-Path $dir "{tag}.tar"
$whole = $false
for ($i = 0; $i -lt 30; $i++) {{
    & curl.exe -sS --fail --max-time 1800 -o $file "http://{address}:{port}/"
    if ($LASTEXITCODE -eq 0 -and (Get-FileHash -Algorithm SHA256 $file).Hash.ToLower() -eq "{sum}") {{
        $whole = $true
        break
    }}
    Start-Sleep -Seconds 2
}}
if (-not $whole) {{ Write-Output "the copy did not come whole"; exit 1 }}
& tar.exe -xmf $file -C C:\
$code = $LASTEXITCODE
Remove-Item -Force $file
if ($code -ne 0) {{ exit $code }}
foreach ($path in Get-Content (Join-Path $dir "{tag}.remove")) {{
    if ($path) {{ Remove-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue }}
}}
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $dir "{tag}.dirs"), (Join-Path $dir "{tag}.remove")
exit 0"#,
            copy_dir = ps::quote(COPY_DIR),
            tag = self.tag,
            port = self.port,
        )
    }
}

/// Ends the server of each older copy, from its pid file, and removes its files: a copy
/// whose driver a timeout killed goes on in the container.
const STOP_OLD_COPIES: &str = r#"for pid_file in /tmp/readwyn-wincopy-*.pid; do
    [[ -e "$pid_file" ]] || continue
    pid=$(cat "$pid_file" 2>/dev/null || true)
    if [[ "$pid" =~ ^[0-9]+$ ]]; then
        kill -TERM -- "-$pid" 2>/dev/null || true
    fi
    rm -f "${pid_file%.pid}".*
done"#;

/// The SHA-256 sum in the output of `sha256sum`: the first word of 64 hex digits.
pub fn stream_sum(output: &str) -> Option<String> {
    output
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
}

/// The output of a bash script in the container.
pub(crate) fn bash_output(incus: &Incus, container: &str, script: &str) -> Result<String> {
    let out = incus.output(&[
        "exec",
        &incus.name(container),
        "--env",
        "HOME=/root",
        "--",
        "bash",
        "-c",
        script,
    ])?;
    Ok(String::from_utf8_lossy(&out).into_owned())
}

/// Copies `files` (absolute paths of the container) into the VM, each file whose sum the
/// VM does not have. A file of the VM below a folder of `complete` that `files` does not
/// name goes. Prints what it sends.
pub fn send(
    incus: &Incus,
    container: &str,
    vm: &str,
    files: &[String],
    complete: &[&str],
) -> Result<()> {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let copy = Copy::new(std::process::id(), seconds);
    let dir = scratch()?.join(vm).join("copy");
    std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let relative = |paths: &[String]| -> String {
        paths
            .iter()
            .map(|p| format!("{}\n", p.trim_start_matches('/')))
            .collect()
    };
    let list = dir.join(format!("{}.list", copy.tag));
    std::fs::write(&list, relative(files)).map_err(|e| e.to_string())?;
    incus.push(&list, container, &format!("/tmp/{}.list", copy.tag))?;
    let new = parse_sums(&bash_output(incus, container, &copy.sums_script())?);
    let missing: Vec<&String> = files.iter().filter(|f| !new.contains_key(*f)).collect();
    if let Some(first) = missing.first() {
        let _ = bash_output(incus, container, &copy.stop_script());
        return Err(format!(
            "{} files to copy are not in the container, for example {first}",
            missing.len()
        ));
    }
    let manifest = dir.join("sent.sums");
    let old = if incus.pull(vm, MANIFEST, &manifest).unwrap_or(false) {
        parse_sums(&std::fs::read_to_string(&manifest).unwrap_or_default())
    } else {
        Sums::new()
    };
    let plan = plan(&old, &new, complete);
    eprintln!(
        "copy into {vm}: {} files to send, {} to remove",
        plan.send.len(),
        plan.remove.len()
    );
    if plan.send.is_empty() && plan.remove.is_empty() {
        let _ = bash_output(incus, container, &copy.stop_script());
        return Ok(());
    }
    let result = copy_files(incus, container, vm, &copy, &plan, &dir);
    let _ = bash_output(incus, container, &copy.stop_script());
    result?;
    // The list goes last: after a failed copy, the next one sends the files again.
    let mut sums = old;
    for path in &plan.remove {
        sums.remove(path);
    }
    sums.extend(new);
    std::fs::write(&manifest, render_sums(&sums)).map_err(|e| e.to_string())?;
    incus.push(&manifest, vm, MANIFEST)
}

fn copy_files(
    incus: &Incus,
    container: &str,
    vm: &str,
    copy: &Copy,
    plan: &Plan,
    dir: &std::path::Path,
) -> Result<()> {
    let guest = |name: &str| format!("{}/{}.{name}", COPY_DIR.replace('\\', "/"), copy.tag);
    let dirs = dir.join(format!("{}.dirs", copy.tag));
    std::fs::write(&dirs, folders(&plan.send).join("\r\n")).map_err(|e| e.to_string())?;
    let remove = dir.join(format!("{}.remove", copy.tag));
    let lines: Vec<String> = plan.remove.iter().map(|p| vm_path(p)).collect();
    std::fs::write(&remove, lines.join("\r\n")).map_err(|e| e.to_string())?;
    incus.ps(
        vm,
        &format!(
            "New-Item -ItemType Directory -Force -Path {} | Out-Null\nexit 0",
            ps::quote(COPY_DIR)
        ),
        &scratch()?,
    )?;
    incus.push(&dirs, vm, &guest("dirs"))?;
    incus.push(&remove, vm, &guest("remove"))?;
    if plan.send.is_empty() {
        // Only removals: an empty tar file is still a tar file.
        let code = incus.ps(vm, &copy.receive_removals_only(), &scratch()?)?;
        return match code {
            0 => Ok(()),
            code => Err(format!("the removal in {vm} ended with {code}")),
        };
    }
    let send = dir.join(format!("{}.send", copy.tag));
    let text: String = plan
        .send
        .iter()
        .map(|p| format!("{}\n", p.trim_start_matches('/')))
        .collect();
    std::fs::write(&send, text).map_err(|e| e.to_string())?;
    incus.push(&send, container, &format!("/tmp/{}.send", copy.tag))?;
    let packed = bash_output(incus, container, &copy.pack_script())?;
    let sum = stream_sum(&packed).ok_or_else(|| format!("no sum of the copy: {packed}"))?;
    bash_output(incus, container, &copy.serve_script())?;
    let address = incus
        .ipv4(container)
        .ok_or_else(|| format!("{container} has no address"))?;
    let code = incus.ps(vm, &copy.receive_script(&address, &sum), &scratch()?)?;
    if code != 0 {
        return Err(format!("the copy into {vm} ended with {code}"));
    }
    // A short pause lets the server of the container see the end of the reader.
    std::thread::sleep(Duration::from_millis(200));
    Ok(())
}

impl Copy {
    /// In the VM: removes the files of the list `<tag>.remove`, for a copy that sends none.
    pub fn receive_removals_only(&self) -> String {
        format!(
            r#"$ErrorActionPreference = "Continue"
$dir = {copy_dir}
foreach ($path in Get-Content (Join-Path $dir "{tag}.remove")) {{
    if ($path) {{ Remove-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue }}
}}
Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $dir "{tag}.dirs"), (Join-Path $dir "{tag}.remove")
exit 0"#,
            copy_dir = ps::quote(COPY_DIR),
            tag = self.tag,
        )
    }
}

#[cfg(test)]
#[path = "send_tests.rs"]
mod tests;
