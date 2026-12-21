//! Readwyn: the motion of a locked pointer on X11 (see `Window::lock_pointer`).
//!
//! X11 has no pointer lock. The lock hides the cursor, grabs the pointer in the window,
//! and reads the two kinds of pointer devices differently:
//!
//! - A relative device (a mouse, a touchpad) moves the view by its raw motion of
//!   XInput 2 (`XI_RawMotion`): the movement of the device without the acceleration of
//!   the X server. After each motion event of the device, the cursor goes back to the
//!   middle of the window (a warp), so that it never stops at an edge of the window.
//! - An absolute device (a tablet, a touch screen, the pointer of a VM or of VNC) moves
//!   the view by the difference of two positions of the device. Its raw motion is a
//!   position, not a movement. A warp would break the difference, so the cursor stays
//!   where the device puts it, inside the window.
//!
//! The motion event that a warp causes lands on the middle and counts for nothing.
//!
//! The X server of Ubuntu 24.04 (Xorg in GNOME) sent each raw motion twice while the
//! pointer was locked: two events with the same sequence number, time, device, and
//! values. The second of two such events counts for nothing.
//!
//! This module has no X11 types, so that the tests also run on macOS.
//!
//! [`RawMouse`] holds the same rules for the raw input of the mouse on Windows
//! (`WM_INPUT`): a relative device moves the view by its raw motion, and an absolute
//! device by the difference of two of its positions. It has no Windows types.

use std::collections::{HashMap, HashSet};

/// The distance in device pixels from the middle under which the cursor counts as at
/// the middle.
const AT_MIDDLE: f64 = 1.0;

/// What the X11 client does with one motion event of the locked pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Motion {
    /// The movement for the callback, in logical pixels.
    pub delta: Option<(f64, f64)>,
    /// True if the cursor must go back to the middle of the window.
    pub warp: bool,
}

/// The state of a locked pointer on X11.
#[derive(Debug, Default)]
pub(crate) struct Look {
    /// The slave pointer devices whose x valuator is absolute.
    absolute: HashSet<u16>,
    /// The last position of each absolute device, in device pixels of the window.
    last: HashMap<u16, (f64, f64)>,
    /// True from a warp until the motion event of the warp.
    warp_pending: bool,
    /// The last raw motion: its sequence number, time, device, mask, and values.
    last_raw: Option<(u16, u32, u16, Vec<u32>, Vec<f64>)>,
}

impl Look {
    /// The lock of the pointer, with the devices whose x valuator is absolute. Every
    /// other device counts as relative, also a device that comes after the lock.
    pub fn new(absolute: impl IntoIterator<Item = u16>) -> Self {
        Look {
            absolute: absolute.into_iter().collect(),
            last: HashMap::new(),
            warp_pending: false,
            last_raw: None,
        }
    }

    /// The client sent a warp of the cursor to the middle of the window.
    pub fn warped(&mut self) {
        self.warp_pending = true;
    }

    /// The raw motion of the device `source`, from the event with the sequence number
    /// `sequence` and the time `time`: `values` are the raw values of the valuators of
    /// `mask`, in the order of the bits. Returns the movement in logical pixels, or
    /// `None` for an absolute device, for no movement, and for a copy of the last event.
    pub fn raw(
        &mut self,
        sequence: u16,
        time: u32,
        source: u16,
        mask: &[u32],
        values: &[f64],
        scale: f64,
    ) -> Option<(f64, f64)> {
        let event = (sequence, time, source, mask.to_vec(), values.to_vec());
        if self.last_raw.as_ref() == Some(&event) {
            return None;
        }
        self.last_raw = Some(event);
        if self.absolute.contains(&source) {
            return None;
        }
        let (dx, dy) = axes(mask, values);
        (dx != 0.0 || dy != 0.0).then(|| (dx / scale, dy / scale))
    }

    /// A motion event of the device `source` at `position`, in device pixels of the
    /// window. `middle` is the point of the warp, in device pixels of the window.
    pub fn motion(
        &mut self,
        source: u16,
        position: (f64, f64),
        middle: (f64, f64),
        scale: f64,
    ) -> Motion {
        let at_middle = (position.0 - middle.0).abs() <= AT_MIDDLE
            && (position.1 - middle.1).abs() <= AT_MIDDLE;
        if self.warp_pending && at_middle {
            self.warp_pending = false;
            return Motion {
                delta: None,
                warp: false,
            };
        }
        if !self.absolute.contains(&source) {
            // The raw motion carries the movement of a relative device.
            return Motion {
                delta: None,
                warp: !at_middle,
            };
        }
        let delta = self
            .last
            .insert(source, position)
            .map(|last| ((position.0 - last.0) / scale, (position.1 - last.1) / scale))
            .filter(|&(dx, dy)| dx != 0.0 || dy != 0.0);
        Motion { delta, warp: false }
    }
}

/// The values of the valuators 0 (x) and 1 (y) of a raw event: `values` holds one value
/// for each bit of `mask`, in the order of the bits. A valuator that is not in the mask
/// is 0.
pub(crate) fn axes(mask: &[u32], values: &[f64]) -> (f64, f64) {
    let mut out = [0.0; 2];
    let mut index = 0;
    for (word, bits) in mask.iter().enumerate() {
        for bit in 0..32 {
            if bits & (1 << bit) == 0 {
                continue;
            }
            let number = word * 32 + bit;
            if number < 2 {
                out[number] = values.get(index).copied().unwrap_or(0.0);
            } else {
                return (out[0], out[1]);
            }
            index += 1;
        }
    }
    (out[0], out[1])
}

/// The flag of `RAWMOUSE::usFlags` on Windows for a report that gives a position, not a
/// movement (`MOUSE_MOVE_ABSOLUTE`).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) const RAW_MOUSE_ABSOLUTE: u16 = 0x01;

/// The flag of `RAWMOUSE::usFlags` on Windows for an absolute report whose position
/// spans the virtual desktop, not the primary monitor (`MOUSE_VIRTUAL_DESKTOP`).
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub(crate) const RAW_MOUSE_VIRTUAL_DESKTOP: u16 = 0x02;

/// The coordinate of an absolute report on Windows at the far edge of the screen: 0 to
/// 65535 span the screen.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
const RAW_MOUSE_SPAN: f64 = 65535.0;

/// The state of a locked pointer on Windows, from the raw input of the mouse.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
#[derive(Debug, Default)]
pub(crate) struct RawMouse {
    /// The last position of each absolute device, in device pixels of the screen.
    last: HashMap<isize, (f64, f64)>,
}

#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
impl RawMouse {
    /// One raw report of the device `device`: `flags` is `usFlags`, and `x` and `y` are
    /// `lLastX` and `lLastY` of `RAWMOUSE`. `span` gives the size in device pixels of the
    /// area of an absolute report: of the virtual desktop if its argument is true, else of
    /// the primary monitor. Returns the movement in logical pixels, and `warp` true for a
    /// relative device: its cursor goes back to the middle of the window.
    ///
    /// A relative device moves by its raw motion, without the acceleration of Windows. An
    /// absolute device moves by the difference of two of its positions; its first report
    /// only starts the difference, and its cursor is not warped.
    pub fn report(
        &mut self,
        device: isize,
        flags: u16,
        x: i32,
        y: i32,
        span: impl FnOnce(bool) -> (f64, f64),
        scale: f64,
    ) -> Motion {
        if flags & RAW_MOUSE_ABSOLUTE == 0 {
            let delta = (x != 0 || y != 0).then(|| (f64::from(x) / scale, f64::from(y) / scale));
            return Motion { delta, warp: true };
        }
        let (width, height) = span(flags & RAW_MOUSE_VIRTUAL_DESKTOP != 0);
        let position = (
            f64::from(x) / RAW_MOUSE_SPAN * width,
            f64::from(y) / RAW_MOUSE_SPAN * height,
        );
        let delta = self
            .last
            .insert(device, position)
            .map(|last| ((position.0 - last.0) / scale, (position.1 - last.1) / scale))
            .filter(|&(dx, dy)| dx != 0.0 || dy != 0.0);
        Motion { delta, warp: false }
    }
}

/// The value of a fixed-point number of XInput 2 with 16 bits of fraction (`FP1616`).
pub(crate) fn fp1616(value: i32) -> f64 {
    f64::from(value) / 65536.0
}

/// The value of a fixed-point number of XInput 2 with 32 bits of fraction (`FP3232`).
pub(crate) fn fp3232(integral: i32, frac: u32) -> f64 {
    f64::from(integral) + f64::from(frac) / 4_294_967_296.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIDDLE: (f64, f64) = (800.0, 600.0);

    #[test]
    fn axes_follow_the_bits_of_the_mask() {
        assert_eq!(axes(&[0b11], &[3.0, -2.0]), (3.0, -2.0));
        // Only y moved.
        assert_eq!(axes(&[0b10], &[-2.0]), (0.0, -2.0));
        // A wheel valuator (3) after x.
        assert_eq!(axes(&[0b1001], &[4.0, 120.0]), (4.0, 0.0));
        assert_eq!(axes(&[], &[]), (0.0, 0.0));
        // Too few values: the missing ones count for nothing.
        assert_eq!(axes(&[0b11], &[5.0]), (5.0, 0.0));
    }

    #[test]
    fn fixed_point_numbers() {
        assert_eq!(fp1616(65536 * 3 + 32768), 3.5);
        assert_eq!(fp1616(-65536), -1.0);
        assert_eq!(fp3232(2, 1 << 31), 2.5);
        assert_eq!(fp3232(-3, 0), -3.0);
        // -0.25 is -1 and three quarters.
        assert_eq!(fp3232(-1, 3 << 30), -0.25);
    }

    #[test]
    fn a_relative_device_moves_by_its_raw_motion_in_logical_pixels() {
        let mut look = Look::new([12]);
        assert_eq!(
            look.raw(1, 100, 10, &[0b11], &[6.0, -4.0], 2.0),
            Some((3.0, -2.0))
        );
        assert_eq!(look.raw(2, 101, 10, &[0b11], &[0.0, 0.0], 1.0), None);
        // The raw values of an absolute device are positions.
        assert_eq!(look.raw(3, 102, 12, &[0b11], &[16000.0, 9000.0], 1.0), None);
    }

    #[test]
    fn a_copy_of_a_raw_motion_counts_for_nothing() {
        let mut look = Look::new([]);
        assert_eq!(
            look.raw(7, 500, 10, &[0b11], &[10.0, 0.0], 1.0),
            Some((10.0, 0.0))
        );
        assert_eq!(look.raw(7, 500, 10, &[0b11], &[10.0, 0.0], 1.0), None);
        // The same movement in a later event counts.
        assert_eq!(
            look.raw(8, 520, 10, &[0b11], &[10.0, 0.0], 1.0),
            Some((10.0, 0.0))
        );
        assert_eq!(look.raw(8, 520, 10, &[0b11], &[10.0, 0.0], 1.0), None);
    }

    #[test]
    fn a_relative_device_warps_back_to_the_middle() {
        let mut look = Look::new([12]);
        let motion = look.motion(10, (812.0, 597.0), MIDDLE, 1.0);
        assert_eq!(
            motion,
            Motion {
                delta: None,
                warp: true
            }
        );
        look.warped();
        // The event of the warp counts for nothing and needs no warp.
        let motion = look.motion(2, MIDDLE, MIDDLE, 1.0);
        assert_eq!(
            motion,
            Motion {
                delta: None,
                warp: false
            }
        );
        // At the middle, no warp.
        assert!(!look.motion(10, (800.5, 600.0), MIDDLE, 1.0).warp);
    }

    #[test]
    fn an_absolute_device_moves_by_the_difference_of_its_positions() {
        let mut look = Look::new([12]);
        // The first position only starts the difference.
        assert_eq!(look.motion(12, (700.0, 600.0), MIDDLE, 1.0).delta, None);
        let motion = look.motion(12, (730.0, 590.0), MIDDLE, 2.0);
        assert_eq!(
            motion,
            Motion {
                delta: Some((15.0, -5.0)),
                warp: false
            }
        );
        // The same position again is no movement.
        assert_eq!(look.motion(12, (730.0, 590.0), MIDDLE, 1.0).delta, None);
    }

    fn close(a: Option<(f64, f64)>, b: (f64, f64)) -> bool {
        a.is_some_and(|a| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9)
    }

    #[test]
    fn a_relative_raw_mouse_moves_by_its_raw_motion_and_warps() {
        let mut mouse = RawMouse::default();
        let span = |_: bool| -> (f64, f64) { unreachable!("a relative report has no span") };
        assert_eq!(
            mouse.report(7, 0, 6, -4, span, 2.0),
            Motion {
                delta: Some((3.0, -2.0)),
                warp: true
            }
        );
        // A report of the buttons alone moves nothing; the cursor still goes back.
        assert_eq!(
            mouse.report(7, 0, 0, 0, span, 1.0),
            Motion {
                delta: None,
                warp: true
            }
        );
    }

    #[test]
    fn an_absolute_raw_mouse_moves_by_the_difference_of_its_positions() {
        let mut mouse = RawMouse::default();
        let primary = |virtual_desktop: bool| {
            assert!(!virtual_desktop);
            (1310.7, 655.35)
        };
        // The first position only starts the difference.
        let first = mouse.report(3, RAW_MOUSE_ABSOLUTE, 50000, 30000, primary, 1.0);
        assert_eq!(
            first,
            Motion {
                delta: None,
                warp: false
            }
        );
        // 1000 units are 20 device pixels across and 10 down; the scale halves them.
        let motion = mouse.report(3, RAW_MOUSE_ABSOLUTE, 51000, 29000, primary, 2.0);
        assert!(!motion.warp);
        assert!(close(motion.delta, (10.0, -5.0)), "{motion:?}");
        // The same position again is no movement.
        let same = mouse.report(3, RAW_MOUSE_ABSOLUTE, 51000, 29000, primary, 1.0);
        assert_eq!(same.delta, None);
    }

    #[test]
    fn an_absolute_raw_mouse_of_the_virtual_desktop_spans_the_virtual_desktop() {
        let mut mouse = RawMouse::default();
        let flags = RAW_MOUSE_ABSOLUTE | RAW_MOUSE_VIRTUAL_DESKTOP;
        let desktop = |virtual_desktop: bool| {
            assert!(virtual_desktop);
            (3840.0, 1080.0)
        };
        assert_eq!(mouse.report(1, flags, 0, 0, desktop, 1.0).delta, None);
        let motion = mouse.report(1, flags, 65535, 0, desktop, 1.0);
        assert!(close(motion.delta, (3840.0, 0.0)), "{motion:?}");
    }

    #[test]
    fn each_absolute_raw_mouse_starts_its_own_difference() {
        let mut mouse = RawMouse::default();
        let span = |_: bool| (65535.0, 65535.0);
        assert_eq!(
            mouse
                .report(1, RAW_MOUSE_ABSOLUTE, 100, 100, span, 1.0)
                .delta,
            None
        );
        assert_eq!(
            mouse
                .report(2, RAW_MOUSE_ABSOLUTE, 9000, 9000, span, 1.0)
                .delta,
            None
        );
        let motion = mouse.report(1, RAW_MOUSE_ABSOLUTE, 110, 100, span, 1.0);
        assert!(close(motion.delta, (10.0, 0.0)), "{motion:?}");
    }

    #[test]
    fn the_warp_of_the_lock_does_not_count_for_an_absolute_device() {
        let mut look = Look::new([12]);
        look.warped();
        // The warp lands on the middle; the device then moves from there.
        assert_eq!(look.motion(12, MIDDLE, MIDDLE, 1.0).delta, None);
        assert_eq!(look.motion(12, (810.0, 600.0), MIDDLE, 1.0).delta, None);
        assert_eq!(
            look.motion(12, (830.0, 600.0), MIDDLE, 1.0).delta,
            Some((20.0, 0.0))
        );
    }
}
