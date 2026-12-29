use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use crate::incus::{Incus, Result, exec_prefix};
use crate::locale::Locale;
use crate::{Config, ssh};

const LINUX_SCREENS: [&str; 7] = [
    "lookup-no-dictionary",
    "lookup-downloading",
    "lookup-getting-ready",
    "lookup-download-error",
    "lookup-trying-again",
    "update-app",
    "update-server",
];

/// The screens of the 3D library take the materials of macOS (`tools/readwyn-vm`, `push_l3d_assets`).
fn macos_only(screen: &str) -> bool {
    screen == "sync-access" || screen.starts_with("library-3d-")
}

/// `ryn-vnc capture` stops after 40 screens or when GNOME Shell fails, so each new attempt starts a
/// new session of GNOME.
const ATTEMPTS_IN_VAIN: usize = 5;

/// The exit status of `ryn-vnc capture` (`tools/vnc/src/capture.rs`).
const UNKNOWN_SCREEN: i32 = 3;

pub fn stops_the_attempts(code: Option<i32>) -> bool {
    code == Some(UNKNOWN_SCREEN)
}

pub fn default_screens(readwyn_vm: &str) -> Result<Vec<String>> {
    let mut out: Vec<String> = readwyn_vm
        .lines()
        .find_map(|line| line.strip_prefix(r#"    screens="${SCREENS:-"#))
        .and_then(|rest| rest.strip_suffix(r#"}""#))
        .map(|list| {
            list.split_whitespace()
                .filter(|s| !macos_only(s))
                .map(str::to_owned)
                .collect()
        })
        .ok_or("tools/readwyn-vm: no default list of SCREENS in the case capture")?;
    out.extend(LINUX_SCREENS.iter().map(|s| (*s).to_owned()));
    Ok(out)
}

/// The capture binary reads the same variable
/// (`crates/ryn-ui/tests/capture_parts/readwyn_fonts.rs`).
pub const SCRIPT_FONTS: &str = "RYN_SCRIPT_FONTS";

const SCRIPT_FONTS_IN_VM: &str = "/tmp/script-fonts";

pub fn script_fonts_in(folder: &Path) -> Result<Vec<String>> {
    let has_font = |dir: PathBuf| {
        std::fs::read_dir(dir).is_ok_and(|entries| {
            entries.filter_map(|e| e.ok()).any(|entry| {
                let path = entry.path();
                path.is_file()
                    && path.extension().and_then(|e| e.to_str()).is_some_and(|e| {
                        ["ttf", "otf", "ttc"].contains(&e.to_ascii_lowercase().as_str())
                    })
            })
        })
    };
    let scripts: Vec<String> = crate::fonts::SCRIPTS
        .iter()
        .filter(|script| has_font(folder.join(script.name)))
        .map(|script| script.name.to_owned())
        .collect();
    if scripts.is_empty() {
        let names: Vec<&str> = crate::fonts::SCRIPTS.iter().map(|s| s.name).collect();
        return Err(format!(
            "{SCRIPT_FONTS}: {} has no font file in a folder of a script ({})",
            folder.display(),
            names.join(", ")
        ));
    }
    Ok(scripts)
}

pub fn asked(themes: &[String], screens: &[String]) -> Result<usize> {
    if themes.is_empty() {
        return Err("no themes".into());
    }
    if screens.is_empty() {
        return Err("no screens".into());
    }
    Ok(themes.len() * screens.len())
}

pub fn pending(themes: &[String], screens: &[String], done: impl Fn(&str) -> bool) -> Vec<String> {
    themes
        .iter()
        .flat_map(|t| screens.iter().map(move |s| format!("{t}:{s}")))
        .filter(|pair| !done(&pair.replacen(':', "-", 1)))
        .collect()
}

fn in_attempts(
    pending: impl Fn() -> Vec<String>,
    mut run: impl FnMut(usize, &[String]) -> Result<Option<i32>>,
) -> Result<Vec<String>> {
    let mut pairs = pending();
    let mut attempt = 0;
    let mut in_vain = 0;
    while !pairs.is_empty() && in_vain < ATTEMPTS_IN_VAIN {
        if stops_the_attempts(run(attempt, &pairs)?) {
            return Err(
                "the capture binary of the VM does not know a screen; run build (or install) first"
                    .into(),
            );
        }
        attempt += 1;
        let left = pending();
        in_vain = if left.len() < pairs.len() {
            0
        } else {
            in_vain + 1
        };
        pairs = left;
    }
    Ok(pairs)
}

fn words(variable: &str, default: &str) -> Vec<String> {
    std::env::var(variable)
        .unwrap_or_else(|_| default.to_owned())
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

pub fn capture(incus: &Incus, config: &Config, locale: Option<&Locale>, out: &Path) -> Result<i32> {
    let vm = &config.vm;
    let themes = words("THEMES", "light dark");
    let screens = match std::env::var("SCREENS") {
        Ok(list) => list.split_whitespace().map(str::to_owned).collect(),
        Err(_) => {
            let script = std::fs::read_to_string(config.repo.join("tools/readwyn-vm"))
                .map_err(|e| format!("tools/readwyn-vm: {e}"))?;
            default_screens(&script)?
        }
    };
    let count = asked(&themes, &screens)?;
    std::fs::create_dir_all(out).map_err(|e| format!("{}: {e}", out.display()))?;
    let keep = std::env::var_os("KEEP").is_some();
    let started = SystemTime::now();
    let client = crate::vnc_client()?;
    let mut setenv = String::new();
    if let Some(locale) = locale {
        incus.up(vm, Duration::from_secs(300))?;
        incus.sh_ok(vm, None, &crate::locale::generate_script(locale))?;
        for (name, value) in locale.env() {
            setenv.push_str(&format!("{name}={value} "));
        }
        setenv.push_str(&format!(
            "{}={} ",
            ryn_knobs::LANGUAGE.name(),
            locale.app_language()
        ));
    }
    let script_fonts = std::env::var_os(SCRIPT_FONTS).map(PathBuf::from);
    if let Some(folder) = &script_fonts {
        let scripts = script_fonts_in(folder)?;
        eprintln!(
            "capture: the Readwyn fonts of {} from {}",
            scripts.join(", "),
            folder.display()
        );
        setenv.push_str(&format!("{SCRIPT_FONTS}={SCRIPT_FONTS_IN_VM} "));
    }
    let mut pushed = false;
    let left = || {
        pending(&themes, &screens, |stem| {
            out.join(format!("{stem}.png"))
                .metadata()
                .and_then(|m| m.modified())
                .is_ok_and(|t| keep || t >= started)
        })
    };
    let missing = in_attempts(left, |attempt, pairs| {
        if incus.state(vm)?.as_deref() != Some("Running") {
            pushed = false;
        }
        incus.up(vm, Duration::from_secs(300))?;
        if !pushed {
            push_samples(incus, config, script_fonts.as_deref())?;
            pushed = true;
        }
        prepare(incus, config, attempt > 0)?;
        let password = crate::vnc_password(incus, vm)?;
        let address = incus.ipv4(vm).ok_or("the VM has no address")?;
        let forward = ssh::VncRoute::open(incus.remote(), &address, crate::VNC_PORT)?;
        let prefix = exec_prefix(&incus.name(vm), Some(&config.user)).join(" ");
        let status = Command::new(&client)
            .arg("capture")
            .arg(vm)
            .arg(forward.server())
            .arg(&password)
            .arg(out)
            .args(pairs)
            .env("RYN_CAPTURE_SYSTEM", "linux")
            .env("RYN_VNC_EXEC", format!("incus {prefix}"))
            .env("RYN_CAPTURE_SETENV", setenv.trim())
            .status()
            .map_err(|e| format!("ryn-vnc: {e}"))?;
        drop(forward);
        eprintln!("capture: attempt {} ended with {status}", attempt + 1);
        Ok(status.code())
    })?;
    println!("{}", out.display());
    println!(
        "capture: {} of {count} captures",
        count.saturating_sub(missing.len())
    );
    if missing.is_empty() {
        Ok(0)
    } else {
        eprintln!("capture: no capture of {}", missing.join(" "));
        Ok(1)
    }
}

fn push_samples(incus: &Incus, config: &Config, script_fonts: Option<&Path>) -> Result<()> {
    let user = Some(&config.user);
    incus.sh_ok(
        &config.vm,
        user,
        &format!(
            "test -x {dir}/ryn-capture || {{ echo 'no capture binary; run: build' >&2; exit 1; }}
             cp {dir}/ryn-capture /tmp/ryn-capture.new && mv -f /tmp/ryn-capture.new /tmp/ryn-capture
             mkdir -p /tmp/comic-pages
             rm -rf {SCRIPT_FONTS_IN_VM}",
            dir = crate::BIN_DIR
        ),
    )?;
    if let Some(folder) = script_fonts {
        crate::push_folder(incus, &config.vm, user, folder, SCRIPT_FONTS_IN_VM)?;
    }
    if let Some(folder) = std::env::var_os("RYN_COMIC_PAGES") {
        crate::push_folder(
            incus,
            &config.vm,
            user,
            &PathBuf::from(folder),
            "/tmp/comic-pages",
        )?;
    }
    Ok(())
}

fn prepare(incus: &Incus, config: &Config, new: bool) -> Result<()> {
    let vm = &config.vm;
    if new {
        for _ in 0..5 {
            let _ = incus.sh(vm, None, "systemctl restart gdm3");
            std::thread::sleep(Duration::from_secs(20));
            if crate::session_ready(incus, config, Duration::from_secs(60)) {
                break;
            }
        }
    }
    if !crate::session_ready(incus, config, Duration::from_secs(180)) {
        return Err("the desktop session did not start".into());
    }
    crate::screen_mode(incus, config)?;
    let _ = incus.sh(
        vm,
        Some(&config.user),
        "export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus
         timeout 60 bash -c 'gsettings set org.gnome.mutter auto-maximize false
            gsettings set org.gnome.shell.extensions.dash-to-dock dock-fixed false
            gsettings set org.gnome.shell.extensions.dash-to-dock autohide true
            gsettings set org.gnome.desktop.notifications show-banners false' || true",
    );
    Ok(())
}

#[cfg(test)]
#[path = "capture_tests.rs"]
mod tests;
