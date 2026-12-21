//! macOS: the eject of a volume through Disk Arbitration, in the process of Readwyn.
//!
//! Readwyn does not start `diskutil eject`. A child process inherits the App Sandbox of the
//! app, and the sandbox denies `diskutil` its lookup of `com.apple.storagekitd`: `diskutil`
//! then says "Failed to find disk" for a volume that is mounted. Disk Arbitration is the
//! public service of macOS for the unmount and the eject of a disk.

use std::ffi::c_void;
use std::path::Path;
use std::ptr;
use std::sync::mpsc;

use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::string::{CFString, CFStringRef};
use core_foundation::url::{CFURL, CFURLRef};
use ryn_api::{ApiError, ApiResult, ErrorKind};
use ryn_text::text;

use super::{EJECT_DEADLINE, Failure, UNMOUNT_PAUSE, UNMOUNT_RETRIES, with_tries};

/// The callback of `DADiskUnmount` and of `DADiskEject`: the disk, the dissenter (null if the
/// request worked), and the context of the request.
type DiskCallback = extern "C" fn(disk: CFTypeRef, dissenter: CFTypeRef, context: *mut c_void);

/// `kDADiskUnmountOptionWhole`: the unmount of each volume of the whole disk.
const UNMOUNT_WHOLE: u32 = 0x1;

/// `kDADiskEjectOptionDefault`.
const EJECT_DEFAULT: u32 = 0x0;

#[link(name = "DiskArbitration", kind = "framework")]
unsafe extern "C" {
    fn DASessionCreate(allocator: CFTypeRef) -> CFTypeRef;
    fn DASessionSetDispatchQueue(session: CFTypeRef, queue: *mut c_void);
    fn DADiskCreateFromVolumePath(
        allocator: CFTypeRef,
        session: CFTypeRef,
        path: CFURLRef,
    ) -> CFTypeRef;
    fn DADiskCopyWholeDisk(disk: CFTypeRef) -> CFTypeRef;
    fn DADiskUnmount(disk: CFTypeRef, options: u32, callback: DiskCallback, context: *mut c_void);
    fn DADiskEject(disk: CFTypeRef, options: u32, callback: DiskCallback, context: *mut c_void);
    fn DADissenterGetStatus(dissenter: CFTypeRef) -> i32;
    fn DADissenterGetStatusString(dissenter: CFTypeRef) -> CFStringRef;
}

// libdispatch, in libSystem.
unsafe extern "C" {
    fn dispatch_queue_create(label: *const std::ffi::c_char, attr: *const c_void) -> *mut c_void;
    fn dispatch_release(object: *mut c_void);
}

/// A Core Foundation object that this module made (create rule): released at the drop.
struct Owned(CFTypeRef);

impl Owned {
    fn new(object: CFTypeRef) -> Option<Self> {
        (!object.is_null()).then_some(Owned(object))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the object came from a create or copy call, and nothing uses it after this.
        unsafe { CFRelease(self.0) }
    }
}

/// A session of Disk Arbitration. Its answers come on a queue of its own, so the wait does
/// not need a run loop.
struct Session {
    session: Owned,
    queue: *mut c_void,
}

impl Session {
    fn new() -> Option<Self> {
        // SAFETY: a null allocator is the default allocator.
        let session = Owned::new(unsafe { DASessionCreate(ptr::null()) })?;
        // SAFETY: the label is a C string; a null attribute makes a serial queue.
        let queue = unsafe { dispatch_queue_create(c"com.readwyn.eject".as_ptr(), ptr::null()) };
        if queue.is_null() {
            return None;
        }
        // SAFETY: the session and the queue are valid until the drop.
        unsafe { DASessionSetDispatchQueue(session.0, queue) };
        Some(Session { session, queue })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: the session stops using the queue before the queue goes; the session goes
        // after this, with its field.
        unsafe {
            DASessionSetDispatchQueue(self.session.0, ptr::null_mut());
            dispatch_release(self.queue);
        }
    }
}

/// The answer of Disk Arbitration to one request: `None` if the request worked, else the
/// status of the dissenter and its text.
type Answer = Option<(i32, Option<String>)>;

extern "C" fn answered(_disk: CFTypeRef, dissenter: CFTypeRef, context: *mut c_void) {
    // SAFETY: `context` is the sender that `request` boxed for this one answer. Disk
    // Arbitration calls the callback once for each request.
    let sender = unsafe { Box::from_raw(context.cast::<mpsc::Sender<Answer>>()) };
    let answer = (!dissenter.is_null()).then(|| {
        // SAFETY: the dissenter is valid during the callback, and its string is borrowed
        // (get rule).
        let status = unsafe { DADissenterGetStatus(dissenter) };
        let text = unsafe { DADissenterGetStatusString(dissenter) };
        let text = (!text.is_null())
            .then(|| unsafe { CFString::wrap_under_get_rule(text) }.to_string())
            .filter(|text| !text.is_empty());
        (status, text)
    });
    // The receiver is gone after the deadline: the answer then goes nowhere.
    let _ = sender.send(answer);
}

/// Sends one request with `call`, and waits for its answer at most [`EJECT_DEADLINE`].
fn request(call: impl FnOnce(DiskCallback, *mut c_void)) -> Result<(), Failure> {
    let (sender, receiver) = mpsc::channel::<Answer>();
    // The callback frees the box. If no answer comes before the session ends, the box stays:
    // a few bytes, and never a callback with a freed context.
    let context = Box::into_raw(Box::new(sender)).cast::<c_void>();
    call(answered, context);
    match receiver.recv_timeout(EJECT_DEADLINE) {
        Ok(None) => Ok(()),
        Ok(Some((status, text))) => Err(Failure::Refused { status, text }),
        Err(_) => Err(Failure::TimedOut(EJECT_DEADLINE)),
    }
}

/// Ejects the disk of the volume at `mount`: the unmount of each volume of the whole disk,
/// then the eject of the disk, as the eject of the Finder does. A busy unmount tries again,
/// as on Linux.
pub(super) fn eject(mount: &Path) -> ApiResult<()> {
    let not_connected =
        || ApiError::new(ErrorKind::NotConnected, text!("core-device-not-connected"));
    let session = Session::new().ok_or_else(|| {
        log::warn!("an eject: DASessionCreate failed");
        ApiError::other(text!("core-device-not-ejected"))
    })?;
    let url = CFURL::from_path(mount, true).ok_or_else(not_connected)?;
    // SAFETY: the session and the URL are valid; the disk is a new object (create rule).
    // A path that is no mounted volume gives no disk.
    let volume = Owned::new(unsafe {
        DADiskCreateFromVolumePath(ptr::null(), session.session.0, url.as_concrete_TypeRef())
    })
    .ok_or_else(not_connected)?;
    // The whole disk: a device with a partition table mounts a volume of a part of the disk,
    // and the eject ejects the disk.
    // SAFETY: the volume is valid; the whole disk is a new object (copy rule).
    let whole = unsafe { DADiskCopyWholeDisk(volume.0) };
    let disk = Owned::new(whole).unwrap_or(volume);
    with_tries(
        || {
            request(|callback, context| {
                // SAFETY: the disk is valid while the request waits; the context is for the
                // callback.
                unsafe { DADiskUnmount(disk.0, UNMOUNT_WHOLE, callback, context) }
            })
        },
        Failure::is_busy,
        UNMOUNT_PAUSE,
        UNMOUNT_RETRIES,
    )
    .map_err(|failure| failure.error())?;
    request(|callback, context| {
        // SAFETY: as for the unmount.
        unsafe { DADiskEject(disk.0, EJECT_DEFAULT, callback, context) }
    })
    .map_err(|failure| failure.error())
}
