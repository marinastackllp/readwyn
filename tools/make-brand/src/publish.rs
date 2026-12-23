//! `actool` does not give the same bytes twice: each run gives a new SHA-256. Run the tool only for
//! a changed icon, and upload its files with the table.

use std::path::Path;
use std::process::Command;

use crate::theme::THEMES;

pub const ACTOOL_OPTIONS: [(&str, &str); 6] = [
    ("--app-icon", "Readwyn"),
    ("--platform", "macosx"),
    ("--target-device", "mac"),
    ("--minimum-deployment-target", "11.0"),
    ("--enable-on-demand-resources", "NO"),
    ("--development-region", "en"),
];

pub const TABLE: &str = "crates/ryn-assets/src/accent_icons_table.rs";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Published {
    pub accent: String,
    pub size: u64,
    pub sha256: String,
}

pub fn table(icons: &[Published]) -> String {
    let mut out = String::from(
        "//! `cargo run --release -p ryn-make-brand -- publish-icons OUT` writes this file: do not edit it.\n\n\
         use crate::accent_icons::IconFile;\n\n\
         pub(crate) const ICONS: &[IconFile] = &[\n",
    );
    for icon in icons {
        out.push_str(&format!(
            "    IconFile {{\n        accent: \"{}\",\n        size: {},\n        sha256: \"{}\",\n    }},\n",
            icon.accent, icon.size, icon.sha256
        ));
    }
    out.push_str("];\n");
    out
}

fn compile(repo: &Path, accent: &str, work: &Path) -> Result<Vec<u8>, String> {
    std::fs::create_dir_all(work).map_err(|e| format!("cannot make {}: {e}", work.display()))?;
    let mut command = Command::new("xcrun");
    command
        .arg("actool")
        .arg(repo.join(format!("design/brand/app-icon/{accent}/Readwyn.icon")))
        .arg("--compile")
        .arg(work)
        .arg("--output-partial-info-plist")
        .arg(work.join("partial.plist"));
    for (option, value) in ACTOOL_OPTIONS {
        command.arg(option).arg(value);
    }
    let output = command
        .output()
        .map_err(|e| format!("cannot run actool: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "actool failed for {accent}: {}",
            String::from_utf8_lossy(&output.stdout)
        ));
    }
    let car = work.join("Assets.car");
    std::fs::read(&car).map_err(|e| format!("{}: {e}", car.display()))
}

pub fn publish_icons(repo: &Path, out: &Path) -> Result<Vec<Published>, String> {
    let hosted = out.join("icons");
    std::fs::create_dir_all(&hosted)
        .map_err(|e| format!("cannot make {}: {e}", hosted.display()))?;
    let mut icons = Vec::new();
    for (accent, _) in THEMES.iter().filter(|(name, _)| *name != "cobalt") {
        let data = compile(repo, accent, &out.join("actool").join(accent))?;
        let sha256 = ryn_hash::sha256_hex(&data);
        let file = hosted.join(&sha256);
        std::fs::write(&file, &data).map_err(|e| format!("{}: {e}", file.display()))?;
        icons.push(Published {
            accent: (*accent).to_owned(),
            size: data.len() as u64,
            sha256,
        });
    }
    let table_file = repo.join(TABLE);
    std::fs::write(&table_file, table(&icons))
        .map_err(|e| format!("{}: {e}", table_file.display()))?;
    Ok(icons)
}

#[cfg(test)]
#[path = "publish_tests.rs"]
mod tests;
