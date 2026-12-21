//! A virtual relative mouse through uinput, for the checks of the mouse look in a Linux VM.
//!
//! The VNC pointer of the VMs is an absolute device; a compositor of Wayland gives no relative
//! motion for it (the comment of `mouse` of `tools/readwyn-linux`). This mouse is a relative
//! device, like a real mouse. This file holds the parts that do not need Linux: the arguments and
//! the bytes that go to `/dev/uinput`. `main.rs` talks to the device.

/// The arguments: `DELAY STEPS DX DY [INTERVAL]`.
pub struct Args {
    /// Seconds to wait after the device shows, so that the compositor finds it.
    pub delay: f64,
    pub steps: i64,
    /// The counts of each move along x.
    pub dx: i32,
    /// The counts of each move along y.
    pub dy: i32,
    /// Seconds between two moves.
    pub interval: f64,
}

pub const USAGE: &str = "\
usage: sudo ryn-uinput-mouse DELAY STEPS DX DY [INTERVAL]

Creates a virtual relative mouse, waits DELAY seconds (the compositor must find the device:
3 s is enough in GNOME), sends STEPS moves of (DX, DY) counts, one each INTERVAL seconds
(default 0.01), and removes the device. It needs root.";

fn seconds(name: &str, value: &str) -> Result<f64, String> {
    match value.trim().parse::<f64>() {
        Ok(s) if s.is_finite() && s >= 0.0 => Ok(s),
        _ => Err(format!(
            "{name} is not a number of seconds: {value}\n\n{USAGE}"
        )),
    }
}

fn whole<T: std::str::FromStr>(name: &str, value: &str) -> Result<T, String> {
    value
        .trim()
        .parse()
        .map_err(|_| format!("{name} is not a whole number in range: {value}\n\n{USAGE}"))
}

/// Reads the arguments, without the name of the program.
pub fn parse_args(args: &[String]) -> Result<Args, String> {
    if args.len() < 4 {
        return Err(USAGE.to_string());
    }
    Ok(Args {
        delay: seconds("DELAY", &args[0])?,
        steps: whole("STEPS", &args[1])?,
        dx: whole("DX", &args[2])?,
        dy: whole("DY", &args[3])?,
        interval: match args.get(4) {
            Some(v) => seconds("INTERVAL", v)?,
            None => 0.01,
        },
    })
}

/// `_IOW(type, nr, size)` of Linux (`asm-generic/ioctl.h`).
pub const fn iow(kind: u8, nr: u8, size: u32) -> u32 {
    (1 << 30) | (size << 16) | ((kind as u32) << 8) | nr as u32
}

/// `_IO(type, nr)` of Linux.
pub const fn io(kind: u8, nr: u8) -> u32 {
    ((kind as u32) << 8) | nr as u32
}

// `linux/uinput.h`.
pub const UI_SET_EVBIT: u32 = iow(b'U', 100, 4);
pub const UI_SET_KEYBIT: u32 = iow(b'U', 101, 4);
pub const UI_SET_RELBIT: u32 = iow(b'U', 102, 4);
pub const UI_DEV_CREATE: u32 = io(b'U', 1);
pub const UI_DEV_DESTROY: u32 = io(b'U', 2);
// `linux/input-event-codes.h`.
pub const EV_SYN: u16 = 0;
pub const EV_KEY: u16 = 1;
pub const EV_REL: u16 = 2;
pub const BTN_LEFT: u16 = 0x110;
pub const REL_X: u16 = 0;
pub const REL_Y: u16 = 1;
const BUS_VIRTUAL: u16 = 3;
const NAME_SIZE: usize = 80;
const ABS_CNT: usize = 64;

/// A `struct uinput_user_dev`: the name, the input id, `ff_effects_max`, and the limits of the
/// absolute axes (none). Little-endian, as on the Linux targets of Readwyn.
pub fn user_dev(name: &str) -> Vec<u8> {
    let mut dev = vec![0u8; NAME_SIZE];
    let bytes = name.as_bytes();
    let n = bytes.len().min(NAME_SIZE - 1);
    dev[..n].copy_from_slice(&bytes[..n]);
    for v in [BUS_VIRTUAL, 0x1234, 0x5678, 1] {
        dev.extend_from_slice(&v.to_le_bytes());
    }
    dev.extend_from_slice(&0i32.to_le_bytes());
    dev.resize(dev.len() + 4 * ABS_CNT * 4, 0);
    dev
}

/// A `struct input_event` of a 64-bit target: a time of zero (the kernel sets it), the type,
/// the code, and the value.
pub fn event(kind: u16, code: u16, value: i32) -> [u8; 24] {
    let mut e = [0u8; 24];
    e[16..18].copy_from_slice(&kind.to_le_bytes());
    e[18..20].copy_from_slice(&code.to_le_bytes());
    e[20..24].copy_from_slice(&value.to_le_bytes());
    e
}

/// Lines as Python prints a list of strings: `['a', "it's"]`.
pub fn py_list(lines: &[String]) -> String {
    let items: Vec<String> = lines
        .iter()
        .map(|s| {
            let quote = if s.contains('\'') && !s.contains('"') {
                '"'
            } else {
                '\''
            };
            let mut out = String::from(quote);
            for c in s.chars() {
                match c {
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    c if c == quote => {
                        out.push('\\');
                        out.push(c);
                    }
                    c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                        out.push_str(&format!("\\x{:02x}", c as u32))
                    }
                    c => out.push(c),
                }
            }
            out.push(quote);
            out
        })
        .collect();
    format!("[{}]", items.join(", "))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
