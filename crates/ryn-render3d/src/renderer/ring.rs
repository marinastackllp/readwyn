use crate::{
    Error,
    backend::{PixelBuffer, new_pixel_buffer},
};

/// Three: the renderer writes one while GPUI can still read the two before it.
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
