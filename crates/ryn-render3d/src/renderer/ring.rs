//! The ring of pixel buffers of the output (docs/engine/render3d.md, "The pixel-buffer ring").

use crate::{
    Error,
    backend::{PixelBuffer, new_pixel_buffer},
};

/// Three pixel buffers of one size, used in turn: IOSurface-backed BGRA8 on macOS. The
/// renderer writes one buffer while GPUI can still read the two before it, so the GPU never
/// writes a buffer that a frame in flight reads. If the size of the view changes, the view
/// makes a new ring. A pixel buffer is reference-counted: GPUI and the renderer keep the old
/// buffers alive while they use them.
pub struct PixelBufferRing {
    buffers: [PixelBuffer; 3],
    next: usize,
    width: u32,
    height: u32,
}

impl PixelBufferRing {
    pub fn new(width: u32, height: u32) -> Result<Self, Error> {
        Ok(PixelBufferRing {
            buffers: [
                new_pixel_buffer(width, height)?,
                new_pixel_buffer(width, height)?,
                new_pixel_buffer(width, height)?,
            ],
            next: 0,
            width,
            height,
        })
    }

    pub fn next_buffer(&mut self) -> &PixelBuffer {
        let buffer = &self.buffers[self.next];
        self.next = (self.next + 1) % self.buffers.len();
        buffer
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }
}
