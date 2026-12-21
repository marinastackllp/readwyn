//! The free space of the macOS VM before a build: the one cleanup of `tools/land`,
//! `ryn-journeys`, and `tools/repair` (`docs/platforms/vm-macos.md`, "The disk of the VM").
//!
//! A tool that is about to build in the VM calls [`make_space`] under its lease. If the data
//! volume has less than [`MIN_FREE_GIB`] free, the cleanup removes the folders of a ladder,
//! one rung after the other, and measures the free space after each rung. It stops at the
//! first rung that gives the limit:
//!
//! 1. The stale folders: each journeys tree that [`stale_trees`] names, the target folder of
//!    the tests of `tools/repair` (`~/readwyn-check/target/repair-tests`), and the temporary
//!    files of the tests and the journeys that are older than 24 hours.
//! 2. The incremental data of the builds through `orchard ssh`
//!    (`~/readwyn-check/target/debug/incremental`).
//! 3. The whole target folder of these builds (`~/readwyn-check/target`): the next build is
//!    cold, but a cold build is better than no build.
//!
//! The rules of safety:
//!
//! - Each script names where it runs ([`Where`]): the VM, or the stand-in folder of a test.
//!   No path comes from the environment. In the VM, the script starts with `set -u` and a
//!   guard: the system is macOS, the machine is a VM (`kern.hv_vmm_present`), the marker
//!   [`VM_MARKER`] is there, and the user and `HOME` are those of the VM ([`VM_USER`],
//!   [`VM_HOME`]). The temporary folders are `/private/tmp` and the folder of
//!   `getconf DARWIN_USER_TEMP_DIR` under `/private/var/folders`, never `$TMPDIR`. If the
//!   guard fails, the script prints `refused REASON` and no `end` line, and exits with 3.
//! - The probe only reads: it prints the plan, each path that a rung could remove. This side
//!   checks each path of the plan against the roots of the place ([`Where::roots`]) before a
//!   script removes anything, and the ladder removes only the paths of the checked plan.
//! - The cleanup removes nothing while a cargo, rustc, or clippy process runs in the VM: the
//!   caller holds the lease, so such a process is a build outside the leases, and its folders
//!   are in use. The probe and the ladder each check it.
//!
//! A journeys tree is stale if its marker [`TREE_USE`] is missing, if its last use is older
//! than [`STALE_AFTER`], or if its checkout was on this computer and is gone. `ryn-journeys`
//! writes the marker at each send of the tree, and keeps its own tree from the cleanup that
//! comes before the send. If the space is still under the limit after the last rung, the
//! answer names the largest folders that are left, so that the owner can decide.

use std::path::{Path, PathBuf};

pub use super::MIN_FREE_GIB;

/// The marker of a journeys tree, in the tree: one line `TIME HOST CHECKOUT`. TIME is the
/// time of the last send in seconds since 1970 (the clock of the VM), HOST is the name of
/// the computer of the checkout ([`host_name`]), and CHECKOUT is the path of the checkout.
pub const TREE_USE: &str = "target/.journeys-use";

/// The age of the last use after which a journeys tree is stale: 24 hours.
pub const STALE_AFTER: u64 = 24 * 60 * 60;

/// The marker of a Readwyn VM: a file of root that `ryn-journeys` writes when it installs
/// its guest (`tools/journeys/src/vm.rs`, `MARKER`). A computer of a user has none.
pub const VM_MARKER: &str = "/etc/ryn-journeys-vm";

/// The user of the VM and its home folder.
pub const VM_USER: &str = "admin";
pub const VM_HOME: &str = "/Users/admin";

/// The file that marks the stand-in folder of a test: a script of [`Where::StandIn`] refuses
/// to run in a folder without it.
pub const STAND_IN_MARKER: &str = ".ryn-disk-stand-in";

/// The name that [`host_name`] gives if it cannot read the name of this computer. With it,
/// the cleanup never decides that a checkout of this computer is gone.
pub const UNKNOWN_HOST: &str = "unknown";

/// The most temporary files of one cleanup. The ladder is one argument of `sh -c`, and one
/// argument is at most 128 KiB on Linux: 1,000 of the longest real paths stay under 120 KiB.
pub const MOST_TEMPORARY_FILES: usize = 1000;

/// The start of each line of the scripts of the cleanup.
const LINE: &str = "ryn-disk: ";

const KIB_IN_GIB: u64 = 1024 * 1024;

/// The command of the VM that names each process that builds, one line `busy PID NAME`.
const BUSY: &str = "ps axo pid=,comm= | awk '$2 ~ /(^|\\/)(cargo|rustc|clippy-driver)$/ { print \"ryn-disk: busy \" $1 \" \" $2 }'";

/// Where the scripts of the cleanup run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Where {
    /// The macOS VM, over `orchard ssh`: only [`Where::vm_over_orchard_ssh`] makes it.
    Vm(OverOrchardSsh),
    /// The stand-in folder of a test: each path of the scripts is in it, the only temporary
    /// folder is `tmp` in it, and the scripts refuse to run unless it holds
    /// [`STAND_IN_MARKER`].
    StandIn(PathBuf),
}

/// The proof that a [`Where::Vm`] comes from [`Where::vm_over_orchard_ssh`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverOrchardSsh(());

impl Where {
    /// The VM. Only the three runners of `orchard ssh` call it: the macOS check of
    /// `tools/land` (`tools/land-tool/src/macos.rs`), the build hold of `ryn-journeys`
    /// (`tools/journeys/src/host.rs`), and the parts of `tools/repair`
    /// (`tools/repair-tool/src/macos.rs`). `tools/repo-rules` refuses it in a test.
    pub fn vm_over_orchard_ssh() -> Where {
        Where::Vm(OverOrchardSsh(()))
    }

    /// The folder of the journeys trees and of `readwyn-check`.
    fn root(&self) -> String {
        match self {
            Where::Vm(_) => VM_HOME.to_owned(),
            Where::StandIn(dir) => dir.to_string_lossy().trim_end_matches('/').to_owned(),
        }
    }

    /// The folders under which the plan of a cleanup may name a path.
    pub fn roots(&self) -> Vec<String> {
        match self {
            Where::Vm(_) => VM_ROOTS.map(str::to_owned).to_vec(),
            Where::StandIn(_) => vec![format!("{}/", self.root())],
        }
    }

    /// The start of each script: `set -u`, the guard, `root`, and the temporary folders
    /// `temp_1` and `temp_2`.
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

    /// The folders that the list of the largest folders measures besides the folders of
    /// `root`: in the VM, the simulator runtimes and the apps.
    fn largest_words(&self) -> &'static str {
        match self {
            Where::Vm(_) => {
                "/System/Library/AssetsV2 /Library/Developer/CoreSimulator /Applications/*"
            }
            Where::StandIn(_) => "",
        }
    }
}

/// The start of each script: unset variables are errors, and `refuse` ends the script with
/// its reason and the status 3, without an `end` line.
const REFUSE: &str = "set -u\nrefuse() { echo \"ryn-disk: refused $*\"; exit 3; }\n";

/// The roots of the paths of a plan in the VM: its home and its two temporary folders.
pub const VM_ROOTS: [&str; 3] = ["/Users/admin/", "/private/tmp/", "/private/var/folders/"];

/// The guard of each script of the VM, before any path: no cargo process runs the script
/// (a test whose stand-in `orchard` runs the script on its own computer, which can be the VM
/// in the test part of the repair run), the system is macOS, the machine is a VM,
/// [`VM_MARKER`] is there, and the user and `HOME` are [`VM_USER`] and [`VM_HOME`]. If one
/// check fails, the script prints `refused REASON` and exits with 3.
pub fn vm_guard() -> String {
    format!(
        "{REFUSE}\
         [ -z \"${{CARGO_MANIFEST_DIR:-}}\" ] || refuse \"a cargo process runs the script: a test with a stand-in orchard\"\n\
         [ \"$(uname -s)\" = Darwin ] || refuse \"the system is not macOS\"\n\
         [ \"$(/usr/sbin/sysctl -n kern.hv_vmm_present 2>/dev/null)\" = 1 ] || refuse \"the machine is not a VM\"\n\
         [ -f {VM_MARKER} ] || refuse \"{VM_MARKER} is not there: the machine is no Readwyn VM; docs/platforms/vm-macos.md, The disk of the VM, gives the step that writes it\"\n\
         [ \"$(id -un)\" = {VM_USER} ] || refuse \"the user is not {VM_USER}\"\n\
         [ \"${{HOME:-}}\" = {VM_HOME} ] || refuse \"HOME is not {VM_HOME}\"\n"
    )
}

/// The temporary folder of the user in the VM, `temp_2`: the value of `getconf
/// DARWIN_USER_TEMP_DIR`, never `$TMPDIR`. The script refuses a value that is not under
/// `/private/var/folders`, that has `..`, or that has a line end.
fn user_temp() -> String {
    "temp_2=$(getconf DARWIN_USER_TEMP_DIR 2>/dev/null) || refuse \"getconf gives no temporary folder of the user\"\n\
     case \"$temp_2\" in *'\n'*) refuse \"the temporary folder of the user has a line end\" ;; esac\n\
     case \"$temp_2\" in /var/folders/?*) temp_2=/private$temp_2 ;; esac\n\
     case \"$temp_2\" in /private/var/folders/?*) ;; *) refuse \"the temporary folder of the user is not under /private/var/folders\" ;; esac\n\
     case \"$temp_2\" in *..*) refuse \"the temporary folder of the user has ..\" ;; esac\n\
     temp_2=${temp_2%/}\n"
        .to_owned()
}

/// The probe and the ladder of the VM with the plan `plan`, for the tests: they read the
/// scripts and never run them.
#[cfg(test)]
pub(crate) fn scripts_of_the_vm(plan: &Plan) -> [String; 2] {
    let place = Where::vm_over_orchard_ssh();
    [probe_script(&place), ladder_script(&place, plan, 1)]
}

/// `script` in `/bin/sh` from a here-document: the login shell of the VM is zsh, which
/// fails on a pattern without a match and does not split a variable into words.
fn in_sh(script: &str) -> String {
    format!("/bin/sh <<'RYN_DISK_SCRIPT'\n{script}\nRYN_DISK_SCRIPT\n")
}

/// The probe of the cleanup. It removes nothing. It prints the free space, the time of the
/// VM, the processes that build, each journeys tree with its marker (`tree`, the name, and
/// the marker, separated by tabs), and the plan: `plan`, the rung, and the path of each
/// thing that a rung can remove. A tree or a temporary file whose name has a character
/// outside `[A-Za-z0-9._-]` is left out: each line holds one whole path.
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

/// The marker of one journeys tree: its last use, its computer, and its checkout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeUse {
    pub time: u64,
    pub host: String,
    pub checkout: String,
}

/// What the probe found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub free_kib: u64,
    pub now: u64,
    /// The processes that build: `PID NAME`.
    pub busy: Vec<String>,
    /// Each journeys tree, with its marker if it has one that reads.
    pub trees: Vec<(String, Option<TreeUse>)>,
    /// The plan: each path that a rung (1, 2, or 3) can remove, without the trees.
    pub plan: Vec<(u8, String)>,
}

/// The lines of `text` that the scripts of the cleanup print, without their start.
fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(|l| l.trim_end().strip_prefix(LINE))
}

/// The word of a line and the rest: a tab or a space ends the word.
fn word_of(line: &str) -> (&str, &str) {
    line.split_once(['\t', ' ']).unwrap_or((line, ""))
}

/// The reason of a `refused` line of a script, if it has one.
fn refused(text: &str) -> Option<String> {
    lines(text)
        .find_map(|l| l.strip_prefix("refused "))
        .map(str::to_owned)
}

/// The answer of a runner of a script of the cleanup: its output `text` if the script
/// passed, or if its guard refused (status 3, a `refused` line that [`parse_probe`] and
/// [`parse_ladder`] read with its reason); else the error `fail`. Each runner of
/// `orchard ssh` gives its output through this function, so that a refusal keeps its reason.
pub fn answer(passed: bool, text: String, fail: impl FnOnce() -> String) -> Result<String, String> {
    if passed || refused(&text).is_some() {
        Ok(text)
    } else {
        Err(fail())
    }
}

/// Reads the output of [`probe_script`]. An error if the guard refused, if it gave no free
/// space, or if it did not end.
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

/// The marker `TIME HOST CHECKOUT`, or `None` if it does not read.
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

/// The name of this computer, as the marker of a tree names it: the first line of
/// `hostname`, or [`UNKNOWN_HOST`].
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

/// The journeys trees of `probe` that are stale: a tree without a marker that reads, a tree
/// whose last use is older than [`STALE_AFTER`] by the clock of the VM, and a tree whose
/// checkout was on the computer `host` and does not exist (`exists`). The tree of a checkout
/// on another computer stays until its last use is old; with the host [`UNKNOWN_HOST`], no
/// checkout counts as gone. The trees of `keep` are never stale.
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

/// True if `name` is the name of a journeys tree that a script can remove: only the
/// characters `[A-Za-z0-9._-]`, and no `..`.
fn is_tree_name(name: &str) -> bool {
    name.strip_prefix("journeys-tree-").is_some_and(|rest| {
        !rest.is_empty()
            && !rest.contains("..")
            && rest
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    })
}

/// The checked plan of one cleanup: the paths of each rung, in their order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    /// Rung 1: the stale trees and the target folder of the tests, by name.
    pub stale: Vec<String>,
    /// Rung 1: the temporary files older than 24 hours.
    pub temporary: Vec<String>,
    /// Rung 2 and rung 3.
    pub incremental: Option<String>,
    pub target: Option<String>,
}

/// The plan of `probe` with the stale trees `trees`, if each path is inside a root of
/// `place` ([`Where::roots`]): absolute, with no empty, `.`, or `..` part, and with no quote, tab,
/// or line end. An error names the first path that is not: then no script removes
/// anything.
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

/// The script of the ladder: it removes the paths of `plan`, rung after rung, while the free
/// space is under `limit_kib`. It prints `free KIB` after each rung, `removed PATH` for each
/// removal (`~` for the root), and, if the space is still under the limit at the end,
/// `largest KIB PATH` for the largest folders.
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

/// What a cleanup did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cleanup {
    /// The free space at the end, in KiB.
    pub free_kib: u64,
    /// The removed paths, in their order (`~/...`), and the line of the temporary files.
    pub removed: Vec<String>,
    /// The processes that build: the cleanup removed nothing.
    pub busy: Vec<String>,
    /// The largest folders that are left, if the space is still under the limit.
    pub largest: Vec<(u64, String)>,
}

/// Reads the output of [`ladder_script`]. An error if the guard refused or if it did not
/// end.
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

/// The answer of [`make_space`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Space {
    /// The build can run. `note` names what the cleanup removed, if it ran.
    Enough { free_gib: u64, note: Option<String> },
    /// No build: `why` says why, in one line without parentheses (a note of the record of a
    /// landing). `full` is true if the cleanup ran to its end and the space is still under
    /// the limit: then only the owner can free the disk, and `why` names the largest
    /// folders.
    Short { why: String, full: bool },
    /// No build: a script or the plan refused to run (the guard, a path outside the roots),
    /// or a script did not answer. `why` gives the reason, in one line without parentheses.
    Refused { why: String },
}

/// Frees the disk at `place` to [`MIN_FREE_GIB`] if it has less. `vm` runs a script there,
/// under the lease of the caller, and gives its output. The journeys trees of `keep` stay.
pub fn make_space(
    place: &Where,
    keep: &[String],
    vm: &mut dyn FnMut(&str) -> Result<String, String>,
) -> Space {
    let probe = vm(&probe_script(place));
    make_space_after(place, keep, probe, vm)
}

/// [`make_space`] after the probe: `probe` is the output of a command that ran
/// [`probe_script`] (`tools/land` runs it in the first command of its check).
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

/// [`make_space_after`] with the limit `limit_kib`, the name of this computer `host`, and
/// the test of a checkout `exists`.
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

/// Why no cleanup ran: a process builds in the VM.
fn busy_why(free: u64, limit_gib: u64, busy: &[String]) -> String {
    one_line(&format!(
        "the macOS VM has {free} GiB free; a build needs {limit_gib} GiB, and a build outside \
         the lease runs in the VM, process {}: no cleanup and no build ran",
        busy.join(", process ")
    ))
}

/// `text` on one line without parentheses: a note of the record of a landing.
fn one_line(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['(', ')'], "")
}

#[cfg(test)]
#[path = "space_tests.rs"]
mod tests;
