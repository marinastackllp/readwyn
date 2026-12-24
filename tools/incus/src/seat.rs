use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::Result;

pub fn claim_file(seats: &Path, code: &str) -> PathBuf {
    seats.join(format!("{code}.claimed"))
}

pub fn write_new(seats: &Path, code: &str, seat: &Value) -> Result<()> {
    let failed = |path: &Path, e: std::io::Error| format!("{}: {e}", path.display());
    std::fs::create_dir_all(seats).map_err(|e| failed(seats, e))?;
    let claim = claim_file(seats, code);
    match std::fs::remove_file(&claim) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(failed(&claim, e)),
        _ => {}
    }
    let file = seats.join(format!("{code}.json"));
    std::fs::write(&file, format!("{seat}\n")).map_err(|e| failed(&file, e))
}
