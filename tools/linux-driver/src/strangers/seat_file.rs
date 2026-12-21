//! The seat file of a stranger, `.strangers/seats/<CODE>.json` (docs/platforms/vm-linux.md, "The
//! strangers"): the kind of the seat, its VM, the Incus remote of the VM, the folder of the
//! record, and for a Linux seat the holder of its lease. `strangers seat` writes a Linux
//! seat, `tools/readwyn-windows strangers seat` a Windows seat, and `start` of the MCP
//! server, `strangers agent`, and `strangers free` read it.
//!
//! ```json
//! {"kind": "windows", "vm": "readwyn-win-1", "remote": "<remote>", "out": "/…/record"}
//! {"kind": "linux", "vm": "readwyn-stranger-2", "remote": "<remote>", "out": "/…/record", "holder": "seat-1"}
//! ```
//!
//! A file without `kind` is a Linux seat: the seats before the Windows seats had none. A
//! file without `remote` takes the remote of the strangers (`remote_of`). A file without
//! `holder` holds no lease of the pool `readwyn-strangers`: a Windows seat, or a seat
//! before the pool.

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::incus::Result;

/// The system of the VM of a seat, which decides how an action reaches its screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// `xdotool` in the X11 session of a Linux VM.
    Linux,
    /// `ryn-win-session do` in the desktop session of a Windows VM of the pool.
    Windows,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Linux => "linux",
            Kind::Windows => "windows",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeatFile {
    pub kind: Kind,
    pub vm: String,
    pub remote: Option<String>,
    pub out: PathBuf,
    /// The holder of the lease of a Linux seat: a folder of `.strangers/holders/`.
    pub holder: Option<String>,
    pub freed: bool,
}

impl SeatFile {
    /// The JSON of the file.
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "kind": self.kind.name(),
            "vm": self.vm,
            "out": self.out,
        });
        if let Some(remote) = &self.remote {
            value["remote"] = json!(remote);
        }
        if let Some(holder) = &self.holder {
            value["holder"] = json!(holder);
        }
        if self.freed {
            value["freed"] = json!(true);
        }
        value
    }
}

/// The seat of the bytes of a seat file.
pub fn parse(bytes: &[u8]) -> Result<SeatFile> {
    let value: Value =
        serde_json::from_slice(bytes).map_err(|e| format!("the seat file is not JSON: {e}"))?;
    let kind = match value.get("kind") {
        None => Kind::Linux,
        Some(Value::String(name)) if name == "linux" => Kind::Linux,
        Some(Value::String(name)) if name == "windows" => Kind::Windows,
        Some(other) => return Err(format!("`{other}` is not a kind of seat")),
    };
    let text = |name: &str| {
        value[name]
            .as_str()
            .filter(|t| !t.is_empty())
            .map(str::to_owned)
    };
    Ok(SeatFile {
        kind,
        vm: text("vm").ok_or("the seat file names no VM")?,
        remote: text("remote"),
        out: PathBuf::from(text("out").ok_or("the seat file names no record")?),
        holder: text("holder"),
        freed: value["freed"].as_bool().unwrap_or(false),
    })
}

#[cfg(test)]
#[path = "seat_file_tests.rs"]
mod tests;
