use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::xwin::vm_path;
use crate::{linux, ps, scratch};

pub const MANIFEST: &str = r"C:\work\sent.sums";

const COPY_DIR: &str = r"C:\work\copy";

/// The Linux driver serves its copies on 7070 to 8069 in the same containers.
const COPY_PORTS: (u16, u16) = (8100, 9100);

const TAG_PREFIX: &str = "readwyn-wincopy-";

pub type Sums = BTreeMap<String, String>;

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

pub fn render_sums(sums: &Sums) -> String {
    sums.iter()
        .map(|(path, sum)| format!("{sum} {path}\n"))
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub send: Vec<String>,
    pub remove: Vec<String>,
}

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

/// NTFS keeps two names that differ only in case as one file: a removal of the old name would delete
/// the new file.
fn without_other_case(mut old: Sums, new: &Sums) -> Sums {
    let names: BTreeSet<String> = new.keys().map(|path| path.to_lowercase()).collect();
    old.retain(|path, _| new.contains_key(path) || !names.contains(&path.to_lowercase()));
    old
}

fn pending(old: &Sums, plan: &Plan) -> Sums {
    let mut sums = old.clone();
    for path in plan.send.iter().chain(&plan.remove) {
        sums.insert(path.clone(), "0".repeat(64));
    }
    sums
}

/// `tar.exe` of Windows (bsdtar 3.8) does not make a folder above a file of the archive.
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

/// A server ends by itself after `SERVES` readers of at most `SERVE_SECONDS` each.
const SERVES: u32 = 5;
const SERVE_SECONDS: u32 = 900;

/// Two copies can run at one time in one container, so each has its own port and file names.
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

    pub fn sums_script(&self) -> String {
        format!(
            "cd / && xargs -r -d '\\n' -a /tmp/{tag}.list sha256sum -- 2>/dev/null; true",
            tag = self.tag
        )
    }

    pub fn pack_script(&self) -> String {
        format!(
            r#"set -euo pipefail
{stop_old_copies}
tar -cf /tmp/{tag}.tar -C / -T /tmp/{tag}.send
sha256sum /tmp/{tag}.tar"#,
            stop_old_copies = stop_old_copies("/tmp"),
            tag = self.tag
        )
    }

    pub fn serve_script(&self) -> String {
        let inner = format!(
            r#"echo $$ >/tmp/{tag}.pid; size=$(stat -c %s /tmp/{tag}.tar); for _ in $(seq {SERVES}); do {{ printf "HTTP/1.0 200 OK\r\nContent-Length: %s\r\nContent-Type: application/x-tar\r\n\r\n" "$size"; cat /tmp/{tag}.tar; }} | timeout --foreground {SERVE_SECONDS} nc -N -l {port} >/dev/null || true; done"#,
            tag = self.tag,
            port = self.port
        );
        format!(
            "setsid nohup bash -c {} </dev/null >/dev/null 2>&1 &\nsleep 1",
            linux::bash_line("", &[inner]).trim_start()
        )
    }

    pub fn stop_script(&self) -> String {
        format!(
            r#"kill -TERM -- -"$(cat /tmp/{tag}.pid 2>/dev/null)" 2>/dev/null || true
rm -f /tmp/{tag}.pid /tmp/{tag}.tar /tmp/{tag}.list /tmp/{tag}.send"#,
            tag = self.tag
        )
    }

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

fn stop_old_copies(dir: &str) -> String {
    let minutes = SERVES * SERVE_SECONDS / 60;
    format!(
        r#"for pid_file in $(find {dir} -maxdepth 1 -name '{TAG_PREFIX}*.pid' -mmin +{minutes}); do
    pid=$(cat "$pid_file" 2>/dev/null || true)
    if [[ "$pid" =~ ^[0-9]+$ ]]; then
        kill -TERM -- "-$pid" 2>/dev/null || true
    fi
    rm -f "${{pid_file%.pid}}".*
done"#
    )
}

pub fn stream_sum(output: &str) -> Option<String> {
    output
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .find(|word| word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_owned)
}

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
    let manifest = dir.join("sent.sums");
    let old = if incus.pull(vm, MANIFEST, &manifest)? {
        parse_sums(&std::fs::read_to_string(&manifest).unwrap_or_default())
    } else {
        Sums::new()
    };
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
    let old = without_other_case(old, &new);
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
    // A copy that fails or stops can leave each of these files old or new, so none keeps its sum.
    std::fs::write(&manifest, render_sums(&pending(&old, &plan))).map_err(|e| e.to_string())?;
    let result = copy_files(incus, container, vm, &copy, &plan, &manifest, &dir);
    let _ = bash_output(incus, container, &copy.stop_script());
    result?;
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
    manifest: &std::path::Path,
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
    incus.push(manifest, vm, MANIFEST)?;
    incus.push(&dirs, vm, &guest("dirs"))?;
    incus.push(&remove, vm, &guest("remove"))?;
    if plan.send.is_empty() {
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
