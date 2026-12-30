use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ryn_api::child::ChildError;
use ryn_api::{ApiError, ApiResult, ErrorKind};
use ryn_parse::mountinfo::unescape;
use ryn_text::text;

pub fn system_eject(mount: &Path, card: Option<&Path>) -> ApiResult<()> {
    #[cfg(windows)]
    {
        // The eject of the USB device takes the card too.
        let _ = card;
        windows::eject(mount)
    }
    #[cfg(target_os = "macos")]
    {
        macos::eject(mount, card)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        udisks_eject(mount, card)
    }
}

/// A drive that cannot power off (a disk that is not removable) counts as ejected: its volume is
/// gone.
pub fn udisks_eject(mount: &Path, card: Option<&Path>) -> ApiResult<()> {
    let mountinfo = std::fs::read("/proc/self/mountinfo").map_err(|error| {
        log::warn!("an eject: /proc/self/mountinfo: {error}");
        ApiError::other(text!("core-device-not-ejected")).marked(ryn_api::ErrorMark::SaysWhatFailed)
    })?;
    let sysfs = Path::new("/sys");
    udisks_eject_with(
        &mountinfo,
        sysfs,
        mount,
        card,
        UNMOUNT_PAUSE,
        |args, deadline| output_of("udisksctl", args, deadline),
    )
}

fn udisks_eject_with(
    mountinfo: &[u8],
    sysfs: &Path,
    mount: &Path,
    card: Option<&Path>,
    pause: Duration,
    udisksctl: impl Fn(&[&OsStr], Duration) -> Result<(), Failure>,
) -> ApiResult<()> {
    let device = mount_source(mountinfo, mount).ok_or_else(|| {
        ApiError::new(ErrorKind::NotConnected, text!("core-device-not-connected"))
    })?;
    let mut others = other_volumes(mountinfo, sysfs, &device);
    others.extend(card.and_then(|card| mount_source(mountinfo, card)));
    others.sort();
    others.dedup();
    let args =
        |verb, device| [verb, "--no-user-interaction", "--block-device", device].map(OsStr::new);
    for device in others.iter().chain([&device]) {
        // A file manager or the indexer of the desktop makes udisks refuse with "target is busy"
        // for a short time.
        with_tries(
            || udisksctl(&args("unmount", device), UNMOUNT_DEADLINE),
            Failure::is_busy,
            pause,
            UNMOUNT_RETRIES,
        )
        .map_err(|failure| failure.error())?;
    }
    let _ = udisksctl(&args("power-off", &device), POWER_OFF_DEADLINE);
    Ok(())
}

/// The mounted volumes that go with `device` when the user pulls the cable: the logical units of
/// one USB device share their SCSI target.
fn other_volumes(mountinfo: &[u8], sysfs: &Path, device: &str) -> Vec<String> {
    let target_of = |source: &str| {
        let block = sysfs
            .join("class/block")
            .join(source.strip_prefix("/dev/")?);
        let is_target = |path: &&Path| {
            path.file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("target"))
        };
        let path = block.canonicalize().ok()?;
        path.ancestors().find(is_target).map(Path::to_owned)
    };
    let Some(target) = target_of(device) else {
        return Vec::new();
    };
    mounts_in(&String::from_utf8_lossy(mountinfo))
        .map(|(_, source)| source)
        .filter(|source| source != device && target_of(source).as_ref() == Some(&target))
        .collect()
}

/// The unmount first writes the buffered data, and a slow card takes some time for a large book.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const EJECT_DEADLINE: Duration = Duration::from_secs(120);

const UNMOUNT_DEADLINE: Duration = Duration::from_secs(120);

const POWER_OFF_DEADLINE: Duration = Duration::from_secs(30);

const UNMOUNT_RETRIES: u32 = 5;
const UNMOUNT_PAUSE: std::time::Duration = std::time::Duration::from_secs(2);

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Failure {
    NotStarted(String),
    Failed(String),
    TimedOut(Duration),
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Refused {
        status: i32,
        text: Option<String>,
    },
}

const DA_RETURN_BUSY: i32 = 0xF8DA_0002_u32 as i32;

/// `unix_err(EBUSY)`: the form in which Disk Arbitration gives the error of `unmount(2)`.
const DA_UNIX_EBUSY: i32 = 0xC000 | 16;

fn da_status_name(status: i32) -> String {
    const NAMES: [&str; 12] = [
        "kDAReturnError",
        "kDAReturnBusy",
        "kDAReturnBadArgument",
        "kDAReturnExclusiveAccess",
        "kDAReturnNoResources",
        "kDAReturnNotFound",
        "kDAReturnNotMounted",
        "kDAReturnNotPermitted",
        "kDAReturnNotPrivileged",
        "kDAReturnNotReady",
        "kDAReturnNotWritable",
        "kDAReturnUnsupported",
    ];
    let code = status as u32;
    match code
        .checked_sub(0xF8DA_0001)
        .and_then(|index| NAMES.get(index as usize))
    {
        Some(name) => (*name).to_owned(),
        // Not UI text: the code of Disk Arbitration, for a report.
        None => format!("{code:#010x}"),
    }
}

impl Failure {
    pub(crate) fn is_busy(&self) -> bool {
        match self {
            Failure::Failed(output) => {
                output.contains("org.freedesktop.UDisks2.Error.DeviceBusy")
                    // Not UI text: the words of `umount` for a busy device.
                    || output.contains("target is busy")
            }
            Failure::Refused { status, .. } => {
                *status == DA_RETURN_BUSY || *status == DA_UNIX_EBUSY
            }
            Failure::NotStarted(_) | Failure::TimedOut(_) => false,
        }
    }

    pub(crate) fn error(&self) -> ApiError {
        match self {
            Failure::NotStarted(error) => {
                log::warn!("an eject: {error}");
                ApiError::other(text!("core-device-not-ejected"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            }
            Failure::TimedOut(_) => ApiError::other(text!("core-device-eject-timed-out"))
                .marked(ryn_api::ErrorMark::SaysWhatFailed),
            _ if self.is_busy() => ApiError::other(text!("core-device-in-use"))
                .marked(ryn_api::ErrorMark::SaysWhatFailed),
            Failure::Failed(output) => {
                log::warn!("an eject: {output}");
                ApiError::other(text!("core-device-not-ejected"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            }
            Failure::Refused { status, text } => {
                let name = da_status_name(*status);
                let error = match text {
                    // Not UI text: the status and the text of Disk Arbitration, for a report.
                    Some(text) => format!("{name}: {text}"),
                    None => name,
                };
                log::warn!("an eject: {error}");
                ApiError::other(text!("core-device-not-ejected"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            }
        }
    }
}

fn output_of(program: &str, args: &[&OsStr], deadline: Duration) -> Result<(), Failure> {
    let output =
        ryn_api::child::run(Command::new(program).args(args), None, deadline).map_err(|error| {
            match error {
                // Not UI text: an error of the system program, for developers.
                ChildError::NotStarted(e) => Failure::NotStarted(format!("{program}: {e}")),
                // Not UI text: an error of the system program, for developers.
                ChildError::Io(e) => Failure::Failed(format!("{program}: {e}")),
                ChildError::TimedOut(deadline) => Failure::TimedOut(deadline),
            }
        })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(Failure::Failed(
            String::from_utf8_lossy(&output.stderr).trim().to_owned(),
        ))
    }
}

/// The last mount on a point is the one that shows.
pub(crate) fn mount_source(mountinfo: &[u8], mount: &Path) -> Option<String> {
    // The kernel writes the resolved path, and `/media` can be a link to `/run/media`.
    let mount = std::fs::canonicalize(mount).unwrap_or_else(|_| mount.to_owned());
    let mount = mount.to_str()?;
    mounts_in(&String::from_utf8_lossy(mountinfo))
        .rev()
        .find_map(|(point, source)| (point == mount).then_some(source))
}

fn mounts_in(mountinfo: &str) -> impl DoubleEndedIterator<Item = (String, String)> {
    mountinfo.lines().filter_map(|line| {
        let (head, tail) = line.split_once(" - ")?;
        let point = head.split(' ').nth(4)?;
        let source = tail.split(' ').nth(1)?;
        Some((unescape(point), unescape(source)))
    })
}

/// Defender, the Search indexer, and Explorer can hold a file of the device for a short time.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn eject_with_tries<V>(
    attempt: impl FnMut() -> Result<(), V>,
    busy: impl Fn(&V) -> bool,
    pause: std::time::Duration,
) -> Result<(), V> {
    with_tries(attempt, busy, pause, 2)
}

pub(crate) fn with_tries<V>(
    mut attempt: impl FnMut() -> Result<(), V>,
    busy: impl Fn(&V) -> bool,
    pause: std::time::Duration,
    retries: u32,
) -> Result<(), V> {
    let mut left = retries;
    loop {
        match attempt() {
            Err(veto) if busy(&veto) && left > 0 => {
                left -= 1;
                std::thread::sleep(pause);
            }
            other => return other,
        }
    }
}

#[cfg(target_os = "macos")]
#[path = "eject_macos.rs"]
mod macos;

#[cfg(windows)]
mod windows {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::path::Path;
    use std::time::Duration;

    use ryn_api::{ApiError, ApiResult, ErrorKind};
    use ryn_text::text;
    use windows::Win32::Devices::DeviceAndDriverInstallation::{
        CM_Get_Parent, CM_Request_Device_EjectW, CR_SUCCESS, DIGCF_DEVICEINTERFACE, DIGCF_PRESENT,
        PNP_VETO_TYPE, PNP_VetoOutstandingOpen, SP_DEVICE_INTERFACE_DATA,
        SP_DEVICE_INTERFACE_DETAIL_DATA_W, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList,
        SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInterfaceDetailW,
    };
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::Win32::System::Ioctl::{
        GUID_DEVINTERFACE_DISK, IOCTL_STORAGE_GET_DEVICE_NUMBER, STORAGE_DEVICE_NUMBER,
    };
    use windows::core::PCWSTR;

    const SHARE_READ_WRITE: u32 = 0x3;

    fn device_number(path: &str) -> Option<u32> {
        // No access right: the query needs none, and no other program loses its handle.
        let file = std::fs::OpenOptions::new()
            .access_mode(0)
            .share_mode(SHARE_READ_WRITE)
            .open(path)
            .ok()?;
        let mut number = STORAGE_DEVICE_NUMBER::default();
        let mut returned = 0u32;
        // SAFETY: the handle is open for the call; the output is a STORAGE_DEVICE_NUMBER.
        unsafe {
            DeviceIoControl(
                HANDLE(file.as_raw_handle()),
                IOCTL_STORAGE_GET_DEVICE_NUMBER,
                None,
                0,
                Some((&mut number as *mut STORAGE_DEVICE_NUMBER).cast()),
                size_of::<STORAGE_DEVICE_NUMBER>() as u32,
                Some(&mut returned),
                None,
            )
        }
        .ok()?;
        Some(number.DeviceNumber)
    }

    fn disk_instance(wanted: u32) -> Option<u32> {
        // SAFETY: the list is destroyed below.
        let set = unsafe {
            SetupDiGetClassDevsW(
                Some(&GUID_DEVINTERFACE_DISK),
                PCWSTR::null(),
                None,
                DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
            )
        }
        .ok()?;
        let mut found = None;
        for index in 0.. {
            let mut interface = SP_DEVICE_INTERFACE_DATA {
                cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
                ..Default::default()
            };
            // SAFETY: `set` is valid; `interface` has its size set.
            if unsafe {
                SetupDiEnumDeviceInterfaces(
                    set,
                    None,
                    &GUID_DEVINTERFACE_DISK,
                    index,
                    &mut interface,
                )
            }
            .is_err()
            {
                break;
            }
            // A buffer of u64 keeps the alignment of the structure.
            let mut buffer = vec![0u64; 256];
            let detail = buffer
                .as_mut_ptr()
                .cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
            // SAFETY: the buffer holds 2048 bytes, more than the structure.
            unsafe { (*detail).cbSize = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>() as u32 };
            let mut info = SP_DEVINFO_DATA {
                cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
                ..Default::default()
            };
            // SAFETY: the buffer is 2048 bytes long, as the size says.
            let got = unsafe {
                SetupDiGetDeviceInterfaceDetailW(
                    set,
                    &interface,
                    Some(detail),
                    2048,
                    None,
                    Some(&mut info),
                )
            };
            if got.is_err() {
                continue;
            }
            // SAFETY: the call wrote a NUL-terminated path after the size field.
            let path =
                unsafe { PCWSTR((*detail).DevicePath.as_ptr()).to_string() }.unwrap_or_default();
            if device_number(&path) == Some(wanted) {
                found = Some(info.DevInst);
                break;
            }
        }
        // SAFETY: `set` came from SetupDiGetClassDevsW and is not used after this.
        let _ = unsafe { SetupDiDestroyDeviceInfoList(set) };
        found
    }

    fn request(instance: u32) -> Result<(), Option<PNP_VETO_TYPE>> {
        let mut veto = PNP_VETO_TYPE::default();
        let mut name = [0u16; 260];
        // SAFETY: the outputs are valid for the call.
        let result =
            unsafe { CM_Request_Device_EjectW(instance, Some(&mut veto), Some(&mut name), 0) };
        if result != CR_SUCCESS {
            return Err(None);
        }
        if veto.0 != 0 {
            return Err(Some(veto));
        }
        Ok(())
    }

    pub(super) fn eject(mount: &Path) -> ApiResult<()> {
        let not_connected =
            || ApiError::new(ErrorKind::NotConnected, text!("core-device-not-connected"));
        let text = mount.to_string_lossy();
        let letter = text
            .chars()
            .next()
            .filter(|c| c.is_ascii_alphabetic() && text[1..].starts_with(':'))
            .ok_or_else(not_connected)?;
        let number = device_number(&format!(r"\\.\{letter}:")).ok_or_else(not_connected)?;
        let disk = disk_instance(number).ok_or_else(not_connected)?;
        let mut parent = 0u32;
        // SAFETY: the output is valid for the call.
        let instance = if unsafe { CM_Get_Parent(&mut parent, disk, 0) } == CR_SUCCESS {
            parent
        } else {
            disk
        };
        super::eject_with_tries(
            || request(instance),
            |veto| *veto == Some(PNP_VetoOutstandingOpen),
            Duration::from_secs(1),
        )
        .map_err(|veto| match veto {
            Some(v) if v == PNP_VetoOutstandingOpen => ApiError::other(text!("core-device-in-use"))
                .marked(ryn_api::ErrorMark::SaysWhatFailed),
            Some(v) => {
                log::warn!("an eject: veto {}", v.0);
                ApiError::other(text!("core-device-not-ejected"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            }
            None => {
                log::warn!("an eject: CM_Request_Device_EjectW failed");
                ApiError::other(text!("core-device-not-ejected"))
                    .marked(ryn_api::ErrorMark::SaysWhatFailed)
            }
        })
    }
}

#[cfg(test)]
#[path = "eject_tries_tests.rs"]
mod eject_tries_tests;

#[cfg(test)]
#[path = "eject_deadline_tests.rs"]
mod eject_deadline_tests;

#[cfg(test)]
#[path = "eject_tests.rs"]
mod tests;
