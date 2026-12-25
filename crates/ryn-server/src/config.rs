use ryn_text::text;
use std::collections::HashMap;
#[cfg(windows)]
use std::collections::HashSet;
use std::fs;
use std::net::{Ipv4Addr, UdpSocket};
use std::path::{Path, PathBuf};

use ryn_api::server::DEFAULT_PORT;
use ryn_api::{ApiError, ApiResult, GuestSees, ListenAddress, Network};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub listen: ListenAddress,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "yes")]
    pub menu_bar_icon: bool,
    #[serde(default)]
    pub opds: bool,
    #[serde(default = "default_opds_port")]
    pub opds_port: u16,
    #[serde(default)]
    pub opds_names: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared_networks: Vec<String>,
    #[serde(default)]
    pub guest_sees: GuestSees,
}

fn default_opds_port() -> u16 {
    ryn_api::DEFAULT_OPDS_PORT
}

fn default_port() -> u16 {
    DEFAULT_PORT
}

fn yes() -> bool {
    true
}

impl Default for ServerConfig {
    fn default() -> Self {
        ServerConfig {
            enabled: false,
            listen: ListenAddress::ThisMac,
            port: default_port(),
            menu_bar_icon: true,
            opds: false,
            opds_port: default_opds_port(),
            opds_names: Vec::new(),
            shared_networks: Vec::new(),
            guest_sees: GuestSees::default(),
        }
    }
}

impl ServerConfig {
    pub fn file(app_support: &Path) -> PathBuf {
        app_support.join("server.json")
    }

    /// A writer reads with [`ServerConfig::read`], so that it does not write over a file that does
    /// not parse.
    pub fn load(app_support: &Path) -> ServerConfig {
        ServerConfig::read(app_support).unwrap_or_default()
    }

    pub fn read(app_support: &Path) -> ApiResult<ServerConfig> {
        let path = ServerConfig::file(app_support);
        match fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| ryn_core::config::unreadable_file_error(&path)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(ServerConfig::default())
            }
            Err(error) => Err(ryn_api::fault::io_error(&path, &error)),
        }
    }

    /// Only for a new home. The server uses [`ServerConfig::write`], which fails if the app folder
    /// is gone.
    pub fn save(&self, app_support: &Path) -> ApiResult<()> {
        fs::create_dir_all(app_support).map_err(|e| ryn_api::fault::io_error(app_support, &e))?;
        self.write(app_support)
    }

    pub fn write(&self, app_support: &Path) -> ApiResult<()> {
        self.write_set(app_support, &[])
    }

    /// `set` holds JSON pointers, for example `/listen`.
    pub fn write_set(&self, app_support: &Path, set: &[String]) -> ApiResult<()> {
        let path = ServerConfig::file(app_support);
        let lists = ryn_core::kept_json::Lists::default();
        let json = ryn_core::kept_json::bytes_over(&path, self, lists, set)
            .map_err(|e| ApiError::other(format!("{}: {e}", path.display())))?;
        ryn_api::fs_temp::replace(&path, &json).map_err(|e| ryn_api::fault::io_error(&path, &e))
    }
}

pub fn mac_name() -> String {
    #[cfg(unix)]
    if let Ok(out) = std::process::Command::new("/usr/sbin/scutil")
        .args(["--get", "ComputerName"])
        .output()
        && out.status.success()
    {
        let name = String::from_utf8_lossy(&out.stdout).trim().to_owned();
        if !name.is_empty() {
            return name;
        }
    }
    hostname().unwrap_or_else(|| text!("server-fallback-name").to_owned())
}

#[cfg(unix)]
fn hostname() -> Option<String> {
    let mut buf = [0u8; 256];
    // SAFETY: the buffer is valid for its length; gethostname writes a C string.
    let rc = unsafe { libc::gethostname(buf.as_mut_ptr().cast(), buf.len()) };
    if rc != 0 {
        return None;
    }
    let end = buf.iter().position(|b| *b == 0).unwrap_or(buf.len());
    let name = String::from_utf8_lossy(&buf[..end]).trim().to_owned();
    (!name.is_empty()).then(|| name.trim_end_matches(".local").to_owned())
}

pub fn networks() -> Vec<Network> {
    #[cfg(unix)]
    {
        let names = interface_names();
        let physical = |interface: &str| names.contains_key(interface);
        named_networks(interface_addresses(), &names, physical, default_route_ip())
    }
    #[cfg(windows)]
    {
        let adapters = adapters();
        let physical = |interface: &str| adapters.physical.contains(interface);
        named_networks(
            adapters.addresses,
            &adapters.names,
            physical,
            default_route_ip(),
        )
    }
}

/// `connect` on a UDP socket sends nothing: it only makes the system choose the route.
fn default_route_ip() -> Option<String> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    socket.connect((Ipv4Addr::new(192, 0, 2, 1), 9)).ok()?;
    Some(socket.local_addr().ok()?.ip().to_string())
}

fn named_networks(
    mut found: Vec<(String, String)>,
    names: &HashMap<String, String>,
    physical: impl Fn(&str) -> bool,
    default_route: Option<String>,
) -> Vec<Network> {
    found.sort();
    found.dedup();
    // The app shows only the first address, and a device that is only in the local network does not
    // reach the one of a container network or of a VPN.
    found.sort_by_key(|(interface, ip)| (!physical(interface), default_route.as_ref() != Some(ip)));
    found
        .into_iter()
        .map(|(interface, ip)| Network {
            name: names
                .get(&interface)
                .filter(|name| !name.trim().is_empty())
                .cloned()
                .unwrap_or(interface),
            ip,
        })
        .collect()
}

pub(crate) fn interfaces() -> Vec<(String, String)> {
    #[cfg(unix)]
    {
        interface_addresses()
    }
    #[cfg(windows)]
    {
        adapters().addresses
    }
}

#[cfg(target_os = "macos")]
fn interface_names() -> HashMap<String, String> {
    use system_configuration::network_configuration::get_interfaces;
    get_interfaces()
        .iter()
        .filter_map(|interface| {
            Some((
                interface.bsd_name()?.to_string(),
                interface.display_name()?.to_string(),
            ))
        })
        .collect()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn interface_names() -> HashMap<String, String> {
    interface_names_in(Path::new("/sys/class/net"))
}

#[cfg(all(unix, not(target_os = "macos")))]
fn interface_names_in(dir: &Path) -> HashMap<String, String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return HashMap::new();
    };
    entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = if path.join("wireless").exists() {
                text!("server-network-wifi")
            } else if path.join("device").exists() {
                text!("server-network-ethernet")
            } else {
                return None;
            };
            Some((
                entry.file_name().to_string_lossy().into_owned(),
                name.to_owned(),
            ))
        })
        .collect()
}

#[cfg(unix)]
fn is_up_and_not_loopback(flags: u32) -> bool {
    flags & (libc::IFF_LOOPBACK as u32) == 0 && flags & (libc::IFF_UP as u32) != 0
}

#[cfg(unix)]
fn interface_addresses() -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut addrs: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs fills a linked list that freeifaddrs releases below; each
    // entry is read only while the list is alive.
    unsafe {
        if libc::getifaddrs(&mut addrs) != 0 {
            return out;
        }
        let mut cursor = addrs;
        while !cursor.is_null() {
            let entry = &*cursor;
            cursor = entry.ifa_next;
            if entry.ifa_addr.is_null() || (*entry.ifa_addr).sa_family as i32 != libc::AF_INET {
                continue;
            }
            if !is_up_and_not_loopback(entry.ifa_flags) {
                continue;
            }
            let sin = &*(entry.ifa_addr as *const libc::sockaddr_in);
            let ip = std::net::Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr));
            if ip.is_link_local() {
                continue;
            }
            let name = std::ffi::CStr::from_ptr(entry.ifa_name)
                .to_string_lossy()
                .into_owned();
            out.push((name, ip.to_string()));
        }
        libc::freeifaddrs(addrs);
    }
    out
}

#[cfg(windows)]
fn hostname() -> Option<String> {
    use windows::Win32::System::SystemInformation::{ComputerNameDnsHostname, GetComputerNameExW};
    let mut size = 0u32;
    // SAFETY: a first call without a buffer gives the size, with the final NUL.
    let _ = unsafe { GetComputerNameExW(ComputerNameDnsHostname, None, &mut size) };
    let mut buf = vec![0u16; size as usize + 1];
    // SAFETY: the buffer has `size` units.
    unsafe {
        GetComputerNameExW(
            ComputerNameDnsHostname,
            Some(windows::core::PWSTR(buf.as_mut_ptr())),
            &mut size,
        )
    }
    .ok()?;
    let name = String::from_utf16_lossy(&buf[..size as usize])
        .trim()
        .to_owned();
    (!name.is_empty()).then_some(name)
}

#[cfg(any(windows, test))]
fn windows_network_name(if_type: u32, friendly: &str) -> String {
    match if_type {
        71 => text!("server-network-wifi").to_owned(),
        6 => text!("server-network-ethernet").to_owned(),
        _ => friendly.to_owned(),
    }
}

/// The switch of Hyper-V and WSL has the type of Ethernet too, but no gateway.
#[cfg(any(windows, test))]
fn windows_physical(if_type: u32, has_gateway: bool) -> bool {
    matches!(if_type, 6 | 71) && has_gateway
}

/// The name of an adapter is the key of `names` and of `physical`, and the first part of each
/// entry of `addresses`.
#[cfg(windows)]
#[derive(Default)]
struct Adapters {
    addresses: Vec<(String, String)>,
    names: HashMap<String, String>,
    physical: HashSet<String>,
}

#[cfg(windows)]
fn adapters() -> Adapters {
    use windows::Win32::NetworkManagement::IpHelper::{
        GAA_FLAG_INCLUDE_GATEWAYS, GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER,
        GAA_FLAG_SKIP_MULTICAST, GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
    };
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};
    const BUFFER_OVERFLOW: u32 = 111;
    const LOOPBACK: u32 = 24;
    let mut adapters = Adapters::default();
    let mut size: u32 = 16 * 1024;
    let mut buf: Vec<u64> = Vec::new();
    for _ in 0..4 {
        buf = vec![0u64; (size as usize).div_ceil(8)];
        // SAFETY: the buffer has at least `size` bytes, aligned for the structures.
        let rc = unsafe {
            GetAdaptersAddresses(
                u32::from(AF_INET.0),
                GAA_FLAG_SKIP_ANYCAST
                    | GAA_FLAG_SKIP_MULTICAST
                    | GAA_FLAG_SKIP_DNS_SERVER
                    | GAA_FLAG_INCLUDE_GATEWAYS,
                None,
                Some(buf.as_mut_ptr().cast()),
                &mut size,
            )
        };
        match rc {
            0 => break,
            BUFFER_OVERFLOW => continue,
            _ => return adapters,
        }
    }
    let mut cursor = buf.as_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
    // SAFETY: the list lives in `buf`; each pointer of it is null or points into it.
    unsafe {
        while !cursor.is_null() {
            let adapter = &*cursor;
            cursor = adapter.Next;
            if adapter.OperStatus != IfOperStatusUp || adapter.IfType == LOOPBACK {
                continue;
            }
            let key = adapter.AdapterName.to_string().unwrap_or_default();
            let friendly = adapter.FriendlyName.to_string().unwrap_or_default();
            adapters
                .names
                .insert(key.clone(), windows_network_name(adapter.IfType, &friendly));
            if windows_physical(adapter.IfType, !adapter.FirstGatewayAddress.is_null()) {
                adapters.physical.insert(key.clone());
            }
            let mut address = adapter.FirstUnicastAddress;
            while !address.is_null() {
                let unicast = &*address;
                address = unicast.Next;
                let socket = unicast.Address.lpSockaddr;
                if socket.is_null() || (*socket).sa_family != AF_INET {
                    continue;
                }
                let sin = &*(socket as *const SOCKADDR_IN);
                let ip = std::net::Ipv4Addr::from(u32::from_be(sin.sin_addr.S_un.S_addr));
                if ip.is_link_local() || ip.is_loopback() {
                    continue;
                }
                adapters.addresses.push((key.clone(), ip.to_string()));
            }
        }
    }
    adapters
}

pub fn catalogue_addresses(listen: &ListenAddress, port: u16, networks: &[Network]) -> Vec<String> {
    match listen {
        ListenAddress::ThisMac => vec![ryn_api::catalogue_address("127.0.0.1", port)],
        ListenAddress::AllNetworks => networks
            .iter()
            .map(|n| ryn_api::catalogue_address(&n.ip, port))
            .collect(),
        ListenAddress::Network(ip) => vec![ryn_api::catalogue_address(ip, port)],
    }
}

pub fn addresses(listen: &ListenAddress, port: u16, networks: &[Network]) -> Vec<String> {
    match listen {
        ListenAddress::ThisMac => Vec::new(),
        ListenAddress::AllNetworks => networks
            .iter()
            .map(|n| format!("{}:{port}", n.ip))
            .collect(),
        ListenAddress::Network(ip) => vec![format!("{ip}:{port}")],
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "config_write_makes_no_app_folder_tests.rs"]
mod config_write_makes_no_app_folder_tests;

#[cfg(test)]
#[path = "config_defaults_and_host_names_tests.rs"]
mod config_defaults_and_host_names_tests;

#[cfg(test)]
#[path = "config_network_order_tests.rs"]
mod config_network_order_tests;

#[cfg(test)]
#[path = "config_interface_flags_tests.rs"]
mod config_interface_flags_tests;

#[cfg(test)]
#[path = "config_linux_interface_names_tests.rs"]
mod config_linux_interface_names_tests;
