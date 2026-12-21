use std::path::Path;

/// How the server encodes a pixel (RFC 6143, 7.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelFormat {
    pub bits_per_pixel: u8,
    pub depth: u8,
    pub big_endian: bool,
    pub true_colour: bool,
    pub red_max: u16,
    pub green_max: u16,
    pub blue_max: u16,
    pub red_shift: u8,
    pub green_shift: u8,
    pub blue_shift: u8,
}

impl PixelFormat {
    /// The format that the client asks for: 32 bits, 8 bits of each colour, little
    /// endian, red in bits 16 to 23. The bytes of a pixel are blue, green, red, unused.
    pub const BGRX: PixelFormat = PixelFormat {
        bits_per_pixel: 32,
        depth: 24,
        big_endian: false,
        true_colour: true,
        red_max: 255,
        green_max: 255,
        blue_max: 255,
        red_shift: 16,
        green_shift: 8,
        blue_shift: 0,
    };

    pub fn to_bytes(self) -> [u8; 16] {
        let mut b = [0u8; 16];
        b[0] = self.bits_per_pixel;
        b[1] = self.depth;
        b[2] = self.big_endian as u8;
        b[3] = self.true_colour as u8;
        b[4..6].copy_from_slice(&self.red_max.to_be_bytes());
        b[6..8].copy_from_slice(&self.green_max.to_be_bytes());
        b[8..10].copy_from_slice(&self.blue_max.to_be_bytes());
        b[10] = self.red_shift;
        b[11] = self.green_shift;
        b[12] = self.blue_shift;
        b
    }

    pub fn from_bytes(b: &[u8; 16]) -> PixelFormat {
        PixelFormat {
            bits_per_pixel: b[0],
            depth: b[1],
            big_endian: b[2] != 0,
            true_colour: b[3] != 0,
            red_max: u16::from_be_bytes([b[4], b[5]]),
            green_max: u16::from_be_bytes([b[6], b[7]]),
            blue_max: u16::from_be_bytes([b[8], b[9]]),
            red_shift: b[10],
            green_shift: b[11],
            blue_shift: b[12],
        }
    }

    pub fn bytes_per_pixel(self) -> usize {
        usize::from(self.bits_per_pixel).div_ceil(8)
    }

    /// The red, green, and blue of one pixel, each from 0 to 255.
    pub fn rgb(self, pixel: &[u8]) -> [u8; 3] {
        let mut value: u32 = 0;
        if self.big_endian {
            for &byte in pixel {
                value = (value << 8) | u32::from(byte);
            }
        } else {
            for &byte in pixel.iter().rev() {
                value = (value << 8) | u32::from(byte);
            }
        }
        let channel = |shift: u8, max: u16| -> u8 {
            if max == 0 {
                return 0;
            }
            let v = (value >> shift) & u32::from(max);
            ((v * 255 + u32::from(max) / 2) / u32::from(max)) as u8
        };
        [
            channel(self.red_shift, self.red_max),
            channel(self.green_shift, self.green_max),
            channel(self.blue_shift, self.blue_max),
        ]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

/// The copy of the screen: 8-bit RGB, row by row.
#[derive(Clone, Debug)]
pub struct Framebuffer {
    width: u16,
    height: u16,
    rgb: Vec<u8>,
}

impl Framebuffer {
    pub fn new(width: u16, height: u16) -> Framebuffer {
        Framebuffer {
            width,
            height,
            rgb: vec![0; usize::from(width) * usize::from(height) * 3],
        }
    }

    pub fn width(&self) -> u16 {
        self.width
    }

    pub fn height(&self) -> u16 {
        self.height
    }

    /// A new size (the pseudo-encoding DesktopSize). The screen starts black.
    pub fn resize(&mut self, width: u16, height: u16) {
        *self = Framebuffer::new(width, height);
    }

    pub fn contains(&self, rect: Rect) -> bool {
        u32::from(rect.x) + u32::from(rect.width) <= u32::from(self.width)
            && u32::from(rect.y) + u32::from(rect.height) <= u32::from(self.height)
    }

    /// Writes the pixels of a Raw rectangle (RFC 6143, 7.7.1): `data` holds its rows,
    /// each of `rect.width` pixels in `format`.
    pub fn put_raw(&mut self, rect: Rect, format: PixelFormat, data: &[u8]) {
        let bpp = format.bytes_per_pixel();
        let row_bytes = usize::from(rect.width) * bpp;
        for row in 0..usize::from(rect.height) {
            let source = &data[row * row_bytes..(row + 1) * row_bytes];
            let start = self.offset(rect.x, rect.y + row as u16);
            let target = &mut self.rgb[start..start + usize::from(rect.width) * 3];
            if format == PixelFormat::BGRX {
                for (out, pixel) in target.chunks_exact_mut(3).zip(source.chunks_exact(4)) {
                    out.copy_from_slice(&[pixel[2], pixel[1], pixel[0]]);
                }
            } else {
                for (out, pixel) in target.chunks_exact_mut(3).zip(source.chunks_exact(bpp)) {
                    out.copy_from_slice(&format.rgb(pixel));
                }
            }
        }
    }

    /// Copies a rectangle of the screen to `rect` (CopyRect, RFC 6143, 7.7.2). The source
    /// and the target can overlap.
    pub fn copy_rect(&mut self, rect: Rect, source_x: u16, source_y: u16) {
        let width = usize::from(rect.width) * 3;
        let rows: Vec<usize> = (0..usize::from(rect.height)).collect();
        // Rows in the order that keeps an overlapping source intact.
        let ordered: Box<dyn Iterator<Item = &usize>> = if source_y < rect.y {
            Box::new(rows.iter().rev())
        } else {
            Box::new(rows.iter())
        };
        for &row in ordered {
            let from = self.offset(source_x, source_y + row as u16);
            let to = self.offset(rect.x, rect.y + row as u16);
            self.rgb.copy_within(from..from + width, to);
        }
    }

    fn offset(&self, x: u16, y: u16) -> usize {
        (usize::from(y) * usize::from(self.width) + usize::from(x)) * 3
    }

    /// True if every pixel is black. The tart VNC server of a Linux guest has sent such
    /// a screen, and no update after it, for a session that showed windows.
    pub fn is_black(&self) -> bool {
        self.rgb.iter().all(|&v| v == 0)
    }

    pub fn image(&self) -> image::RgbImage {
        image::RgbImage::from_raw(
            u32::from(self.width),
            u32::from(self.height),
            self.rgb.clone(),
        )
        .expect("the buffer has the size of the screen")
    }

    pub fn save_png(&self, path: &Path) -> std::io::Result<()> {
        save_png(&self.image(), path)
    }
}

/// True if at least 99 % of the pixels of `crop` are black (each channel 4 or less): the
/// crop shows no window of the app, at most the mouse pointer. The black of a session
/// without the window was (0, 0, 1) on 2026-12-02. The darkest theme of the app is far
/// from black.
pub fn shows_no_window(crop: &image::RgbImage) -> bool {
    let total = crop.pixels().len();
    let black = crop
        .pixels()
        .filter(|p| p.0.iter().all(|&v| v <= 4))
        .count();
    total > 0 && black * 100 >= total * 99
}

pub fn save_png(image: &image::RgbImage, path: &Path) -> std::io::Result<()> {
    image
        .save_with_format(path, image::ImageFormat::Png)
        .map_err(|error| std::io::Error::other(format!("{}: {error}", path.display())))
}

#[cfg(test)]
#[path = "framebuffer_tests.rs"]
mod tests;
