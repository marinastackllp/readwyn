//! The X11 display of a Linux desktop: the window of a process comes to the front, as a
//! click on its entry in the task bar does, and the screen gives its image. A key of AT-SPI
//! goes to the window that has the focus of the system, so [`crate::linux::App::key`]
//! brings the window of the app to the front first, as the macOS client does.

use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    AtomEnum, ClientMessageEvent, ConnectionExt as _, EventMask, ImageFormat, Window,
};
use x11rb::rust_connection::RustConnection;

pub type Result<T> = std::result::Result<T, String>;

fn error(e: impl std::fmt::Display) -> String {
    format!("X11: {e}")
}

/// A connection to the display of `DISPLAY`, with the authority of `XAUTHORITY`.
pub struct Display {
    conn: RustConnection,
    root: Window,
}

/// The image of a screen: `width` × `height` pixels, three bytes (red, green, blue) each.
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

impl Display {
    pub fn open() -> Result<Display> {
        let (conn, screen) = RustConnection::connect(None).map_err(error)?;
        let root = conn.setup().roots[screen].root;
        Ok(Display { conn, root })
    }

    fn atom(&self, name: &str) -> Result<u32> {
        Ok(self
            .conn
            .intern_atom(false, name.as_bytes())
            .map_err(error)?
            .reply()
            .map_err(error)?
            .atom)
    }

    /// The values of the 32-bit property `name` of `window`.
    fn cardinals(&self, window: Window, name: &str, kind: AtomEnum) -> Result<Vec<u32>> {
        let atom = self.atom(name)?;
        let reply = self
            .conn
            .get_property(false, window, atom, kind, 0, 1024)
            .map_err(error)?
            .reply()
            .map_err(error)?;
        Ok(reply.value32().map(Iterator::collect).unwrap_or_default())
    }

    /// The top windows of the process `pid`, by `_NET_WM_PID` of the windows that the
    /// window manager lists.
    pub fn windows_of(&self, pid: u32) -> Result<Vec<Window>> {
        let mut windows = Vec::new();
        for window in self.cardinals(self.root, "_NET_CLIENT_LIST", AtomEnum::WINDOW)? {
            if self
                .cardinals(window, "_NET_WM_PID", AtomEnum::CARDINAL)?
                .first()
                == Some(&pid)
            {
                windows.push(window);
            }
        }
        Ok(windows)
    }

    /// The window that has the focus of the window manager, or 0 for none.
    pub fn active_window(&self) -> Result<Window> {
        Ok(self
            .cardinals(self.root, "_NET_ACTIVE_WINDOW", AtomEnum::WINDOW)?
            .first()
            .copied()
            .unwrap_or(0))
    }

    /// Asks the window manager to activate `window`, as a task bar does (EWMH
    /// `_NET_ACTIVE_WINDOW` with the source 2, a pager). The window manager acts later:
    /// the caller waits for [`Display::active_window`].
    pub fn activate(&self, window: Window) -> Result<()> {
        let atom = self.atom("_NET_ACTIVE_WINDOW")?;
        // Source 2 (a pager), time 0 (now), no window of this client is active.
        let event = ClientMessageEvent::new(32, window, atom, [2, 0, 0, 0, 0]);
        self.conn
            .send_event(
                false,
                self.root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                event,
            )
            .map_err(error)?;
        self.conn.flush().map_err(error)
    }

    /// The image of the whole screen.
    pub fn screen(&self) -> Result<Image> {
        let screen = &self.conn.setup().roots[0];
        let (width, height) = (screen.width_in_pixels, screen.height_in_pixels);
        let reply = self
            .conn
            .get_image(ImageFormat::Z_PIXMAP, self.root, 0, 0, width, height, !0)
            .map_err(error)?
            .reply()
            .map_err(error)?;
        let bits = self
            .conn
            .setup()
            .pixmap_formats
            .iter()
            .find(|f| f.depth == reply.depth)
            .map_or(32, |f| f.bits_per_pixel);
        if bits != 32 {
            return Err(format!("X11: a screen of {bits} bits per pixel"));
        }
        // A pixel of 32 bits in the byte order of a little-endian server: blue, green, red,
        // and a byte that is not used.
        let rgb = reply
            .data
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|p| [p[2], p[1], p[0]])
            .collect();
        Ok(Image {
            width: u32::from(width),
            height: u32::from(height),
            rgb,
        })
    }
}
