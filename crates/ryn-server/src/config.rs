//! The settings of the server of this Mac, the name of this Mac, and its networks.

use ryn_text::text;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::server::DEFAULT_PORT;
use ryn_api::{ApiError, ApiResult, ListenAddress, Network};
use serde::{Deserialize, Serialize};

/// `server.json` in the app folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerConfig {
    /// The setting "Readwyn server": the server runs in the background after the app
    /// quits. The server listens on TCP only while this is on and its process holds the
    /// libraries. While it is off, the server has no TCP port and makes no pairing code, so
    /// no other Mac can connect, also while the app is open. `Server::save_enabled` opens or
    /// closes the port at once.
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub listen: ListenAddress,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "yes")]
    pub menu_bar_icon: bool,
    /// The setting "Share with reader apps (OPDS)": the catalogue listens while it and
    /// `enabled` are on.
    #[serde(default)]
    pub opds: bool,
    /// The port of the OPDS catalogue, on the address of `listen`.
    #[serde(default = "default_opds_port")]
    pub opds_port: u16,
    /// The other names of this Mac that the catalogue answers (`opds::names`).
    #[serde(default)]
    pub opds_names: Vec<String>,
    /// The marks of the networks that the user shares on (`crate::network_marks`): the
    /// networks of `listen` when the user chose it, turned the server on, or chose "Share on
    /// this network". On a network with another mark, sharing pauses
    /// (`docs/engine/server.md`, "Sharing pauses on another network").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared_networks: Vec<String>,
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
        }
    }
}

impl ServerConfig {
    pub fn file(app_support: &Path) -> PathBuf {
        app_support.join("server.json")
    }

    /// Reads the settings. A missing file, one that does not read, and one that does not
    /// parse give the defaults: Readwyn server is off, so no other device connects. The
    /// other readers of the file (the launch agent, the start of the client, the command
    /// host) use it. Only the server writes the file, and it reads with
    /// [`ServerConfig::read`].
    pub fn load(app_support: &Path) -> ServerConfig {
        ServerConfig::read(app_support).unwrap_or_default()
    }

    /// Reads the settings. A missing file gives the defaults. A file that does not read is
    /// the error with its fault, and a file that does not parse (a newer version wrote it,
    /// or it is damaged) is the error of the file (`ryn_core::config::unreadable_file_error`):
    /// the server never writes over such a file. The server then runs with the defaults.
    /// Its status gives the message of the file (`core-file-unreadable`, or the message of
    /// the fault), and Settings shows it under the switch of Readwyn server, with "Reset…"
    /// if the file does not parse (`docs/storage.md`, "A reset of a file that does not
    /// parse").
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

    /// Makes the app folder if it is missing, then writes the settings
    /// ([`ServerConfig::write`]). Only a new home uses it: the setup of a home before the
    /// first start, and the tests. The server writes with [`ServerConfig::write`].
    pub fn save(&self, app_support: &Path) -> ApiResult<()> {
        fs::create_dir_all(app_support).map_err(|e| ryn_api::fault::io_error(app_support, &e))?;
        self.write(app_support)
    }

    /// Replaces `server.json` in the app folder `app_support` in one step, made durable
    /// (`ryn_api::fs_temp::replace`). The keys of a newer version stay
    /// (`ryn_host::kept_json`). The app folder is not made again: if it is gone (a
    /// disk that left, a folder that the user moved), the write gives `fault-folder-gone`,
    /// and the settings do not go into a new folder under the old name (`docs/storage.md`,
    /// "A folder that is gone").
    pub fn write(&self, app_support: &Path) -> ApiResult<()> {
        self.write_set(app_support, &[])
    }

    /// [`ServerConfig::write`] for a change that sets the values at the JSON pointers `set`
    /// (for example `/listen`): they go into the file also if they are the values that this
    /// version read in place of values of a newer version (`ryn_host::kept_json::kept`).
    pub fn write_set(&self, app_support: &Path, set: &[String]) -> ApiResult<()> {
        let path = ServerConfig::file(app_support);
        let lists = ryn_core::kept_json::Lists::default();
        let json = ryn_core::kept_json::bytes_over(&path, self, lists, set)
            .map_err(|e| ApiError::other(format!("{}: {e}", path.display())))?;
        ryn_api::fs_temp::replace(&path, &json).map_err(|e| ryn_api::fault::io_error(&path, &e))
    }
}

/// The name of this Mac, as Sharing in System Settings shows it. On Windows, the name of
/// this computer (`GetComputerNameExW`).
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

/// The IPv4 networks of this Mac, without the loopback, sorted by interface name. Each
/// has the name that System Settings › Network shows, for example "Wi-Fi". The list has
/// only interfaces that are up, without the loopback and the link-local addresses. An
/// interface without a localized name, for example a VPN (`utun3`), keeps its interface
/// name. On Linux, the name comes from `/sys/class/net` (`docs/platforms/linux.md`, "The
/// platform services"). `ServerStatus::networks` gives this list.
pub fn networks() -> Vec<Network> {
    #[cfg(unix)]
    {
        named_networks(interface_addresses(), &interface_names())
    }
    #[cfg(windows)]
    {
        let (found, names) = adapters();
        named_networks(found, &names)
    }
}

fn named_networks(
    mut found: Vec<(String, String)>,
    names: &HashMap<String, String>,
) -> Vec<Network> {
    found.sort();
    found.dedup();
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

/// The interface name and the IPv4 address of each network of this computer, as
/// [`networks`] reads them, without the names that the user sees.
pub(crate) fn interfaces() -> Vec<(String, String)> {
    #[cfg(unix)]
    {
        interface_addresses()
    }
    #[cfg(windows)]
    {
        adapters().0
    }
}

/// The name of each network interface that macOS knows, by interface name: "en0" →
/// "Wi-Fi". A VPN interface has no name here.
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

/// The name of each network interface of a Linux system, by interface name: "Wi-Fi" for
/// a wireless interface, "Ethernet" for another interface of a network device. A virtual
/// interface (a bridge, a VPN) has no name here.
#[cfg(all(unix, not(target_os = "macos")))]
fn interface_names() -> HashMap<String, String> {
    interface_names_in(Path::new("/sys/class/net"))
}

/// The names of `interface_names` from `dir`, a folder with one entry for each network
/// interface, as `/sys/class/net`.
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

/// The interface name and the IPv4 address of each interface that is up, without the
/// loopback and the link-local addresses.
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

/// The name of this computer on Windows (`ComputerNameDnsHostname`), as Settings › System
/// › About shows it.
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

/// The name of a network of Windows by the type of its adapter: "Wi-Fi" for
/// `IF_TYPE_IEEE80211` (71), "Ethernet" for `IF_TYPE_ETHERNET_CSMACD` (6), else the
/// friendly name of the adapter.
#[cfg(any(windows, test))]
fn windows_network_name(if_type: u32, friendly: &str) -> String {
    match if_type {
        71 => text!("server-network-wifi").to_owned(),
        6 => text!("server-network-ethernet").to_owned(),
        _ => friendly.to_owned(),
    }
}

/// The adapter name and the IPv4 address of each adapter of Windows that is up, without
/// the loopback and the link-local addresses, and the name of each adapter
/// (`GetAdaptersAddresses`).
#[cfg(windows)]
fn adapters() -> (Vec<(String, String)>, HashMap<String, String>) {
    use windows::Win32::NetworkManagement::IpHelper::{
        GAA_FLAG_SKIP_ANYCAST, GAA_FLAG_SKIP_DNS_SERVER, GAA_FLAG_SKIP_MULTICAST,
        GetAdaptersAddresses, IP_ADAPTER_ADDRESSES_LH,
    };
    use windows::Win32::NetworkManagement::Ndis::IfOperStatusUp;
    use windows::Win32::Networking::WinSock::{AF_INET, SOCKADDR_IN};
    /// `ERROR_BUFFER_OVERFLOW` and `IF_TYPE_SOFTWARE_LOOPBACK` of the Windows SDK.
    const BUFFER_OVERFLOW: u32 = 111;
    const LOOPBACK: u32 = 24;
    let mut found = Vec::new();
    let mut names = HashMap::new();
    let mut size: u32 = 16 * 1024;
    let mut buf: Vec<u64> = Vec::new();
    for _ in 0..4 {
        buf = vec![0u64; (size as usize).div_ceil(8)];
        // SAFETY: the buffer has at least `size` bytes, aligned for the structures.
        let rc = unsafe {
            GetAdaptersAddresses(
                u32::from(AF_INET.0),
                GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER,
                None,
                Some(buf.as_mut_ptr().cast()),
                &mut size,
            )
        };
        match rc {
            0 => break,
            BUFFER_OVERFLOW => continue,
            _ => return (found, names),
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
            names.insert(key.clone(), windows_network_name(adapter.IfType, &friendly));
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
                found.push((key.clone(), ip.to_string()));
            }
        }
    }
    (found, names)
}

/// The addresses of the OPDS catalogue on `listen`: one for each network, or the
/// address of this Mac only.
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

/// The addresses that another Mac can enter for a server that listens on `listen`.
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
#[path = "config_interface_flags_tests.rs"]
mod config_interface_flags_tests;

#[cfg(test)]
#[path = "config_linux_interface_names_tests.rs"]
mod config_linux_interface_names_tests;
