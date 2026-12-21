//! `boards`: renders boards of the design system Quire (`design/quire/`) with headless
//! Microsoft Edge in the Windows VM, as `tools/render-board` does with Chrome on the Mac. A
//! capture of Windows is compared with the board as Edge draws it on Windows, with the
//! fonts and the text rendering of Windows. The covers of the boards are not in git, so a
//! board draws empty cover boxes.

use std::path::Path;
use std::time::Duration;

use crate::incus::{Incus, Result};
use crate::{TREE, ps, scratch, testvm, win_vm};

/// Microsoft Edge of the image.
const EDGE: &str = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe";
/// The folder of the renders in the VM.
const OUT: &str = r"C:\work\boards";

/// The name of a board without `.dc.html`: "Library" for "Library.dc.html".
pub fn board_name(board: &str) -> &str {
    board.strip_suffix(".dc.html").unwrap_or(board)
}

/// The file name of the render of `name`.
pub fn png_name(name: &str, dark: bool) -> String {
    if dark {
        format!("{name}-dark.png")
    } else {
        format!("{name}.png")
    }
}

/// The PowerShell script that writes the page of each board of `names` into the folder of
/// the renders. The page takes `quire.css` of the tree and drops `support.js`. A dark page
/// sets the class `dark` in place of `light` on the window of the board (`.win`, `.desk`,
/// `.rd-win`).
pub fn pages_script(names: &[&str], dark: bool) -> String {
    let list: Vec<String> = names.iter().map(|n| ps::quote(n)).collect();
    let css = format!("file:///{}/design/quire/quire.css", TREE.replace('\\', "/"));
    let scheme = if dark {
        "    $text = $text -replace 'class=\"(win|desk|rd-win) light', 'class=\"$1 dark'\n"
    } else {
        ""
    };
    format!(
        r#"New-Item -ItemType Directory -Force -Path {out} | Out-Null
foreach ($name in @({list})) {{
    $src = Join-Path {tree} "design\quire\$name.dc.html"
    if (-not (Test-Path $src)) {{ Write-Output "no board $src"; exit 1 }}
    $text = [IO.File]::ReadAllText($src)
    $text = $text.Replace('<script src="./support.js"></script>', '')
    $text = $text.Replace('href="quire.css"', 'href="{css}"')
{scheme}    [IO.File]::WriteAllText((Join-Path {out} "$name.html"), $text)
    Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path {out} ("$name" + {suffix}))
}}
exit 0"#,
        out = ps::quote(OUT),
        tree = ps::quote(TREE),
        list = list.join(", "),
        suffix = ps::quote(if dark { "-dark.png" } else { ".png" }),
    )
}

/// The PowerShell script that renders the pages with headless Edge, in the desktop session
/// of the user: Edge does not run as `SYSTEM` (it ends with 1002).
pub fn edge_script(names: &[&str], width: u32, height: u32, dark: bool) -> String {
    let list: Vec<String> = names.iter().map(|n| ps::quote(n)).collect();
    format!(
        r#"foreach ($name in @({list})) {{
    $page = "file:///" + ((Join-Path {out} "$name.html").Replace('\', '/'))
    $png = Join-Path {out} ("$name" + {suffix})
    $edge = @("--headless=new", "--disable-gpu", "--no-first-run", "--hide-scrollbars", "--user-data-dir=C:\work\edge-profile", "--window-size={width},{height}", "--screenshot=$png", $page)
    # Edge leaves processes behind after the screenshot: wait for the file, not for Edge.
    Start-Process -FilePath {edge} -ArgumentList $edge | Out-Null
    $deadline = (Get-Date).AddSeconds(60)
    while (-not (Test-Path $png) -and (Get-Date) -lt $deadline) {{ Start-Sleep -Milliseconds 300 }}
    Start-Sleep -Seconds 1
    Get-Process msedge -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
    if (-not (Test-Path $png)) {{ Write-Output "no render of $name"; exit 1 }}
}}
exit 0"#,
        out = ps::quote(OUT),
        list = list.join(", "),
        edge = ps::quote(EDGE),
        suffix = ps::quote(if dark { "-dark.png" } else { ".png" }),
    )
}
/// Renders `boards` in the VM and copies the PNGs to `target/boards/windows/` of
/// this checkout. Prints the path of each PNG.
pub fn render(incus: &Incus, repo: &Path, args: &[String]) -> Result<i32> {
    let usage = "usage: readwyn-windows boards [--dark] WIDTH HEIGHT Board...";
    let (dark, rest) = match args.split_first() {
        Some((first, rest)) if first == "--dark" => (true, rest),
        _ => (false, args),
    };
    let [width, height, boards @ ..] = rest else {
        return Err(usage.into());
    };
    let width: u32 = width.parse().map_err(|_| usage.to_string())?;
    let height: u32 = height.parse().map_err(|_| usage.to_string())?;
    if boards.is_empty() {
        return Err(usage.into());
    }
    let names: Vec<&str> = boards.iter().map(|b| board_name(b)).collect();
    let vm = win_vm();
    let code = incus.ps(&vm, &pages_script(&names, dark), &scratch()?)?;
    if code != 0 {
        return Ok(code);
    }
    let script = scratch()?.join("render.ps1");
    // A BOM tells Windows PowerShell 5.1 that the file is UTF-8.
    let mut text = b"\xEF\xBB\xBF".to_vec();
    text.extend_from_slice(edge_script(&names, width, height, dark).as_bytes());
    std::fs::write(&script, text).map_err(|e| format!("{}: {e}", script.display()))?;
    incus.push(
        &script,
        &vm,
        &format!("{}/render.ps1", OUT.replace('\\', "/")),
    )?;
    let code = testvm::run_in_session(
        incus,
        &vm,
        &format!(r"powershell -NoProfile -ExecutionPolicy Bypass -File {OUT}\render.ps1"),
        Duration::from_secs(600),
    )?;
    if code != 0 {
        return Ok(code);
    }
    let out = repo.join("target/boards/windows");
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    for name in names {
        let file = png_name(name, dark);
        let local = out.join(&file);
        let guest = format!("{}/{file}", OUT.replace('\\', "/"));
        if !incus.pull(&vm, &guest, &local)? {
            return Err(format!("no render {guest}"));
        }
        println!("{}", local.display());
    }
    Ok(0)
}

#[cfg(test)]
#[path = "boards_tests.rs"]
mod tests;
