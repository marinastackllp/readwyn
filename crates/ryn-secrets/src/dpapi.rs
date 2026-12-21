//! The Data Protection API of Windows: `CryptProtectData` and `CryptUnprotectData` with
//! the scope of the user. Only the same user on the same computer can read a protected
//! value. `docs/storage.md`, "Requirements", gives the folder `secrets\` of the values.

use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};

fn blob(data: &[u8]) -> Result<CRYPT_INTEGER_BLOB, String> {
    Ok(CRYPT_INTEGER_BLOB {
        // Not UI text: an error for developers.
        cbData: u32::try_from(data.len()).map_err(|_| "a secret is too large".to_string())?,
        pbData: data.as_ptr().cast_mut(),
    })
}

/// Copies the output of a DPAPI call and frees it.
fn take(out: CRYPT_INTEGER_BLOB) -> Vec<u8> {
    if out.pbData.is_null() {
        return Vec::new();
    }
    // SAFETY: DPAPI gives `cbData` bytes at `pbData`, allocated with `LocalAlloc`.
    let bytes = unsafe { std::slice::from_raw_parts(out.pbData, out.cbData as usize) }.to_vec();
    // SAFETY: the buffer came from `LocalAlloc` of DPAPI, and nothing else holds it.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(out.pbData.cast())));
    }
    bytes
}

/// Protects `data` for the user of the process.
pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    let input = blob(data)?;
    let mut out = CRYPT_INTEGER_BLOB::default();
    // SAFETY: `input` points into `data`, which outlives the call; `out` is written by
    // the call.
    unsafe {
        CryptProtectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    }
    // Not UI text: an error for developers.
    .map_err(|e| format!("CryptProtectData: {e}"))?;
    Ok(take(out))
}

/// Reads a value that `protect` wrote for the user of the process.
pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    let input = blob(data)?;
    let mut out = CRYPT_INTEGER_BLOB::default();
    // SAFETY: as in `protect`.
    unsafe {
        CryptUnprotectData(
            &input,
            None,
            None,
            None,
            None,
            CRYPTPROTECT_UI_FORBIDDEN,
            &mut out,
        )
    }
    // Not UI text: an error for developers.
    .map_err(|e| format!("CryptUnprotectData: {e}"))?;
    Ok(take(out))
}
