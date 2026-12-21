//! The parts of a connection that depend on the system, for the server and the client:
//! the local socket between the app and the server of this computer, the check of the
//! user at its other end, the TCP keepalive of a connection to another computer, and the
//! look at a socket without a read (`docs/engine/server.md`, "The Unix socket").
//!
//! - On macOS and Linux, the local socket is a Unix socket of `std`.
//! - On Windows, it is an AF_UNIX socket of Windows 10 1803 and later (`uds_windows`). The
//!   server checks the user SID of the process at the other end
//!   (`SIO_AF_UNIX_GETPEERPID`, then the token of that process). The folder of the socket
//!   has an ACL for its owner only.

use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

#[cfg(unix)]
pub use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(windows)]
pub use uds_windows::{UnixListener, UnixStream};

/// A handle of a socket that [`peek_closed`] looks at.
#[cfg(unix)]
pub type SocketHandle = std::os::fd::OwnedFd;
#[cfg(windows)]
pub type SocketHandle = std::os::windows::io::OwnedSocket;

/// TCP keepalive on a protocol connection: the system sends a probe after this long
/// without traffic, ...
pub const KEEPALIVE_IDLE: Duration = Duration::from_secs(5);
/// ... then one probe each interval ...
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(2);
/// ... and drops the connection after this many probes without an answer (on macOS and
/// Windows; on Linux, [`UNACKED_DROP`] decides instead).
pub const KEEPALIVE_PROBES: u32 = 3;
/// How long data that this side sent may stay without an acknowledgment before the
/// system drops the connection. On Linux (`TCP_USER_TIMEOUT`) it also replaces the probe
/// count of keepalive. On Windows it is `TCP_MAXRT`.
pub const UNACKED_DROP: Duration = Duration::from_secs(15);

/// The handle of the socket of a local stream.
pub fn local_handle(stream: UnixStream) -> SocketHandle {
    #[cfg(unix)]
    {
        stream.into()
    }
    #[cfg(windows)]
    {
        use std::os::windows::io::{FromRawSocket, IntoRawSocket};
        // SAFETY: `into_raw_socket` gives up the socket, so the handle is its one owner.
        unsafe { SocketHandle::from_raw_socket(stream.into_raw_socket()) }
    }
}

/// The handle of the socket of a TCP stream.
pub fn tcp_handle(stream: TcpStream) -> SocketHandle {
    stream.into()
}

/// True if the process at the other end of `stream` runs as the user of this process.
pub fn peer_is_this_user(stream: &UnixStream) -> bool {
    #[cfg(unix)]
    {
        // SAFETY: geteuid has no preconditions and cannot fail.
        unix::peer_uid(stream) == Some(unsafe { libc::geteuid() })
    }
    #[cfg(windows)]
    {
        win::peer_is_this_user(stream)
    }
}

/// True if `socket` is a socket file that this user made. The owner of a socket file is
/// the user of the process that bound it.
pub fn socket_of_this_user(socket: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{FileTypeExt, MetadataExt};
        let Ok(metadata) = std::fs::symlink_metadata(socket) else {
            return false;
        };
        // SAFETY: geteuid has no preconditions and cannot fail.
        let user = unsafe { libc::geteuid() };
        metadata.file_type().is_socket() && metadata.uid() == user
    }
    #[cfg(windows)]
    {
        win::is_socket_file(socket) && win::owned_by_this_user(socket)
    }
}

/// True if `error` is the end of the read timeout of a socket, not of the connection: a
/// read or a write with a timeout gives `WouldBlock` on Unix (`EAGAIN`), and `TimedOut` on
/// Windows (`WSAETIMEDOUT`). On Unix, `TimedOut` is a connection that the system dropped.
pub fn is_read_timeout(error: &std::io::Error) -> bool {
    let kind = error.kind();
    kind == std::io::ErrorKind::WouldBlock
        || (cfg!(windows) && kind == std::io::ErrorKind::TimedOut)
}

/// True if the other end closed the connection of `socket`, or sent something that no
/// call asked for. The check reads nothing and does not wait.
pub fn peek_closed(socket: &SocketHandle) -> bool {
    #[cfg(unix)]
    {
        unix::peek_closed(socket)
    }
    #[cfg(windows)]
    {
        win::peek_closed(socket)
    }
}

/// Sets TCP keepalive and the drop time of unacknowledged data on a protocol connection.
/// A computer whose network goes away without a close then drops within about 11 s
/// (macOS, Windows: [`KEEPALIVE_IDLE`] + [`KEEPALIVE_PROBES`] × [`KEEPALIVE_INTERVAL`])
/// or 15 s (Linux, [`UNACKED_DROP`]) of silence. The other side's system answers the
/// probes also while a call runs long there, so a slow call is not cut, and an idle paired
/// connection stays open. The client sets it on each connection, and the server on each
/// connection of its protocol port: a paired Mac that drops ends its reading sessions then
/// (`docs/reading/time.md`).
pub fn keep_alive(stream: &TcpStream) {
    #[cfg(unix)]
    unix::keep_alive(stream);
    #[cfg(windows)]
    win::keep_alive(stream);
}

/// Makes the folder of the local socket if it does not exist, gives it an ACL for its
/// owner only, and checks that this user owns it. Windows only: on macOS and Linux the
/// server checks the mode `0700` (`ryn_server::server::prepare_socket_folder`).
#[cfg(windows)]
pub fn prepare_private_folder(folder: &Path) -> Result<(), String> {
    win::prepare_private_folder(folder)
}

#[cfg(unix)]
mod unix {
    use std::net::TcpStream;
    use std::os::fd::AsRawFd;
    use std::time::Duration;

    use super::{
        KEEPALIVE_IDLE, KEEPALIVE_INTERVAL, KEEPALIVE_PROBES, SocketHandle, UNACKED_DROP,
        UnixStream,
    };

    /// `TCP_RXT_CONNDROPTIME` of `<netinet/tcp.h>` on macOS (not in the `libc` crate).
    #[cfg(target_os = "macos")]
    const TCP_RXT_CONNDROPTIME: libc::c_int = 0x80;

    #[cfg(not(target_os = "linux"))]
    pub(super) fn peer_uid(stream: &UnixStream) -> Option<u32> {
        let mut uid: libc::uid_t = 0;
        let mut gid: libc::gid_t = 0;
        // SAFETY: getpeereid writes the IDs of the peer of a valid connected socket.
        let rc = unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) };
        (rc == 0).then_some(uid)
    }

    #[cfg(target_os = "linux")]
    pub(super) fn peer_uid(stream: &UnixStream) -> Option<u32> {
        let mut credentials = libc::ucred {
            pid: 0,
            uid: 0,
            gid: 0,
        };
        let mut length = std::mem::size_of::<libc::ucred>() as libc::socklen_t;
        // SAFETY: getsockopt writes at most `length` bytes of the credentials of the peer
        // of a valid connected socket.
        let rc = unsafe {
            libc::getsockopt(
                stream.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                (&mut credentials as *mut libc::ucred).cast(),
                &mut length,
            )
        };
        (rc == 0).then_some(credentials.uid)
    }

    pub(super) fn peek_closed(socket: &SocketHandle) -> bool {
        let mut byte = 0u8;
        // SAFETY: the descriptor is open for the life of `socket`, and the buffer is one
        // byte long.
        let got = unsafe {
            libc::recv(
                socket.as_raw_fd(),
                (&mut byte as *mut u8).cast(),
                1,
                libc::MSG_PEEK | libc::MSG_DONTWAIT,
            )
        };
        if got < 0 {
            let error = std::io::Error::last_os_error();
            return !matches!(
                error.kind(),
                std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted
            );
        }
        // 0: the other end closed it; more: an answer to no call.
        true
    }

    pub(super) fn keep_alive(stream: &TcpStream) {
        let set = |level: libc::c_int, name: libc::c_int, value: libc::c_int| {
            // SAFETY: the descriptor is open for the life of `stream`, and the value is a
            // `c_int` of the length given.
            unsafe {
                libc::setsockopt(
                    stream.as_raw_fd(),
                    level,
                    name,
                    (&value as *const libc::c_int).cast(),
                    std::mem::size_of::<libc::c_int>() as libc::socklen_t,
                )
            };
        };
        let secs = |d: Duration| d.as_secs() as libc::c_int;
        set(libc::SOL_SOCKET, libc::SO_KEEPALIVE, 1);
        #[cfg(target_os = "macos")]
        set(libc::IPPROTO_TCP, libc::TCP_KEEPALIVE, secs(KEEPALIVE_IDLE));
        #[cfg(not(target_os = "macos"))]
        set(libc::IPPROTO_TCP, libc::TCP_KEEPIDLE, secs(KEEPALIVE_IDLE));
        set(
            libc::IPPROTO_TCP,
            libc::TCP_KEEPINTVL,
            secs(KEEPALIVE_INTERVAL),
        );
        set(
            libc::IPPROTO_TCP,
            libc::TCP_KEEPCNT,
            KEEPALIVE_PROBES as libc::c_int,
        );
        #[cfg(target_os = "macos")]
        set(libc::IPPROTO_TCP, TCP_RXT_CONNDROPTIME, secs(UNACKED_DROP));
        #[cfg(target_os = "linux")]
        set(
            libc::IPPROTO_TCP,
            libc::TCP_USER_TIMEOUT,
            UNACKED_DROP.as_millis() as libc::c_int,
        );
    }
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::net::TcpStream;
    use std::os::windows::ffi::OsStrExt;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::{AsRawHandle, AsRawSocket};
    use std::path::Path;

    use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
    use windows::Win32::Networking::WinSock::{
        POLLRDNORM, SOCKET, WSAIoctl, WSAPOLLFD, WSAPoll, setsockopt,
    };
    use windows::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW,
    };
    use windows::Win32::Security::{
        ACL, DACL_SECURITY_INFORMATION, GetLengthSid, GetSecurityDescriptorDacl,
        GetTokenInformation, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
        PSECURITY_DESCRIPTOR, PSID, TOKEN_OWNER, TOKEN_QUERY, TOKEN_USER, TokenOwner, TokenUser,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::core::{PCWSTR, PWSTR};

    use super::{
        KEEPALIVE_IDLE, KEEPALIVE_INTERVAL, KEEPALIVE_PROBES, SocketHandle, UNACKED_DROP,
        UnixStream,
    };

    /// `SIO_AF_UNIX_GETPEERPID` of `afunix.h`: `_WSAIOR(IOC_VENDOR, 256)`.
    const SIO_AF_UNIX_GETPEERPID: u32 = 0x5800_0100;
    /// `IPPROTO_TCP` and `TCP_MAXRT` of the Windows SDK.
    const IPPROTO_TCP: i32 = 6;
    const TCP_MAXRT: i32 = 5;
    /// `READ_CONTROL`, and the flags that open a reparse point (the socket file) or a
    /// folder itself.
    const READ_CONTROL: u32 = 0x0002_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    /// The bytes of a SID.
    fn sid_bytes(sid: PSID) -> Option<Vec<u8>> {
        if sid.is_invalid() {
            return None;
        }
        // SAFETY: `sid` points to a valid SID, whose length GetLengthSid gives.
        let len = unsafe { GetLengthSid(sid) } as usize;
        // SAFETY: the SID has `len` bytes.
        Some(unsafe { std::slice::from_raw_parts(sid.0.cast::<u8>(), len) }.to_vec())
    }

    /// One part of the information of a token (`TokenUser`, `TokenOwner`). The buffer is of
    /// u64, so it keeps the alignment of the structures in it. A SID in the structure
    /// points into the same buffer: read it while the buffer lives.
    fn token_info(
        token: HANDLE,
        class: windows::Win32::Security::TOKEN_INFORMATION_CLASS,
    ) -> Option<Vec<u64>> {
        let mut len = 0u32;
        // SAFETY: a first call with no buffer gives the length; it fails by design.
        let _ = unsafe { GetTokenInformation(token, class, None, 0, &mut len) };
        if len == 0 {
            return None;
        }
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        // SAFETY: the buffer has at least `len` bytes.
        unsafe { GetTokenInformation(token, class, Some(buf.as_mut_ptr().cast()), len, &mut len) }
            .ok()?;
        Some(buf)
    }

    /// The user SID of a token.
    fn token_user(token: HANDLE) -> Option<Vec<u8>> {
        let info = token_info(token, TokenUser)?;
        // SAFETY: the buffer holds a TOKEN_USER, whose SID points into the buffer, which
        // lives until the end of this function.
        let user = unsafe { &*(info.as_ptr().cast::<TOKEN_USER>()) };
        sid_bytes(user.User.Sid)
    }

    /// The default owner SID of a token: the owner of the files that it makes.
    fn token_owner(token: HANDLE) -> Option<Vec<u8>> {
        let info = token_info(token, TokenOwner)?;
        // SAFETY: the buffer holds a TOKEN_OWNER, whose SID points into the buffer, which
        // lives until the end of this function.
        let owner = unsafe { &*(info.as_ptr().cast::<TOKEN_OWNER>()) };
        sid_bytes(owner.Owner)
    }

    /// The token of this process, for the time of `f`.
    fn with_own_token<T>(f: impl FnOnce(HANDLE) -> Option<T>) -> Option<T> {
        let mut token = HANDLE::default();
        // SAFETY: the pseudo handle of this process needs no close; the token is closed
        // below.
        unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) }.ok()?;
        let result = f(token);
        // SAFETY: `token` is an open handle that only this function holds.
        let _ = unsafe { CloseHandle(token) };
        result
    }

    pub(super) fn peer_is_this_user(stream: &UnixStream) -> bool {
        let mut pid = 0u32;
        let mut returned = 0u32;
        // SAFETY: the socket is open for the life of `stream`; the output is a u32.
        let rc = unsafe {
            WSAIoctl(
                SOCKET(stream.as_raw_socket() as usize),
                SIO_AF_UNIX_GETPEERPID,
                None,
                0,
                Some((&mut pid as *mut u32).cast::<c_void>()),
                4,
                &mut returned,
                None,
                None,
            )
        };
        if rc != 0 || pid == 0 {
            return false;
        }
        // SAFETY: OpenProcess has no preconditions; the handle is closed below.
        let Ok(process) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) })
        else {
            return false;
        };
        let mut token = HANDLE::default();
        // SAFETY: `process` is open; the token is closed below.
        let peer = unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut token) }
            .ok()
            .and_then(|()| {
                let user = token_user(token);
                // SAFETY: `token` is open and only this function holds it.
                let _ = unsafe { CloseHandle(token) };
                user
            });
        // SAFETY: `process` is open and only this function holds it.
        let _ = unsafe { CloseHandle(process) };
        peer.is_some() && peer == with_own_token(token_user)
    }

    /// The owner SID of a file or a folder, read on a handle of the item itself (not
    /// what a reparse point names).
    fn owner_of(path: &Path) -> Option<Vec<u8>> {
        let file = std::fs::OpenOptions::new()
            .access_mode(READ_CONTROL)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
            .ok()?;
        let mut owner = PSID::default();
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: the handle is open for the call; the descriptor is freed below, and
        // `owner` points into it.
        let rc = unsafe {
            GetSecurityInfo(
                HANDLE(file.as_raw_handle()),
                SE_FILE_OBJECT,
                OWNER_SECURITY_INFORMATION,
                Some(&mut owner),
                None,
                None,
                None,
                Some(&mut descriptor),
            )
        };
        let bytes = if rc.is_ok() { sid_bytes(owner) } else { None };
        // SAFETY: the descriptor came from GetSecurityInfo, and nothing else holds it.
        let _ = unsafe { LocalFree(Some(HLOCAL(descriptor.0))) };
        bytes
    }

    /// True if `path` is an AF_UNIX socket file: its reparse tag is `IO_REPARSE_TAG_AF_UNIX`.
    pub(super) fn is_socket_file(path: &Path) -> bool {
        use windows::Win32::Storage::FileSystem::{
            FILE_ATTRIBUTE_TAG_INFO, FileAttributeTagInfo, GetFileInformationByHandleEx,
        };
        const IO_REPARSE_TAG_AF_UNIX: u32 = 0x8000_0023;
        const FILE_READ_ATTRIBUTES: u32 = 0x80;
        let Ok(file) = std::fs::OpenOptions::new()
            .access_mode(FILE_READ_ATTRIBUTES)
            .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT | FILE_FLAG_BACKUP_SEMANTICS)
            .open(path)
        else {
            return false;
        };
        let mut info = FILE_ATTRIBUTE_TAG_INFO::default();
        // SAFETY: the handle is open for the call; the output is a FILE_ATTRIBUTE_TAG_INFO.
        let got = unsafe {
            GetFileInformationByHandleEx(
                HANDLE(file.as_raw_handle()),
                FileAttributeTagInfo,
                (&mut info as *mut FILE_ATTRIBUTE_TAG_INFO).cast(),
                size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
            )
        };
        got.is_ok() && info.ReparseTag == IO_REPARSE_TAG_AF_UNIX
    }

    /// True if this user owns `path`: its owner is the user SID of this process, or the
    /// default owner of the token (an administrator can own its files as the group of
    /// the administrators).
    pub(super) fn owned_by_this_user(path: &Path) -> bool {
        let Some(owner) = owner_of(path) else {
            return false;
        };
        with_own_token(|token| {
            let user = token_user(token);
            let default = token_owner(token);
            Some(Some(&owner) == user.as_ref() || Some(&owner) == default.as_ref())
        })
        .unwrap_or(false)
    }

    pub(super) fn prepare_private_folder(folder: &Path) -> Result<(), String> {
        // Not UI text: the errors of the socket folder, for developers.
        let error = |what: &str| format!("{}: {what}", folder.display());
        std::fs::create_dir_all(folder).map_err(|e| error(&e.to_string()))?;
        // Not UI text: an error of the check of the socket folder, for developers.
        let user = with_own_token(token_user).ok_or_else(|| error("no user SID"))?;
        let mut text = PWSTR::null();
        // SAFETY: `user` holds a valid SID; the string is freed below.
        unsafe { ConvertSidToStringSidW(PSID(user.as_ptr().cast_mut().cast()), &mut text) }
            .map_err(|e| error(&e.to_string()))?;
        // SAFETY: the call gave a NUL-terminated string.
        let sid = unsafe { text.to_string() }.unwrap_or_default();
        // SAFETY: the string came from ConvertSidToStringSidW.
        let _ = unsafe { LocalFree(Some(HLOCAL(text.0.cast()))) };
        // Full access for the user, inherited by the files and folders in it, and no
        // ACE of the parent folder.
        let sddl: Vec<u16> = format!("D:P(A;OICI;FA;;;{sid})")
            .encode_utf16()
            .chain(Some(0))
            .collect();
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: `sddl` ends with a NUL; the descriptor is freed below.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl.as_ptr()),
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
        }
        .map_err(|e| error(&e.to_string()))?;
        let mut present = false.into();
        let mut defaulted = false.into();
        let mut dacl: *mut ACL = std::ptr::null_mut();
        // SAFETY: the descriptor is valid; `dacl` points into it.
        let got = unsafe {
            GetSecurityDescriptorDacl(descriptor, &mut present, &mut dacl, &mut defaulted)
        };
        let wide: Vec<u16> = folder.as_os_str().encode_wide().chain(Some(0)).collect();
        let set = got.ok().map(|()| {
            // SAFETY: `wide` ends with a NUL, and `dacl` lives in the descriptor.
            unsafe {
                SetNamedSecurityInfoW(
                    PCWSTR(wide.as_ptr()),
                    SE_FILE_OBJECT,
                    DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION,
                    None,
                    None,
                    Some(dacl),
                    None,
                )
            }
        });
        // SAFETY: the descriptor came from the conversion, and nothing else holds it.
        let _ = unsafe { LocalFree(Some(HLOCAL(descriptor.0))) };
        match set {
            Some(rc) if rc.is_ok() => {}
            // Not UI text: the same error.
            Some(rc) => return Err(error(&format!("SetNamedSecurityInfoW: {}", rc.0))),
            // Not UI text: the same error.
            None => return Err(error("no ACL")),
        }
        if !owned_by_this_user(folder) {
            // Not UI text: the same error.
            return Err(error("another user owns the folder"));
        }
        Ok(())
    }

    pub(super) fn peek_closed(socket: &SocketHandle) -> bool {
        let mut fds = [WSAPOLLFD {
            fd: SOCKET(socket.as_raw_socket() as usize),
            events: POLLRDNORM,
            revents: Default::default(),
        }];
        // SAFETY: the socket is open for the life of `socket`; the timeout 0 does not wait.
        let ready = unsafe { WSAPoll(fds.as_mut_ptr(), 1, 0) };
        // 0: nothing to read, the connection is open. Else: the other end closed it, sent
        // an answer to no call, or the socket failed.
        ready != 0
    }

    pub(super) fn keep_alive(stream: &TcpStream) {
        let keepalive = socket2::TcpKeepalive::new()
            .with_time(KEEPALIVE_IDLE)
            .with_interval(KEEPALIVE_INTERVAL)
            .with_retries(KEEPALIVE_PROBES);
        let _ = socket2::SockRef::from(stream).set_tcp_keepalive(&keepalive);
        let seconds = u32::try_from(UNACKED_DROP.as_secs()).unwrap_or(u32::MAX);
        // SAFETY: the socket is open for the life of `stream`, and the value is a DWORD.
        let _ = unsafe {
            setsockopt(
                SOCKET(stream.as_raw_socket() as usize),
                IPPROTO_TCP,
                TCP_MAXRT,
                Some(&seconds.to_ne_bytes()),
            )
        };
    }
}

#[cfg(test)]
#[path = "local_tests.rs"]
mod tests;
