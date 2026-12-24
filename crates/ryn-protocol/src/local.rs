use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

#[cfg(unix)]
pub use std::os::unix::net::{UnixListener, UnixStream};
#[cfg(windows)]
pub use uds_windows::{UnixListener, UnixStream};

#[cfg(unix)]
pub type SocketHandle = std::os::fd::OwnedFd;
#[cfg(windows)]
pub type SocketHandle = std::os::windows::io::OwnedSocket;

pub const KEEPALIVE_IDLE: Duration = Duration::from_secs(5);
pub const KEEPALIVE_INTERVAL: Duration = Duration::from_secs(2);
pub const KEEPALIVE_PROBES: u32 = 3;
/// On Linux, `TCP_USER_TIMEOUT` also replaces `KEEPALIVE_PROBES`.
pub const UNACKED_DROP: Duration = Duration::from_secs(15);

/// The listener must be non-blocking: a connection can go between `wait` and `next`.
pub trait Listener {
    type Stream;

    fn wait(&self, limit: Duration) -> std::io::Result<()>;

    fn next(&self) -> std::io::Result<Self::Stream>;
}

macro_rules! listener {
    ($listener:ty, $stream:ty) => {
        impl Listener for $listener {
            type Stream = $stream;

            fn wait(&self, limit: Duration) -> std::io::Result<()> {
                #[cfg(unix)]
                {
                    unix::wait_readable(self, limit)
                }
                #[cfg(windows)]
                {
                    win::wait_readable(self, limit)
                }
            }

            fn next(&self) -> std::io::Result<$stream> {
                let (stream, _) = self.accept()?;
                // On macOS and Windows, the connection takes the mode of its listener.
                stream.set_nonblocking(false)?;
                Ok(stream)
            }
        }
    };
}

listener!(TcpListener, TcpStream);
listener!(UnixListener, UnixStream);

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

pub fn tcp_handle(stream: TcpStream) -> SocketHandle {
    stream.into()
}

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

/// On Unix, `TimedOut` is a connection that the system dropped.
pub fn is_read_timeout(error: &std::io::Error) -> bool {
    let kind = error.kind();
    kind == std::io::ErrorKind::WouldBlock
        || (cfg!(windows) && kind == std::io::ErrorKind::TimedOut)
}

/// Also true if the other end sent data: an answer to no call.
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

/// A slow call is not cut: the system of the other side answers the probes while the call runs.
pub fn keep_alive(stream: &TcpStream) {
    #[cfg(unix)]
    unix::keep_alive(stream);
    #[cfg(windows)]
    win::keep_alive(stream);
}

#[cfg(windows)]
pub fn prepare_private_folder(folder: &Path) -> Result<(), String> {
    win::prepare_private_folder(folder)
}

/// S-1-5-32-544. Windows gives it as the owner of the files of an elevated program. The token of the
/// same user without elevation still lists it, for denials only.
#[cfg(any(windows, test))]
const ADMINISTRATORS: [u8; 16] = [1, 2, 0, 0, 0, 0, 0, 5, 32, 0, 0, 0, 32, 2, 0, 0];

#[cfg(any(windows, test))]
struct TokenSids {
    user: Option<Vec<u8>>,
    default_owner: Option<Vec<u8>>,
    groups: Vec<Vec<u8>>,
}

#[cfg(any(windows, test))]
impl TokenSids {
    fn owns(&self, owner: &[u8]) -> bool {
        self.user.as_deref() == Some(owner)
            || self.default_owner.as_deref() == Some(owner)
            || (owner == ADMINISTRATORS && self.groups.iter().any(|group| group == owner))
    }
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
        true
    }

    pub(super) fn wait_readable(socket: &impl AsRawFd, limit: Duration) -> std::io::Result<()> {
        let mut entry = libc::pollfd {
            fd: socket.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let limit = libc::c_int::try_from(limit.as_millis()).unwrap_or(libc::c_int::MAX);
        // SAFETY: the descriptor is open for the life of `socket`, and `entry` is one entry.
        if unsafe { libc::poll(&mut entry, 1, limit) } < 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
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
    use std::time::Duration;

    use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
    use windows::Win32::Networking::WinSock::{
        POLLRDNORM, SOCKET, WSAGetLastError, WSAIoctl, WSAPOLLFD, WSAPoll, setsockopt,
    };
    use windows::Win32::Security::Authorization::{
        ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
        GetSecurityInfo, SDDL_REVISION_1, SE_FILE_OBJECT, SetNamedSecurityInfoW,
    };
    use windows::Win32::Security::{
        ACL, DACL_SECURITY_INFORMATION, GetLengthSid, GetSecurityDescriptorDacl,
        GetTokenInformation, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
        PSECURITY_DESCRIPTOR, PSID, SID_AND_ATTRIBUTES, TOKEN_GROUPS, TOKEN_OWNER, TOKEN_QUERY,
        TOKEN_USER, TokenGroups, TokenOwner, TokenUser,
    };
    use windows::Win32::System::Threading::{
        GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows::core::{PCWSTR, PWSTR};

    use super::{
        KEEPALIVE_IDLE, KEEPALIVE_INTERVAL, KEEPALIVE_PROBES, SocketHandle, TokenSids,
        UNACKED_DROP, UnixStream,
    };

    const SIO_AF_UNIX_GETPEERPID: u32 = 0x5800_0100;
    const IPPROTO_TCP: i32 = 6;
    const TCP_MAXRT: i32 = 5;
    const READ_CONTROL: u32 = 0x0002_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

    fn sid_bytes(sid: PSID) -> Option<Vec<u8>> {
        if sid.is_invalid() {
            return None;
        }
        // SAFETY: `sid` points to a valid SID, whose length GetLengthSid gives.
        let len = unsafe { GetLengthSid(sid) } as usize;
        // SAFETY: the SID has `len` bytes.
        Some(unsafe { std::slice::from_raw_parts(sid.0.cast::<u8>(), len) }.to_vec())
    }

    /// The buffer is of u64 for the alignment of the structures. A SID in them points into the same
    /// buffer.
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

    fn token_user(token: HANDLE) -> Option<Vec<u8>> {
        let info = token_info(token, TokenUser)?;
        // SAFETY: the buffer holds a TOKEN_USER, whose SID points into the buffer, which
        // lives until the end of this function.
        let user = unsafe { &*(info.as_ptr().cast::<TOKEN_USER>()) };
        sid_bytes(user.User.Sid)
    }

    fn token_owner(token: HANDLE) -> Option<Vec<u8>> {
        let info = token_info(token, TokenOwner)?;
        // SAFETY: the buffer holds a TOKEN_OWNER, whose SID points into the buffer, which
        // lives until the end of this function.
        let owner = unsafe { &*(info.as_ptr().cast::<TOKEN_OWNER>()) };
        sid_bytes(owner.Owner)
    }

    fn token_groups(token: HANDLE) -> Option<Vec<Vec<u8>>> {
        let info = token_info(token, TokenGroups)?;
        let list = info.as_ptr().cast::<TOKEN_GROUPS>();
        // SAFETY: the buffer holds a TOKEN_GROUPS with an array of `GroupCount` entries at `Groups`.
        // Their SIDs point into the buffer, which lives until the end of this function.
        let groups = unsafe {
            std::slice::from_raw_parts(
                std::ptr::addr_of!((*list).Groups).cast::<SID_AND_ATTRIBUTES>(),
                (*list).GroupCount as usize,
            )
        };
        groups.iter().map(|group| sid_bytes(group.Sid)).collect()
    }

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

    pub(super) fn owned_by_this_user(path: &Path) -> bool {
        let Some(owner) = owner_of(path) else {
            return false;
        };
        with_own_token(|token| {
            let sids = TokenSids {
                user: token_user(token),
                default_owner: token_owner(token),
                groups: token_groups(token).unwrap_or_default(),
            };
            Some(sids.owns(&owner))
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
        ready != 0
    }

    pub(super) fn wait_readable(socket: &impl AsRawSocket, limit: Duration) -> std::io::Result<()> {
        let mut fds = [WSAPOLLFD {
            fd: SOCKET(socket.as_raw_socket() as usize),
            events: POLLRDNORM,
            revents: Default::default(),
        }];
        let limit = i32::try_from(limit.as_millis()).unwrap_or(i32::MAX);
        // SAFETY: the socket is open for the life of `socket`, and `fds` has one entry.
        if unsafe { WSAPoll(fds.as_mut_ptr(), 1, limit) } < 0 {
            // SAFETY: WSAGetLastError has no preconditions.
            let error = unsafe { WSAGetLastError() };
            return Err(std::io::Error::from_raw_os_error(error.0));
        }
        Ok(())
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
