//! Fault N: the network ends.
//!
//! The network to the other computer of the journey (`crate::server`) ends, or, without
//! one, the network to the internet (port 443: a download, such as a voice of `listen`).
//! `inject` first drops the packets, as when a cable comes out: a call on the way stalls.
//! After [`DROP_HOLD`] it refuses them, so the next connection fails at once and no try of
//! the app waits for its time limit. Then it waits until the app shows the message of a
//! fault of the network. `heal` lets the packets through again. The verbs `cut_network`
//! and `restore_network` of a journey use the same cut ([`Network::cut`],
//! [`Network::restore`]), without the wait for a message.
//!
//! - Linux: a route of the table `local` for the address of the other computer
//!   (`127.0.0.2`): `blackhole` drops, then `unreachable` refuses (`EHOSTUNREACH`, as a
//!   lost network gives; `prohibit` would give `EACCES`, a refusal of a permission). The desktop VM
//!   has no `nft` and no `iptables`, and `ip` of iproute2 needs no new package. Linux has
//!   no download fault: a journey without the other computer cannot have N there.
//! - macOS: the packet filter (`pfctl`): a ruleset of its own with `block drop`, then
//!   `block return` (a reset), on `lo0` for the port of the other computer, or for port
//!   443. `heal` loads `/etc/pf.conf` again and gives back the reference that enabled the
//!   filter.

use std::path::Path;
use std::time::Duration;

use super::{As, Injected, Injector, MESSAGE_LIMIT, Sentry, as_root, wait_for_message};
use crate::desktop::Desktop;
use crate::journey::Result;

/// The time that the packets vanish before the system refuses them.
pub const DROP_HOLD: Duration = Duration::from_secs(2);

/// The messages of a fault of the network: the messages of `locales/en/fault.ftl`, which
/// a call that the fault stops shows, and the notice of the library while the other
/// computer cannot be reached (`library-unreachable`, "Can’t reach …"): the library shows
/// no message of `fault.ftl` for it, and Settings shows `fault-network-lost` only in its
/// own window.
pub const MESSAGES: [&str; 4] = [
    "fault-network-lost",
    "fault-network-slow",
    "fault-network-offline",
    "library-unreachable",
];

/// What the fault cuts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// The other computer of the journey: its address and its port.
    Server { ip: String, port: u16 },
    /// The internet: port 443.
    Internet,
}

/// The two phases of the cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cut {
    /// The packets vanish.
    Drop,
    /// The system refuses the packets at once.
    Refuse,
}

#[derive(Default)]
pub struct Network {
    target: Option<Target>,
    /// True while a cut is in place.
    cut: bool,
    /// The messages that show the fault.
    messages: Vec<String>,
}

impl Network {
    pub fn new(messages: Vec<String>) -> Network {
        Network {
            target: None,
            cut: false,
            messages,
        }
    }
}

impl Injector for Network {
    fn prepare(&mut self, desktop: &mut dyn Desktop) -> Result<()> {
        let target = match crate::server::running() {
            Some((ip, port)) => Target::Server { ip, port },
            None => Target::Internet,
        };
        let teardown = teardown_script();
        // A cut or a small disk that an earlier guest left.
        as_root(&super::fault_teardown(desktop.folders()))?;
        // Check that the cut works on this system before the first step.
        cut_script(&target, Cut::Drop)?;
        Sentry::start("network", As::Root, &teardown)?;
        self.target = Some(target);
        Ok(())
    }

    fn inject(&mut self, desktop: &mut dyn Desktop, _written: Option<&Path>) -> Injected {
        let cut = self.cut()?;
        let shown = wait_for_message(desktop, &self.messages, MESSAGE_LIMIT)?;
        Ok(format!("{cut}; {shown}"))
    }

    fn heal(&mut self, _desktop: &mut dyn Desktop) -> Result<()> {
        self.mend()
    }
}

impl Network {
    /// The cut, after `prepare`: the packets vanish for [`DROP_HOLD`], then the system
    /// refuses them. It holds until [`Network::restore`] or the drop.
    pub fn cut(&mut self) -> Result<String> {
        let target = self
            .target
            .clone()
            .ok_or("the network fault is not prepared")?;
        self.cut = true;
        as_root(&cut_script(&target, Cut::Drop)?)?;
        std::thread::sleep(DROP_HOLD);
        as_root(&cut_script(&target, Cut::Refuse)?)?;
        Ok(format!(
            "dropped the packets to {} for {} s, then refused them",
            target.describe(),
            DROP_HOLD.as_secs()
        ))
    }

    /// The end of the cut.
    pub fn restore(&mut self) -> Result<String> {
        let target = self
            .target
            .as_ref()
            .ok_or("the network fault is not prepared")?
            .describe();
        self.mend()?;
        Ok(format!("let the packets to {target} through"))
    }
}

impl Drop for Network {
    /// A run that failed before its recovery gives the network back too.
    fn drop(&mut self) {
        let _ = self.mend();
    }
}

impl Network {
    fn mend(&mut self) -> Result<()> {
        if self.cut {
            as_root(&teardown_script())?;
            self.cut = false;
        }
        Ok(())
    }
}

impl Target {
    fn describe(&self) -> String {
        match self {
            Target::Server { ip, port } => format!("the other computer at {ip}:{port}"),
            Target::Internet => "port 443 of the internet".to_owned(),
        }
    }
}

/// The script of root that puts the cut in place.
#[cfg(target_os = "linux")]
pub fn cut_script(target: &Target, cut: Cut) -> Result<String> {
    let Target::Server { ip, .. } = target else {
        return Err(
            "N on Linux cuts only the other computer: the desktop VM has no download \
                    fault (docs/journeys.md, \"Faults\")"
                .to_owned(),
        );
    };
    let kind = match cut {
        Cut::Drop => "blackhole",
        Cut::Refuse => "unreachable",
    };
    Ok(format!("ip route replace {kind} {ip}/32 table local\n"))
}

/// The script of root that takes the cut away. It does nothing if no cut is in place.
#[cfg(target_os = "linux")]
pub fn teardown_script() -> String {
    format!("while ip route del {SERVER_IP}/32 table local 2>/dev/null; do :; done\n")
}

/// The address of the other computer on Linux, which the cut takes away whole.
#[cfg(target_os = "linux")]
const SERVER_IP: &str = crate::server::IP;

/// The file with the reference of the packet filter that the cut enabled (`pfctl -E`).
#[cfg(target_os = "macos")]
const TOKEN: &str = "/tmp/ryn-journeys-pf.token";

#[cfg(target_os = "macos")]
pub fn cut_script(target: &Target, cut: Cut) -> Result<String> {
    let action = match cut {
        Cut::Drop => "block drop",
        Cut::Refuse => "block return",
    };
    let rules = match target {
        Target::Server { port, .. } => format!(
            "{action} quick on lo0 proto tcp from any to any port = {port}\n{action} quick on lo0 proto tcp from any port = {port} to any\n"
        ),
        Target::Internet => format!("{action} quick proto tcp from any to any port = 443\n"),
    };
    Ok(format!(
        "set -e
[ -s {TOKEN} ] || pfctl -E 2>&1 | sed -n 's/^Token : //p' > {TOKEN}
printf '%s' '{rules}' | pfctl -q -f -
pfctl -q -F states 2>/dev/null
"
    ))
}

#[cfg(target_os = "macos")]
pub fn teardown_script() -> String {
    format!(
        "if [ -f {TOKEN} ]; then
pfctl -q -f /etc/pf.conf 2>/dev/null
[ -s {TOKEN} ] && pfctl -q -X \"$(cat {TOKEN})\" 2>/dev/null
rm -f {TOKEN}
fi
true
"
    )
}

/// What a run of N can leave in the VM: a route of the cut.
#[cfg(target_os = "linux")]
pub fn leftovers() -> Result<Vec<String>> {
    let mut ip = std::process::Command::new("ip");
    ip.args(["route", "show", "table", "local"]);
    let table = super::output(&mut ip)?;
    Ok(cut_routes(&table, SERVER_IP)
        .into_iter()
        .map(|route| format!("the route of the cut: {route}"))
        .collect())
}

/// What a run of N can leave in the VM: the packet filter that the cut enabled, and the
/// rules of the cut.
#[cfg(target_os = "macos")]
pub fn leftovers() -> Result<Vec<String>> {
    let mut left = Vec::new();
    if std::path::Path::new(TOKEN).exists() {
        left.push(format!(
            "the reference {TOKEN} of the packet filter of the cut"
        ));
    }
    let rules = as_root("pfctl -s rules 2>/dev/null")?;
    left.extend(
        cut_rules(&rules, crate::server::PORT)
            .into_iter()
            .map(|rule| format!("the rule of the cut: {rule}")),
    );
    Ok(left)
}

/// The routes of a cut of `ip` in the output of `ip route show table local`.
#[cfg(any(target_os = "linux", test))]
pub fn cut_routes<'t>(table: &'t str, ip: &str) -> Vec<&'t str> {
    table
        .lines()
        .map(str::trim)
        .filter(|line| {
            let mut words = line.split_whitespace();
            let kind = words.next().unwrap_or_default();
            let to = words.next().unwrap_or_default();
            ["blackhole", "prohibit", "unreachable"].contains(&kind)
                && (to == ip || to == format!("{ip}/32"))
        })
        .collect()
}

/// The rules of a cut in the output of `pfctl -s rules`: a block of the port `port` of the
/// other computer, or of port 443.
#[cfg(any(target_os = "macos", test))]
pub fn cut_rules(rules: &str, port: u16) -> Vec<&str> {
    let ports = [format!("port = {port}"), "port = 443".to_owned()];
    rules
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("block") && ports.iter().any(|p| line.contains(p.as_str())))
        .collect()
}

#[cfg(test)]
#[path = "network_tests.rs"]
mod tests;
