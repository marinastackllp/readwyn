//! Eject of the volume of a device: Disk Arbitration on macOS, udisks on Linux
//! (`docs/platforms/linux.md`, "The platform services"), and the Configuration Manager of Windows
//! (`docs/platforms/windows.md`, "Removable devices").

use std::path::Path;
use std::process::Command;
use std::time::Duration;

use ryn_api::child::ChildError;
use ryn_api::{ApiError, ApiResult, ErrorKind};
use ryn_parse::mountinfo::unescape;
use ryn_text::text;

/// The ejector of the system: Disk Arbitration on macOS, udisks on Linux, and
/// `CM_Request_Device_EjectW` on Windows. On macOS and on Linux, each step has a deadline
/// (`EJECT_DEADLINE`, `UNMOUNT_DEADLINE`, `POWER_OFF_DEADLINE`). At the deadline,
/// Readwyn stops the wait or kills the program (`ryn_api::child::run`), and the eject fails
/// with `core-device-not-ejected`, which asks the user to try again. A busy device gets more
/// tries (`UNMOUNT_RETRIES`) and then `core-device-in-use` (`Failure::error`).
pub fn system_eject(mount: &Path) -> ApiResult<()> {
    #[cfg(windows)]
    {
        windows::eject(mount)
    }
    #[cfg(target_os = "macos")]
    {
        macos::eject(mount)
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        udisks_eject(mount)
    }
}

/// Linux: unmounts the filesystem of `mount` through udisks, then powers off its drive,
/// as the eject of a file manager does. A drive that cannot power off (a disk that is
/// not removable) counts as ejected: its volume is gone. `--no-user-interaction` keeps
/// udisks from asking for a password on a terminal.
pub fn udisks_eject(mount: &Path) -> ApiResult<()> {
    let mountinfo = std::fs::read_to_string("/proc/self/mountinfo").unwrap_or_default();
    let device = mount_source(&mountinfo, mount).ok_or_else(|| {
        ApiError::new(ErrorKind::NotConnected, text!("core-device-not-connected"))
    })?;
    let device = device.as_ref();
    let unmount: [&std::ffi::OsStr; 4] = [
        "unmount".as_ref(),
        "--no-user-interaction".as_ref(),
        "--block-device".as_ref(),
        device,
    ];
    // A program that still reads the device (a file manager, the indexer of the desktop)
    // makes udisks refuse with "target is busy" for a short time: a second try works.
    with_tries(
        || output_of("udisksctl", &unmount, UNMOUNT_DEADLINE),
        Failure::is_busy,
        UNMOUNT_PAUSE,
        UNMOUNT_RETRIES,
    )
    .map_err(|failure| failure.error())?;
    let _ = run(
        "udisksctl",
        &[
            "power-off".as_ref(),
            "--no-user-interaction".as_ref(),
            "--block-device".as_ref(),
            device,
        ],
        POWER_OFF_DEADLINE,
    );
    Ok(())
}

/// The longest wait for each answer of Disk Arbitration on macOS (the unmount, the eject): 120 s.
/// The unmount first writes the buffered data to the device, and a slow card takes some time
/// for a large book.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const EJECT_DEADLINE: Duration = Duration::from_secs(120);

/// The longest wait for one unmount of udisks: 120 s, for the same reason as
/// [`EJECT_DEADLINE`].
const UNMOUNT_DEADLINE: Duration = Duration::from_secs(120);

/// The longest wait for the power-off of udisks: 30 s. The volume is already unmounted, so
/// no data is left to write.
const POWER_OFF_DEADLINE: Duration = Duration::from_secs(30);

/// The more tries of a refused unmount of udisks or of Disk Arbitration while the device is
/// busy, and the pause before each: about 10 s in all.
const UNMOUNT_RETRIES: u32 = 5;
const UNMOUNT_PAUSE: std::time::Duration = std::time::Duration::from_secs(2);

/// A system program that failed: it did not start, or it ended with an error.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Failure {
    /// The program did not start: the error of the system.
    NotStarted(String),
    /// The program ended with an error: its error output.
    Failed(String),
    /// The program did not end within its deadline, and was killed: the deadline. For Disk
    /// Arbitration, its answer did not come within the deadline.
    TimedOut(Duration),
    /// Disk Arbitration of macOS refused: the status of its dissenter (`DAReturn`), and the
    /// text of the dissenter if it gave one.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Refused { status: i32, text: Option<String> },
}

/// The status `kDAReturnBusy` of Disk Arbitration: another program holds a file of the
/// volume open.
const DA_RETURN_BUSY: i32 = 0xF8DA_0002_u32 as i32;

/// The status of Disk Arbitration for the error `EBUSY` of `unmount(2)`: `unix_err(EBUSY)`.
const DA_UNIX_EBUSY: i32 = 0xC000 | 16;

/// The name of a status of Disk Arbitration (`kDAReturnNotPermitted`), or its number in hex
/// for a status without a name.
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
    /// True if the device is busy: another program holds a file of it open. udisks names
    /// the error `org.freedesktop.UDisks2.Error.DeviceBusy`, `umount` says "target is
    /// busy", and Disk Arbitration gives `kDAReturnBusy` or `unix_err(EBUSY)`.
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

    /// The error that the app shows: a busy device asks the user to close the program
    /// that uses it, as on Windows. Another failure gives `core-device-not-ejected`, and the
    /// words of the system go to the log.
    pub(crate) fn error(&self) -> ApiError {
        match self {
            Failure::NotStarted(error) => {
                log::warn!("an eject: {error}");
                ApiError::other(text!("core-device-not-ejected"))
            }
            Failure::TimedOut(_) => ApiError::other(text!("core-device-eject-timed-out")),
            _ if self.is_busy() => ApiError::other(text!("core-device-in-use")),
            Failure::Failed(output) => {
                log::warn!("an eject: {output}");
                ApiError::other(text!("core-device-not-ejected"))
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
            }
        }
    }
}

fn run(program: &str, args: &[&std::ffi::OsStr], deadline: Duration) -> ApiResult<()> {
    output_of(program, args, deadline).map_err(|failure| failure.error())
}

/// Runs `program` with `args`, and kills it if it does not end within `deadline`.
fn output_of(program: &str, args: &[&std::ffi::OsStr], deadline: Duration) -> Result<(), Failure> {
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

/// The source device of the mount at `mount` in the text of `/proc/self/mountinfo`. A
/// line is "ID PARENT MAJOR:MINOR ROOT MOUNT-POINT OPTIONS [OPTIONAL...] - TYPE SOURCE
/// SUPER-OPTIONS". The mount point escapes a space, a tab, a newline, and a backslash
/// in octal (`\040`). The last mount on a point is the one that shows.
pub(crate) fn mount_source(mountinfo: &str, mount: &Path) -> Option<String> {
    let mount = mount.to_str()?;
    mountinfo.lines().rev().find_map(|line| {
        let (head, tail) = line.split_once(" - ")?;
        let point = head.split(' ').nth(4)?;
        let source = tail.split(' ').nth(1)?;
        (unescape(point) == mount).then(|| unescape(source))
    })
}

/// How a refused eject of Windows tries again: two more tries, 1 s apart, while another
/// program holds a file of the device open (`PNP_VetoOutstandingOpen`). Defender, the
/// Search indexer, and Explorer can hold a file for a short time.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn eject_with_tries<V>(
    attempt: impl FnMut() -> Result<(), V>,
    busy: impl Fn(&V) -> bool,
    pause: std::time::Duration,
) -> Result<(), V> {
    with_tries(attempt, busy, pause, 2)
}

/// Runs `attempt` again after `pause`, at most `retries` more times, while it fails with
/// an error that `busy` accepts. Another error returns at once.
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

    /// The share flags `FILE_SHARE_READ | FILE_SHARE_WRITE`.
    const SHARE_READ_WRITE: u32 = 0x3;

    /// The number of the disk of the device at `path` (`\\.\E:`, or the path of an
    /// interface of a disk).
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

    /// The device instance of the disk with the number `wanted`.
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
            // The detail: a size field, then the path. A buffer of u64 keeps its alignment.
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

    /// One try: `Err(Some(veto))` if Windows refused with a veto, `Err(None)` for another
    /// failure.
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

    /// Ejects the USB device of the drive at `mount` (`E:\`): the disk of the volume
    /// (`IOCTL_STORAGE_GET_DEVICE_NUMBER`, SetupAPI), then its parent device
    /// (`CM_Get_Parent`), then `CM_Request_Device_EjectW`.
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
            Some(v) if v == PNP_VetoOutstandingOpen => ApiError::other(text!("core-device-in-use")),
            Some(v) => {
                log::warn!("an eject: veto {}", v.0);
                ApiError::other(text!("core-device-not-ejected"))
            }
            None => {
                log::warn!("an eject: CM_Request_Device_EjectW failed");
                ApiError::other(text!("core-device-not-ejected"))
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
