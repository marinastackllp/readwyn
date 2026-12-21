//! The share images of the website: `tools/site share`.
//!
//! A share image is the picture that a link preview shows (Open Graph and Twitter cards,
//! `docs/website/site.md`, "Search"). The tool makes one JPEG of 1200 × 630 for each light capture
//! of `site/static/captures/{mac,linux}/` and writes it to
//! `site/static/share/<system>-<screen>.jpg`. A capture that is much wider than the share
//! image (its ratio at least 1.2 times 1200 : 630) is scaled to the width and cut at the
//! middle. Every other capture (a window of 1280 × 800, a settings window) is scaled to
//! 570 px high and stands at the middle of a white page. Run it after
//! `tools/site assets`. It needs ImageMagick.

use std::path::Path;
use std::process::Command;

const W: u32 = 1200;
const H: u32 = 630;
/// `--reader-page` of the light scheme.
const PAGE: &str = "#ffffff";

fn fit(w: u32, h: u32) -> Vec<String> {
    let wide = f64::from(w) / f64::from(h) >= f64::from(W) / f64::from(H) * 1.2;
    let options: Vec<String> = if wide {
        vec![
            "-resize".into(),
            format!("{W}x"),
            "-gravity".into(),
            "center".into(),
            "-extent".into(),
            format!("{W}x{H}"),
        ]
    } else {
        vec![
            "-resize".into(),
            format!("x{}", H - 60),
            "-background".into(),
            PAGE.into(),
            "-gravity".into(),
            "center".into(),
            "-extent".into(),
            format!("{W}x{H}"),
        ]
    };
    options
}

fn magick(args: &[&str]) -> Result<String, String> {
    let out = Command::new("magick")
        .args(args)
        .output()
        .map_err(|e| format!("magick: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "magick {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn run(repo: &Path) -> Result<bool, String> {
    let captures = repo.join("site/static/captures");
    let out_dir = repo.join("site/static/share");
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    for system in ["mac", "linux"] {
        let mut files: Vec<_> = std::fs::read_dir(captures.join(system))
            .map(|dir| dir.flatten().map(|e| e.path()).collect())
            .unwrap_or_default();
        files.sort();
        for capture in files {
            let Some(file) = capture.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let Some(screen) = file
                .strip_prefix("light-")
                .and_then(|f| f.strip_suffix(".webp"))
            else {
                continue;
            };
            let out = out_dir.join(format!("{system}-{screen}.jpg"));
            let source = capture.to_string_lossy();
            let size = magick(&["identify", "-format", "%w %h", &source])?;
            let mut parts = size.split_whitespace().map(str::parse::<u32>);
            let (Some(Ok(w)), Some(Ok(h))) = (parts.next(), parts.next()) else {
                return Err(format!("{source}: no size in {size:?}"));
            };
            let fit = fit(w, h);
            let target = out.to_string_lossy();
            let mut args: Vec<&str> = vec![&source];
            args.extend(fit.iter().map(String::as_str));
            args.extend([
                "-strip",
                "-quality",
                "82",
                "-sampling-factor",
                "4:2:0",
                &target,
            ]);
            magick(&args)?;
            println!("{}", out.strip_prefix(repo).unwrap_or(&out).display());
        }
    }
    Ok(true)
}

#[cfg(test)]
#[path = "share_tests.rs"]
mod tests;
