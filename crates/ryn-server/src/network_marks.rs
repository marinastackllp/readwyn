//! The marks of the networks of this computer: what tells one network from another
//! (`docs/engine/server.md`, "Sharing pauses on another network").
//!
//! The mark of a network is its router: the `NetworkSignature` of macOS (the address and
//! the hardware address of the router), or on Linux the address and the hardware address of
//! the default router of the interface. If the router is not known (no default router on
//! the interface, or Windows), the mark is the interface and the address of this computer.
//! macOS: the `NetworkSignature` of the IPv4 state of the interface (`scutil`,
//! `State:/Network/Interface/<interface>/IPv4`). Linux: `/proc/net/route` and
//! `/proc/net/arp`.
//! Two networks with routers of the same address (`192.168.1.1` at home and in a café)
//! have different marks: the hardware addresses differ.

/// One network that this computer is on now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attached {
    /// The IPv4 address of this computer on the network.
    pub ip: String,
    pub mark: String,
}

impl Attached {
    pub fn new(ip: &str, mark: &str) -> Attached {
        Attached {
            ip: ip.to_owned(),
            mark: mark.to_owned(),
        }
    }
}

/// The networks of this computer now, with their marks.
pub fn attached() -> Vec<Attached> {
    crate::config::interfaces()
        .into_iter()
        .map(|(interface, ip)| {
            let mark = router_mark(&interface).unwrap_or_else(|| format!("{interface} {ip}"));
            Attached { ip, mark }
        })
        .collect()
}

/// The `NetworkSignature` of the IPv4 state of `interface`, from `scutil`: the tool reads
/// the dynamic store of the system, also in the App Sandbox (`config::mac_name` runs it
/// too). A `scutil` that does not end in 2 s gives no mark.
#[cfg(target_os = "macos")]
fn router_mark(interface: &str) -> Option<String> {
    // Not UI text: a command of scutil.
    let command = format!("show State:/Network/Interface/{interface}/IPv4\n");
    let finished = ryn_api::child::run(
        &mut std::process::Command::new("/usr/sbin/scutil"),
        Some(command.as_bytes()),
        std::time::Duration::from_secs(2),
    )
    .ok()?;
    scutil_signature(&String::from_utf8_lossy(&finished.stdout))
}

/// The `NetworkSignature` of the output of `scutil` `show`, if it has one.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
pub(crate) fn scutil_signature(output: &str) -> Option<String> {
    output.lines().find_map(|line| {
        let (key, value) = line.split_once(" : ")?;
        let value = value.trim();
        (key.trim() == "NetworkSignature" && !value.is_empty()).then(|| value.to_owned())
    })
}

/// The address and the hardware address of the default router of `interface`, from
/// `/proc/net/route` and `/proc/net/arp`.
#[cfg(target_os = "linux")]
fn router_mark(interface: &str) -> Option<String> {
    let route = std::fs::read_to_string("/proc/net/route").ok()?;
    let arp = std::fs::read_to_string("/proc/net/arp").ok()?;
    linux_router(interface, &route, &arp)
}

/// The mark of the default router of `interface` from the text of `/proc/net/route` and of
/// `/proc/net/arp`: `router <address> <hardware address>`. `None` without a default route
/// on the interface or without the hardware address of its router.
#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
pub(crate) fn linux_router(interface: &str, route: &str, arp: &str) -> Option<String> {
    let router = route.lines().skip(1).find_map(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 3 || fields[0] != interface || fields[1] != "00000000" {
            return None;
        }
        // The kernel prints the address as a number of the byte order of this computer.
        let gateway = u32::from_str_radix(fields[2], 16).ok()?;
        (gateway != 0).then(|| std::net::Ipv4Addr::from(gateway.to_ne_bytes()).to_string())
    })?;
    arp.lines().skip(1).find_map(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 || fields[0] != router || fields[5] != interface {
            return None;
        }
        let hardware = fields[3];
        // Not UI text: a mark in `server.json`.
        (hardware != "00:00:00:00:00:00").then(|| format!("router {router} {hardware}"))
    })
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn router_mark(_: &str) -> Option<String> {
    None
}

#[cfg(test)]
#[path = "network_marks_tests.rs"]
mod tests;
