//! No path comes from the environment. The probe only reads, and the ladder removes only the paths
//! of the plan that this side checked against [`Where::roots`].
//! The caller holds the lease, so a cargo, rustc, or clippy process in the VM is a build outside
//! the leases, and the cleanup removes nothing.

use std::path::{Path, PathBuf};

pub use super::MIN_FREE_GIB;

/// One line `TIME HOST CHECKOUT`. TIME is the time of the last send in seconds since 1970, by the
/// clock of the VM.
pub const TREE_USE: &str = "target/.journeys-use";

pub const STALE_AFTER: u64 = 24 * 60 * 60;

/// `ryn-journeys` writes this file when it installs its guest (`MARKER` in
/// `tools/journeys/src/vm.rs`). A computer of a user has none.
pub const VM_MARKER: &str = "/etc/ryn-journeys-vm";

pub const VM_USER: &str = "admin";
pub const VM_HOME: &str = "/Users/admin";

pub const STAND_IN_MARKER: &str = ".ryn-disk-stand-in";

/// With it, the cleanup never decides that a checkout of this computer is gone.
pub const UNKNOWN_HOST: &str = "unknown";

/// The ladder is one argument of `sh -c`, and one argument is at most 128 KiB on Linux: 1,000 of
/// the longest real paths stay under 120 KiB.
pub const MOST_TEMPORARY_FILES: usize = 1000;

const LINE: &str = "ryn-disk: ";

const KIB_IN_GIB: u64 = 1024 * 1024;

const BUSY: &str = "ps axo pid=,comm= | awk '$2 ~ /(^|\\/)(cargo|rustc|clippy-driver)$/ { print \"ryn-disk: busy \" $1 \" \" $2 }'";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Where {
    Vm(OverOrchardSsh),
    StandIn(PathBuf),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverOrchardSsh(());

impl Where {
    pub fn vm_over_orchard_ssh() -> Where {
        Where::Vm(OverOrchardSsh(()))
    }

    fn root(&self) -> String {
        match self {
            Where::Vm(_) => VM_HOME.to_owned(),
            Where::StandIn(dir) => dir.to_string_lossy().trim_end_matches('/').to_owned(),
        }
    }

    pub fn roots(&self) -> Vec<String> {
        match self {
            Where::Vm(_) => VM_ROOTS.map(str::to_owned).to_vec(),
            Where::StandIn(_) => vec![format!("{}/", self.root())],
        }
    }

    fn header(&self) -> String {
        match self {
            Where::Vm(_) => format!(
                "{guard}\
                 root={VM_HOME}\n\
                 temp_1=/private/tmp\n\
                 {user_temp}",
                guard = vm_guard(),
                user_temp = user_temp(),
            ),
            Where::StandIn(_) => {
                let root = self.root();
                if root.is_empty() || root.contains(['\'', '\n', '\t']) {
                    return format!("{REFUSE}refuse \"the stand-in folder has no plain path\"\n");
                }
                format!(
                    "{REFUSE}\
                     root='{root}'\n\
                     [ -f \"$root/{STAND_IN_MARKER}\" ] || refuse \"$root has no {STAND_IN_MARKER}\"\n\
                     temp_1=\"$root/tmp\"\n\
                     temp_2=\"$root/tmp\"\n"
                )
            }
        }
    }

    fn largest_words(&self) -> &'static str {
        match self {
            Where::Vm(_) => {
                "/System/Library/AssetsV2 /Library/Developer/CoreSimulator /Applications/*"
            }
            Where::StandIn(_) => "",
        }
    }
}

const REFUSE: &str = "set -u\nrefuse() { echo \"ryn-disk: refused $*\"; exit 3; }\n";

pub const VM_ROOTS: [&str; 3] = ["/Users/admin/", "/private/tmp/", "/private/var/folders/"];

/// A test whose stand-in `orchard` runs the script on its own computer can run in the VM: the check
/// of `CARGO_MANIFEST_DIR` stops it.
pub fn vm_guard() -> String {
    format!(
        "{REFUSE}\
         [ -z \"${{CARGO_MANIFEST_DIR:-}}\" ] || refuse \"a cargo process runs the script: a test with a stand-in orchard\"\n\
         [ \"$(uname -s)\" = Darwin ] || refuse \"the system is not macOS\"\n\
         [ \"$(/usr/sbin/sysctl -n kern.hv_vmm_present 2>/dev/null)\" = 1 ] || refuse \"the machine is not a VM\"\n\
         [ -f {VM_MARKER} ] || refuse \"{VM_MARKER} is not there: the machine is no Readwyn VM; docs/information/vm-macos.md (Setup, start, and stop) gives the step that writes it\"\n\
         [ \"$(id -un)\" = {VM_USER} ] || refuse \"the user is not {VM_USER}\"\n\
         [ \"${{HOME:-}}\" = {VM_HOME} ] || refuse \"HOME is not {VM_HOME}\"\n"
    )
}

fn user_temp() -> String {
    "temp_2=$(getconf DARWIN_USER_TEMP_DIR 2>/dev/null) || refuse \"getconf gives no temporary folder of the user\"\n\
     case \"$temp_2\" in *'\n'*) refuse \"the temporary folder of the user has a line end\" ;; esac\n\
     case \"$temp_2\" in /var/folders/?*) temp_2=/private$temp_2 ;; esac\n\
     case \"$temp_2\" in /private/var/folders/?*) ;; *) refuse \"the temporary folder of the user is not under /private/var/folders\" ;; esac\n\
     case \"$temp_2\" in *..*) refuse \"the temporary folder of the user has ..\" ;; esac\n\
     temp_2=${temp_2%/}\n"
        .to_owned()
}

#[cfg(test)]
pub(crate) fn scripts_of_the_vm(plan: &Plan) -> [String; 2] {
    let place = Where::vm_over_orchard_ssh();
    [probe_script(&place), ladder_script(&place, plan, 1)]
}

/// The login shell of the VM is zsh, which fails on a pattern without a match and does not split a
/// variable into words.
fn in_sh(script: &str) -> String {
    format!("/bin/sh <<'RYN_DISK_SCRIPT'\n{script}\nRYN_DISK_SCRIPT\n")
}

/// A name with a character outside `[A-Za-z0-9._-]` is left out: each line holds one whole path.
pub fn probe_script(place: &Where) -> String {
    in_sh(&format!(
        "{header}\
         echo \"{LINE}free $(df -Pk /System/Volumes/Data | awk 'END {{ print $4 }}')\"\n\
         echo \"{LINE}now $(date +%s)\"\n\
         {BUSY}\n\
         for t in \"$root\"/journeys-tree-*; do\n\
         \x20   [ -d \"$t\" ] || continue\n\
         \x20   n=${{t##*/}}\n\
         \x20   case \"$n\" in *[!A-Za-z0-9._-]*) continue ;; esac\n\
         \x20   use=$(head -n 1 \"$t/{TREE_USE}\" 2>/dev/null)\n\
         \x20   printf '{LINE}tree\\t%s\\t%s\\n' \"$n\" \"$use\"\n\
         done\n\
         plan() {{ printf '{LINE}plan\\t%s\\t%s\\n' \"$1\" \"$2\"; }}\n\
         [ -e \"$root/readwyn-check/target/repair-tests\" ] && plan 1 \"$root/readwyn-check/target/repair-tests\"\n\
         old() {{\n\
         \x20   for p in \"$@\"; do\n\
         \x20       [ -e \"$p\" ] || continue\n\
         \x20       case \"$p\" in *[!A-Za-z0-9._/-]*) continue ;; esac\n\
         \x20       find \"$p\" -maxdepth 0 -mmin +1440 -exec printf '{LINE}plan\\t1\\t%s\\n' {{}} \\;\n\
         \x20   done\n\
         }}\n\
         for d in \"$temp_1\" \"$temp_2\"; do\n\
         \x20   [ -d \"$d\" ] && [ ! -L \"$d\" ] || continue\n\
         \x20   old \"$d\"/.tmp* \"$d\"/journeys-*.plist\n\
         \x20   [ -L \"$d/journeys\" ] || old \"$d\"/journeys/*\n\
         \x20   [ \"$temp_2\" = \"$temp_1\" ] && break\n\
         done\n\
         [ -e \"$root/readwyn-check/target/debug/incremental\" ] && plan 2 \"$root/readwyn-check/target/debug/incremental\"\n\
         [ -e \"$root/readwyn-check/target\" ] && plan 3 \"$root/readwyn-check/target\"\n\
         echo \"{LINE}end\"",
        header = place.header(),
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeUse {
    pub time: u64,
    pub host: String,
    pub checkout: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub free_kib: u64,
    pub now: u64,
    pub busy: Vec<String>,
    pub trees: Vec<(String, Option<TreeUse>)>,
    pub plan: Vec<(u8, String)>,
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(|l| l.trim_end().strip_prefix(LINE))
}

fn word_of(line: &str) -> (&str, &str) {
    line.split_once(['\t', ' ']).unwrap_or((line, ""))
}

fn refused(text: &str) -> Option<String> {
    lines(text)
        .find_map(|l| l.strip_prefix("refused "))
        .map(str::to_owned)
}

/// Each runner of `orchard ssh` gives its output through this function, so that a refusal keeps its
/// reason.
pub fn answer(passed: bool, text: String, fail: impl FnOnce() -> String) -> Result<String, String> {
    if passed || refused(&text).is_some() {
        Ok(text)
    } else {
        Err(fail())
    }
}

pub fn parse_probe(text: &str) -> Result<Probe, String> {
    if let Some(why) = refused(text) {
        return Err(format!("the cleanup of the macOS VM refused to run: {why}"));
    }
    let mut free_kib = None;
    let mut probe = Probe {
        free_kib: 0,
        now: 0,
        busy: Vec::new(),
        trees: Vec::new(),
        plan: Vec::new(),
    };
    let mut ended = false;
    for line in lines(text) {
        let (word, rest) = word_of(line);
        match word {
            "free" => free_kib = rest.trim().parse().ok(),
            "now" => probe.now = rest.trim().parse().unwrap_or(0),
            "busy" => probe.busy.push(rest.trim().to_owned()),
            "tree" => {
                let (name, mark) = rest.split_once('\t').unwrap_or((rest, ""));
                probe.trees.push((name.to_owned(), tree_use(mark)));
            }
            "plan" => {
                if let Some((rung, path)) = rest.split_once('\t')
                    && let Ok(rung) = rung.parse()
                {
                    probe.plan.push((rung, path.to_owned()));
                }
            }
            "end" => ended = true,
            _ => {}
        }
    }
    if !ended {
        return Err("the probe of the disk of the macOS VM did not end".to_owned());
    }
    probe.free_kib =
        free_kib.ok_or_else(|| "the macOS VM did not give its free space".to_owned())?;
    Ok(probe)
}

fn tree_use(mark: &str) -> Option<TreeUse> {
    let mut parts = mark.trim().splitn(3, ' ');
    let time = parts.next()?.parse().ok()?;
    let host = parts.next()?.to_owned();
    let checkout = parts.next()?.to_owned();
    (!host.is_empty() && !checkout.is_empty()).then_some(TreeUse {
        time,
        host,
        checkout,
    })
}

pub fn host_name() -> String {
    std::process::Command::new("hostname")
        .output()
        .ok()
        .and_then(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .map(|l| l.trim().to_owned())
        })
        .filter(|name| !name.is_empty() && !name.contains(char::is_whitespace))
        .unwrap_or_else(|| UNKNOWN_HOST.to_owned())
}

pub fn stale_trees(
    probe: &Probe,
    host: &str,
    exists: &dyn Fn(&Path) -> bool,
    keep: &[String],
) -> Vec<String> {
    probe
        .trees
        .iter()
        .filter(|(name, _)| !keep.contains(name))
        .filter(|(_, mark)| match mark {
            None => true,
            Some(mark) => {
                probe.now.saturating_sub(mark.time) > STALE_AFTER
                    || (host != UNKNOWN_HOST
                        && mark.host == host
                        && !exists(Path::new(&mark.checkout)))
            }
        })
        .map(|(name, _)| name.clone())
        .filter(|name| is_tree_name(name))
        .collect()
}

fn is_tree_name(name: &str) -> bool {
    name.strip_prefix("journeys-tree-").is_some_and(|rest| {
        !rest.is_empty()
            && !rest.contains("..")
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub stale: Vec<String>,
    pub temporary: Vec<String>,
    pub incremental: Option<String>,
    pub target: Option<String>,
}

pub fn checked_plan(place: &Where, probe: &Probe, trees: &[String]) -> Result<Plan, String> {
    let roots = place.roots();
    let root = place.root();
    let check = |path: &str| -> Result<String, String> {
        let plain = path.starts_with('/')
            && !path.contains(['\'', '\t', '\n', '\r'])
            && !path[1..]
                .split('/')
                .any(|part| part.is_empty() || part == "." || part == "..");
        let inside = roots
            .iter()
            .any(|r| path.starts_with(r.as_str()) && path.len() > r.len());
        if plain && inside {
            Ok(path.to_owned())
        } else {
            Err(format!(
                "the cleanup of the macOS VM refused to run: its plan names {path}, which is \
                 not inside {}",
                roots.join(" or ")
            ))
        }
    };
    let mut plan = Plan::default();
    for tree in trees.iter().filter(|t| is_tree_name(t)) {
        plan.stale.push(check(&format!("{root}/{tree}"))?);
    }
    for (rung, path) in &probe.plan {
        let path = check(path)?;
        match rung {
            1 if path.ends_with("/readwyn-check/target/repair-tests") => plan.stale.push(path),
            1 if plan.temporary.len() < MOST_TEMPORARY_FILES => plan.temporary.push(path),
            1 => {}
            2 => plan.incremental = Some(path),
            3 => plan.target = Some(path),
            _ => return Err(format!("the plan of the cleanup has the rung {rung}")),
        }
    }
    Ok(plan)
}

pub fn ladder_script(place: &Where, plan: &Plan, limit_kib: u64) -> String {
    let root = place.root();
    let shown = |path: &str| match path.strip_prefix(&root) {
        Some(rest) => format!("~{rest}"),
        None => path.to_owned(),
    };
    let remove = |path: &str| format!("remove '{path}' '{}'\n", shown(path));
    let stale: String = plan.stale.iter().map(|p| remove(p)).collect();
    let temporary: String = plan
        .temporary
        .iter()
        .map(|p| format!("temporary '{p}'\n"))
        .collect();
    let rung = |path: &Option<String>| match path {
        Some(path) => format!(
            "if [ \"$f\" -lt \"$limit\" ]; then\n{}f=$(free); say \"free $f\"\nfi\n",
            remove(path)
        ),
        None => String::new(),
    };
    in_sh(&format!(
        "{header}\
         limit={limit_kib}\n\
         free() {{ df -Pk /System/Volumes/Data | awk 'END {{ print $4 }}'; }}\n\
         say() {{ echo \"{LINE}$*\"; }}\n\
         remove() {{ if [ -e \"$1\" ]; then rm -rf \"$1\" && say \"removed $2\"; fi; }}\n\
         old=0\n\
         temporary() {{ if [ -e \"$1\" ] && [ ! -L \"${{1%/*}}\" ]; then rm -rf \"$1\" && old=$((old + 1)); fi; }}\n\
         busy=$({BUSY})\n\
         if [ -n \"$busy\" ]; then echo \"$busy\"; say end; exit 0; fi\n\
         f=$(free); say \"free $f\"\n\
         if [ \"$f\" -lt \"$limit\" ]; then\n\
         {stale}{temporary}\
         [ \"$old\" -gt 0 ] && say \"removed $old temporary files older than 24 hours\"\n\
         f=$(free); say \"free $f\"\n\
         fi\n\
         {incremental}{target}\
         if [ \"$f\" -lt \"$limit\" ]; then\n\
         \x20   for p in \"$root\"/* \"$root\"/.[!.]* {largest}; do\n\
         \x20       [ -e \"$p\" ] && du -sk \"$p\" 2>/dev/null\n\
         \x20   done | sort -rn | head -n 8 | while read -r k p; do say \"largest $k $p\"; done\n\
         fi\n\
         say end",
        header = place.header(),
        incremental = rung(&plan.incremental),
        target = rung(&plan.target),
        largest = place.largest_words(),
    ))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleanup {
    pub free_kib: u64,
    pub removed: Vec<String>,
    pub busy: Vec<String>,
    pub largest: Vec<(u64, String)>,
}

pub fn parse_ladder(text: &str) -> Result<Cleanup, String> {
    if let Some(why) = refused(text) {
        return Err(format!("the cleanup of the macOS VM refused to run: {why}"));
    }
    let mut cleanup = Cleanup {
        free_kib: 0,
        removed: Vec::new(),
        busy: Vec::new(),
        largest: Vec::new(),
    };
    let mut ended = false;
    for line in lines(text) {
        let (word, rest) = word_of(line);
        match word {
            "free" => cleanup.free_kib = rest.trim().parse().unwrap_or(cleanup.free_kib),
            "removed" => cleanup.removed.push(rest.trim().to_owned()),
            "busy" => cleanup.busy.push(rest.trim().to_owned()),
            "largest" => {
                if let Some((kib, path)) = rest.split_once(' ')
                    && let Ok(kib) = kib.parse()
                {
                    cleanup.largest.push((kib, path.to_owned()));
                }
            }
            "end" => ended = true,
            _ => {}
        }
    }
    if ended {
        Ok(cleanup)
    } else {
        Err("the cleanup of the disk of the macOS VM did not end".to_owned())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Space {
    Enough {
        free_gib: u64,
        note: Option<String>,
    },
    /// `full` is true if the cleanup ran to its end and the space is still under the limit: then
    /// only the owner can free the disk.
    Short {
        why: String,
        full: bool,
    },
    Refused {
        why: String,
    },
}

pub fn make_space(
    place: &Where,
    keep: &[String],
    vm: &mut dyn FnMut(&str) -> Result<String, String>,
) -> Space {
    let probe = vm(&probe_script(place));
    make_space_after(place, keep, probe, vm)
}

pub fn make_space_after(
    place: &Where,
    keep: &[String],
    probe: Result<String, String>,
    vm: &mut dyn FnMut(&str) -> Result<String, String>,
) -> Space {
    make_space_for(
        place,
        keep,
        probe,
        vm,
        MIN_FREE_GIB * KIB_IN_GIB,
        &host_name(),
        &|p| p.exists(),
    )
}

pub fn make_space_for(
    place: &Where,
    keep: &[String],
    probe: Result<String, String>,
    vm: &mut dyn FnMut(&str) -> Result<String, String>,
    limit_kib: u64,
    host: &str,
    exists: &dyn Fn(&Path) -> bool,
) -> Space {
    let limit_gib = limit_kib / KIB_IN_GIB;
    let refused = |why: String| Space::Refused {
        why: one_line(&why),
    };
    let probe = match probe.and_then(|text| parse_probe(&text)) {
        Ok(probe) => probe,
        Err(e) => return refused(format!("{e}: no build ran")),
    };
    if probe.free_kib >= limit_kib {
        return Space::Enough {
            free_gib: probe.free_kib / KIB_IN_GIB,
            note: None,
        };
    }
    let free = probe.free_kib / KIB_IN_GIB;
    if !probe.busy.is_empty() {
        return Space::Short {
            why: busy_why(free, limit_gib, &probe.busy),
            full: false,
        };
    }
    let stale = stale_trees(&probe, host, exists, keep);
    let plan = match checked_plan(place, &probe, &stale) {
        Ok(plan) => plan,
        Err(e) => return refused(format!("{e}: no build ran")),
    };
    let cleanup = match vm(&ladder_script(place, &plan, limit_kib)).and_then(|t| parse_ladder(&t)) {
        Ok(cleanup) => cleanup,
        Err(e) => {
            return refused(format!(
                "the macOS VM has {free} GiB free; a build needs {limit_gib} GiB, and {e}: no \
                 build ran"
            ));
        }
    };
    if !cleanup.busy.is_empty() {
        return Space::Short {
            why: busy_why(free, limit_gib, &cleanup.busy),
            full: false,
        };
    }
    let after = cleanup.free_kib / KIB_IN_GIB;
    let removed = if cleanup.removed.is_empty() {
        "nothing".to_owned()
    } else {
        cleanup.removed.join(", ")
    };
    if cleanup.free_kib >= limit_kib {
        return Space::Enough {
            free_gib: after,
            note: Some(format!(
                "the cleanup of the macOS VM removed {removed}: {after} GiB free"
            )),
        };
    }
    let largest: Vec<String> = cleanup
        .largest
        .iter()
        .map(|(kib, path)| format!("{} GiB {path}", kib / KIB_IN_GIB))
        .collect();
    Space::Short {
        why: one_line(&format!(
            "the macOS VM has {after} GiB free after the cleanup; a build needs {limit_gib} \
             GiB: no build ran; the cleanup removed {removed}; the largest folders: {}",
            largest.join(", ")
        )),
        full: true,
    }
}

fn busy_why(free: u64, limit_gib: u64, busy: &[String]) -> String {
    one_line(&format!(
        "the macOS VM has {free} GiB free; a build needs {limit_gib} GiB, and a build outside \
         the lease runs in the VM, process {}: no cleanup and no build ran",
        busy.join(", process ")
    ))
}

/// Without parentheses, because the text is a note of the record of a landing.
fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['(', ')'], "")
}

#[cfg(test)]
#[path = "space_tests.rs"]
mod tests;
