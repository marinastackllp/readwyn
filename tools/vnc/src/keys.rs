//! Key names and characters as X11 keysyms (RFC 6143, 7.5.4; the keysyms of the X11
//! file `keysymdef.h`).
//!
//! A key is one keysym with the modifiers that the client holds down around it. The
//! tart VNC server (the Virtualization framework of macOS) presses the key of the US
//! layout that has the keysym. It does not add Shift by itself: an uppercase letter or
//! a character of the Shift level needs Shift_L down. This module adds it.

/// A key press: the modifiers go down in order, the key goes down and up, and the
/// modifiers come up in reverse order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub modifiers: Vec<u32>,
    pub keysym: u32,
}

pub const SHIFT: u32 = 0xffe1; // Shift_L
pub const CONTROL: u32 = 0xffe3; // Control_L
pub const META: u32 = 0xffe7; // Meta_L
pub const ALT: u32 = 0xffe9; // Alt_L
pub const SUPER: u32 = 0xffeb; // Super_L

/// The keysym that the tart VNC server maps to the Command key of the guest (the Super
/// key of a Linux guest).
pub const COMMAND: u32 = ALT;
/// The keysym that the tart VNC server maps to the Option key of the guest (the Alt key
/// of a Linux guest).
pub const OPTION: u32 = META;

/// The modifier names of a key name such as `cmd-shift-z`.
fn modifier(name: &str) -> Option<u32> {
    match name {
        "shift" => Some(SHIFT),
        "ctrl" | "control" => Some(CONTROL),
        "cmd" | "command" | "super" => Some(COMMAND),
        "option" | "opt" | "alt" => Some(OPTION),
        _ => None,
    }
}

fn named(name: &str) -> Option<Stroke> {
    let keysym = match name {
        "enter" | "return" => 0xff0d,
        "esc" | "escape" => 0xff1b,
        "tab" => 0xff09,
        "bsp" | "backspace" => 0xff08,
        "del" | "delete" => 0xffff,
        "space" => 0x20,
        "left" => 0xff51,
        "up" => 0xff52,
        "right" => 0xff53,
        "down" => 0xff54,
        "home" => 0xff50,
        "end" => 0xff57,
        "pgup" | "pageup" => 0xff55,
        "pgdn" | "pagedown" => 0xff56,
        "insert" => 0xff63,
        "slash" | "fslash" => 0x2f,
        "bslash" | "backslash" => 0x5c,
        "comma" => 0x2c,
        "period" | "dot" => 0x2e,
        "minus" => 0x2d,
        "equal" => 0x3d,
        "semicolon" => 0x3b,
        "quote" => 0x27,
        "backquote" => 0x60,
        _ => {
            if let Some(keysym) = modifier(name) {
                keysym
            } else if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u32>().ok())
                && (1..=24).contains(&n)
            {
                // F1 is 0xffbe; F2 to F24 follow it.
                0xffbe + n - 1
            } else {
                u32::from_str_radix(name.strip_prefix("0x")?, 16).ok()?
            }
        }
    };
    Some(Stroke {
        modifiers: Vec::new(),
        keysym,
    })
}

/// The characters of the Shift level of the US layout, apart from the uppercase letters.
const SHIFTED: &str = "~!@#$%^&*()_+{}|:\"<>?";

pub fn character(c: char) -> Stroke {
    let keysym = match c {
        '\n' => 0xff0d,
        '\t' => 0xff09,
        // Latin-1 has keysyms equal to its code points; every other character has the
        // Unicode keysym 0x01000000 + its code point.
        ' '..='~' | '\u{a0}'..='\u{ff}' => c as u32,
        _ => 0x0100_0000 + c as u32,
    };
    let shift = c.is_ascii_uppercase() || SHIFTED.contains(c);
    Stroke {
        modifiers: if shift { vec![SHIFT] } else { Vec::new() },
        keysym,
    }
}

/// The stroke of a key name: a single character, a name such as `enter` or `f5`, a
/// keysym in hex such as `0xff50`, each with modifier prefixes such as `cmd-` or
/// `ctrl-shift-`.
pub fn parse(name: &str) -> Result<Stroke, String> {
    let mut modifiers = Vec::new();
    let mut rest = name;
    // A prefix is a modifier name and "-", and something must follow it: `cmd--` is
    // Command and "-", and `shift` alone is the Shift key.
    while let Some((head, tail)) = rest.split_once('-')
        && !tail.is_empty()
        && let Some(keysym) = modifier(head)
    {
        modifiers.push(keysym);
        rest = tail;
    }
    let mut chars = rest.chars();
    let key = match (chars.next(), chars.next()) {
        (Some(c), None) => character(c),
        _ => named(rest).ok_or_else(|| format!("unknown key: {name}"))?,
    };
    for keysym in key.modifiers {
        if !modifiers.contains(&keysym) {
            modifiers.push(keysym);
        }
    }
    Ok(Stroke {
        modifiers,
        keysym: key.keysym,
    })
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
