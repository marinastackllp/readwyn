//! The tart server can start a new connection at 1280 × 720, black, and then change to the screen
//! mode of the guest (DesktopSize).

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use crate::framebuffer::{Framebuffer, PixelFormat, Rect};
use crate::keys::Stroke;

const RAW: i32 = 0;
const COPY_RECT: i32 = 1;
const DESKTOP_SIZE: i32 = -223;

const SECURITY_NONE: u8 = 1;
const SECURITY_VNC: u8 = 2;

pub fn address(server: &str) -> io::Result<String> {
    let (host, port) = server
        .split_once("::")
        .or_else(|| server.rsplit_once(':'))
        .ok_or_else(|| invalid(format!("not HOST:PORT: {server}")))?;
    let port: u16 = port
        .parse()
        .map_err(|_| invalid(format!("not a port: {server}")))?;
    let host = if host.is_empty() { "127.0.0.1" } else { host };
    Ok(format!("{host}:{port}"))
}

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

pub struct Client {
    reader: BufReader<TcpStream>,
    format: PixelFormat,
    screen: Framebuffer,
    name: String,
    x: u16,
    y: u16,
    buttons: u8,
    pub event_delay: Duration,
    pub quiet: Duration,
    pub settle_limit: Duration,
    timeout: Duration,
    requested: bool,
    covered: u64,
    debug: bool,
    started: Instant,
}

impl Client {
    pub fn connect(server: &str, password: Option<&str>, timeout: Duration) -> io::Result<Client> {
        let address = address(server)?;
        let target = address
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| invalid(format!("no address for {address}")))?;
        let stream = TcpStream::connect_timeout(&target, timeout)?;
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(timeout))?;
        stream.set_write_timeout(Some(timeout))?;
        Client::handshake(stream, password)
    }

    pub fn handshake(stream: TcpStream, password: Option<&str>) -> io::Result<Client> {
        let timeout = stream.read_timeout()?.unwrap_or(Duration::from_secs(120));
        let mut reader = BufReader::new(stream);
        let mut version = [0u8; 12];
        reader.read_exact(&mut version)?;
        let minor = parse_version(&version)?;
        let reply: &[u8] = match minor {
            8.. => b"RFB 003.008\n",
            7 => b"RFB 003.007\n",
            _ => b"RFB 003.003\n",
        };
        reader.get_mut().write_all(reply)?;

        let security = if minor >= 7 {
            let count = read_u8(&mut reader)?;
            if count == 0 {
                return Err(refused(&mut reader, "the server offers no security type"));
            }
            let mut types = vec![0u8; usize::from(count)];
            reader.read_exact(&mut types)?;
            let chosen = if password.is_some() && types.contains(&SECURITY_VNC) {
                SECURITY_VNC
            } else if types.contains(&SECURITY_NONE) {
                SECURITY_NONE
            } else if types.contains(&SECURITY_VNC) {
                return Err(io::Error::other("the server needs a password"));
            } else {
                return Err(io::Error::other(format!(
                    "the server offers no supported security type: {types:?}"
                )));
            };
            reader.get_mut().write_all(&[chosen])?;
            chosen
        } else {
            match read_u32(&mut reader)? {
                0 => return Err(refused(&mut reader, "the server refused the connection")),
                1 => SECURITY_NONE,
                2 => SECURITY_VNC,
                other => {
                    return Err(io::Error::other(format!(
                        "unsupported security type {other}"
                    )));
                }
            }
        };

        if security == SECURITY_VNC {
            let password =
                password.ok_or_else(|| io::Error::other("the server needs a password"))?;
            let mut challenge = [0u8; 16];
            reader.read_exact(&mut challenge)?;
            reader
                .get_mut()
                .write_all(&crate::auth::response(password, &challenge))?;
        }
        // RFB 3.8 sends a result for every type; the older versions only after VNC authentication.
        if security == SECURITY_VNC || minor >= 8 {
            let result = read_u32(&mut reader)?;
            if result != 0 {
                let reason = if minor >= 8 {
                    read_string(&mut reader).unwrap_or_default()
                } else {
                    String::new()
                };
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!("authentication failed {reason}")
                        .trim_end()
                        .to_string(),
                ));
            }
        }

        reader.get_mut().write_all(&[1])?;
        let width = read_u16(&mut reader)?;
        let height = read_u16(&mut reader)?;
        let mut format = [0u8; 16];
        reader.read_exact(&mut format)?;
        let name = read_string(&mut reader)?;

        let mut client = Client {
            reader,
            format: PixelFormat::BGRX,
            screen: Framebuffer::new(width, height),
            name,
            x: 0,
            y: 0,
            buttons: 0,
            event_delay: Duration::from_millis(10),
            quiet: Duration::from_millis(500),
            settle_limit: Duration::from_secs(5),
            timeout,
            requested: false,
            covered: 0,
            debug: std::env::var_os("RYN_VNC_LOG").is_some(),
            started: Instant::now(),
        };
        let mut message = vec![0u8, 0, 0, 0];
        message.extend_from_slice(&PixelFormat::BGRX.to_bytes());
        client.send(&message)?;
        let encodings = [RAW, COPY_RECT, DESKTOP_SIZE];
        let mut message = vec![2u8, 0];
        message.extend_from_slice(&(encodings.len() as u16).to_be_bytes());
        for encoding in encodings {
            message.extend_from_slice(&encoding.to_be_bytes());
        }
        client.send(&message)?;
        Ok(client)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn screen(&self) -> &Framebuffer {
        &self.screen
    }

    /// The tart VNC server answers a request only when the guest draws a new frame, so one request
    /// stays open.
    /// No update for `quiet` means that the screen is current.
    pub fn refresh(&mut self) -> io::Result<&Framebuffer> {
        let start = Instant::now();
        loop {
            let complete = self.covered >= self.area();
            if !self.requested {
                self.request(complete)?;
            }
            let wait = if complete { self.quiet } else { self.timeout };
            if !self.readable_within(wait)? {
                if complete {
                    return Ok(&self.screen);
                }
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "the server sent no screen",
                ));
            }
            if self.read_message()? {
                self.requested = false;
            }
            if self.covered >= self.area() && start.elapsed() > self.settle_limit {
                return Ok(&self.screen);
            }
        }
    }

    fn area(&self) -> u64 {
        u64::from(self.screen.width()) * u64::from(self.screen.height())
    }

    fn request(&mut self, incremental: bool) -> io::Result<()> {
        let (width, height) = (self.screen.width(), self.screen.height());
        let mut message = vec![3u8, incremental as u8, 0, 0, 0, 0];
        message.extend_from_slice(&width.to_be_bytes());
        message.extend_from_slice(&height.to_be_bytes());
        self.send(&message)?;
        self.requested = true;
        self.log(format_args!(
            "update request {width} x {height}, incremental {incremental}"
        ));
        Ok(())
    }

    fn readable_within(&mut self, wait: Duration) -> io::Result<bool> {
        if !self.reader.buffer().is_empty() {
            return Ok(true);
        }
        self.reader
            .get_ref()
            .set_read_timeout(Some(wait.max(Duration::from_millis(1))))?;
        let result = self.reader.fill_buf().map(|b| b.is_empty());
        self.reader.get_ref().set_read_timeout(Some(self.timeout))?;
        match result {
            Ok(false) => Ok(true),
            Ok(true) => Err(io::ErrorKind::UnexpectedEof.into()),
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                ) =>
            {
                Ok(false)
            }
            Err(error) => Err(error),
        }
    }

    fn log(&self, what: std::fmt::Arguments) {
        if self.debug {
            eprintln!(
                "ryn-vnc: {:.3} s: {what}",
                self.started.elapsed().as_secs_f64()
            );
        }
    }

    fn read_message(&mut self) -> io::Result<bool> {
        match read_u8(&mut self.reader)? {
            0 => {
                read_u8(&mut self.reader)?;
                let count = read_u16(&mut self.reader)?;
                for _ in 0..count {
                    let rect = Rect {
                        x: read_u16(&mut self.reader)?,
                        y: read_u16(&mut self.reader)?,
                        width: read_u16(&mut self.reader)?,
                        height: read_u16(&mut self.reader)?,
                    };
                    let encoding = read_u32(&mut self.reader)? as i32;
                    self.log(format_args!("rect {rect:?}, encoding {encoding}"));
                    match encoding {
                        DESKTOP_SIZE => {
                            self.screen.resize(rect.width, rect.height);
                            self.covered = 0;
                            continue;
                        }
                        RAW | COPY_RECT if !self.screen.contains(rect) => {
                            return Err(invalid(format!(
                                "a rectangle outside the screen: {rect:?}"
                            )));
                        }
                        RAW => {
                            let size = usize::from(rect.width)
                                * usize::from(rect.height)
                                * self.format.bytes_per_pixel();
                            let mut data = vec![0u8; size];
                            self.reader.read_exact(&mut data)?;
                            self.screen.put_raw(rect, self.format, &data);
                        }
                        COPY_RECT => {
                            let source_x = read_u16(&mut self.reader)?;
                            let source_y = read_u16(&mut self.reader)?;
                            let source = Rect {
                                x: source_x,
                                y: source_y,
                                ..rect
                            };
                            if !self.screen.contains(source) {
                                return Err(invalid(format!(
                                    "a CopyRect source outside the screen: {source:?}"
                                )));
                            }
                            self.screen.copy_rect(rect, source_x, source_y);
                        }
                        other => return Err(invalid(format!("unsupported encoding {other}"))),
                    }
                    self.covered += u64::from(rect.width) * u64::from(rect.height);
                }
                Ok(true)
            }
            1 => {
                read_u8(&mut self.reader)?;
                read_u16(&mut self.reader)?;
                let count = read_u16(&mut self.reader)?;
                skip(&mut self.reader, u64::from(count) * 6)?;
                Ok(false)
            }
            2 => Ok(false),
            3 => {
                let mut padding = [0u8; 3];
                self.reader.read_exact(&mut padding)?;
                let length = read_u32(&mut self.reader)?;
                skip(&mut self.reader, u64::from(length))?;
                Ok(false)
            }
            other => Err(invalid(format!("unknown server message {other}"))),
        }
    }

    pub fn move_to(&mut self, x: u16, y: u16) -> io::Result<()> {
        self.x = x;
        self.y = y;
        self.pointer()
    }

    pub fn button_down(&mut self, button: u8) -> io::Result<()> {
        self.buttons |= mask(button)?;
        self.pointer()
    }

    pub fn button_up(&mut self, button: u8) -> io::Result<()> {
        self.buttons &= !mask(button)?;
        self.pointer()
    }

    pub fn click(&mut self, button: u8) -> io::Result<()> {
        self.button_down(button)?;
        self.button_up(button)
    }

    fn pointer(&mut self) -> io::Result<()> {
        let mut message = vec![5u8, self.buttons];
        message.extend_from_slice(&self.x.to_be_bytes());
        message.extend_from_slice(&self.y.to_be_bytes());
        self.send(&message)?;
        std::thread::sleep(self.event_delay);
        Ok(())
    }

    pub fn key_event(&mut self, keysym: u32, down: bool) -> io::Result<()> {
        let mut message = vec![4u8, down as u8, 0, 0];
        message.extend_from_slice(&keysym.to_be_bytes());
        self.send(&message)?;
        std::thread::sleep(self.event_delay);
        Ok(())
    }

    pub fn stroke(&mut self, stroke: &Stroke) -> io::Result<()> {
        for &modifier in &stroke.modifiers {
            self.key_event(modifier, true)?;
        }
        self.key_event(stroke.keysym, true)?;
        self.key_event(stroke.keysym, false)?;
        for &modifier in stroke.modifiers.iter().rev() {
            self.key_event(modifier, false)?;
        }
        Ok(())
    }

    fn send(&mut self, message: &[u8]) -> io::Result<()> {
        self.reader.get_mut().write_all(message)
    }
}

fn mask(button: u8) -> io::Result<u8> {
    match button {
        1..=8 => Ok(1 << (button - 1)),
        _ => Err(invalid(format!("no mouse button {button}: use 1 to 8"))),
    }
}

fn parse_version(message: &[u8; 12]) -> io::Result<u32> {
    let text = std::str::from_utf8(message).unwrap_or("");
    let minor = text
        .strip_prefix("RFB ")
        .and_then(|rest| rest.strip_suffix('\n'))
        .and_then(|rest| rest.split_once('.'))
        .filter(|(major, _)| *major == "003")
        .and_then(|(_, minor)| minor.parse::<u32>().ok());
    // Apple's servers have answered 003.889: they speak 3.8.
    minor.ok_or_else(|| {
        invalid(format!(
            "not a VNC server: {:?}",
            String::from_utf8_lossy(message)
        ))
    })
}

fn refused(reader: &mut impl Read, what: &str) -> io::Error {
    match read_string(reader) {
        Ok(reason) => io::Error::other(format!("{what}: {reason}")),
        Err(_) => io::Error::other(what.to_string()),
    }
}

fn read_u8(reader: &mut impl Read) -> io::Result<u8> {
    let mut b = [0u8; 1];
    reader.read_exact(&mut b)?;
    Ok(b[0])
}

fn read_u16(reader: &mut impl Read) -> io::Result<u16> {
    let mut b = [0u8; 2];
    reader.read_exact(&mut b)?;
    Ok(u16::from_be_bytes(b))
}

fn read_u32(reader: &mut impl Read) -> io::Result<u32> {
    let mut b = [0u8; 4];
    reader.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}

fn read_string(reader: &mut impl Read) -> io::Result<String> {
    let length = read_u32(reader)?;
    if length > 1 << 20 {
        return Err(invalid(format!("a string of {length} bytes")));
    }
    let mut bytes = vec![0u8; length as usize];
    reader.read_exact(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn skip(reader: &mut impl Read, count: u64) -> io::Result<()> {
    let skipped = io::copy(&mut reader.take(count), &mut io::sink())?;
    if skipped < count {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "rfb_tests.rs"]
mod tests;
