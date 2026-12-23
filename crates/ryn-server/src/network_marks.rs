#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attached {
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

pub fn attached() -> Vec<Attached> {
    crate::config::interfaces()
        .into_iter()
        .map(|(interface, ip)| {
            let mark = router_mark(&interface).unwrap_or_else(|| format!("{interface} {ip}"));
            Attached { ip, mark }
        })
        .collect()
}

#[cfg(target_os = "macos")]
fn router_mark(interface: &str) -> Option<String> {
    mac_router(interface, |commands| {
        let finished = ryn_api::child::run(
            &mut std::process::Command::new("/usr/sbin/scutil"),
            Some(commands.as_bytes()),
            std::time::Duration::from_secs(2),
        )
        .ok()?;
        Some(String::from_utf8_lossy(&finished.stdout).into_owned())
    })
}

/// The key of the interface itself has only addresses, so the network service gives the
/// `NetworkSignature`.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn mac_router(interface: &str, scutil: impl Fn(&str) -> Option<String>) -> Option<String> {
    // Not UI text: a command of scutil.
    let services = scutil("list State:/Network/Service/[^/]+/IPv4\n")?;
    let show: String = services
        .lines()
        .filter_map(|line| line.split_once("] = "))
        // Not UI text: a command of scutil.
        .map(|(_, key)| format!("show {}\n", key.trim()))
        .collect();
    if show.is_empty() {
        return None;
    }
    // Only the end of a whole dictionary is a brace without an indent.
    scutil(&show)?
        .split("\n}")
        .filter(|service| scutil_value(service, "InterfaceName") == Some(interface))
        .find_map(|service| scutil_value(service, "NetworkSignature").map(str::to_owned))
}

#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn scutil_value<'a>(output: &'a str, key: &str) -> Option<&'a str> {
    output.lines().find_map(|line| {
        let (name, value) = line.split_once(" : ")?;
        let value = value.trim();
        (name.trim() == key && !value.is_empty()).then_some(value)
    })
}

#[cfg(target_os = "linux")]
fn router_mark(interface: &str) -> Option<String> {
    let route = std::fs::read_to_string("/proc/net/route").ok()?;
    let arp = std::fs::read_to_string("/proc/net/arp").ok()?;
    linux_router(interface, &route, &arp)
}

#[cfg_attr(not(any(target_os = "linux", test)), allow(dead_code))]
pub(crate) fn linux_router(interface: &str, route: &str, arp: &str) -> Option<String> {
    let router = route.lines().skip(1).find_map(|line| {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 3 || fields[0] != interface || fields[1] != "00000000" {
            return None;
        }
        // The kernel prints the address in the byte order of this computer.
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
