#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VolumeSpace {
    pub free: u64,
    pub total: u64,
}

#[cfg(unix)]
// The fields of `statvfs` are `u32` or `u64`, by system: `u64::from` takes both.
#[allow(clippy::useless_conversion)]
pub fn space(path: &std::path::Path) -> std::io::Result<VolumeSpace> {
    use std::os::unix::ffi::OsStrExt;
    let path = path
        .ancestors()
        .find(|folder| folder.exists())
        .unwrap_or(path);
    let path = std::ffi::CString::new(path.as_os_str().as_bytes())
        .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))?;
    // SAFETY: statvfs fills the struct for a NUL-terminated path; all-zero bytes are a
    // valid value of the plain C struct.
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: `path` is NUL-terminated and `stat` is a valid struct to write.
    if unsafe { libc::statvfs(path.as_ptr(), &mut stat) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    let block = u64::from(stat.f_frsize);
    Ok(VolumeSpace {
        free: u64::from(stat.f_bavail).saturating_mul(block),
        total: u64::from(stat.f_blocks).saturating_mul(block),
    })
}
