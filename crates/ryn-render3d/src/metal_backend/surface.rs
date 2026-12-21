//! The output of the renderer: BGRA8 pixel buffers backed by an IOSurface, which GPUI
//! draws with `Window::paint_surface` (docs/engine/render3d.md, "The pixel-buffer ring").

use core_foundation::{
    base::{CFType, TCFType},
    boolean::CFBoolean,
    dictionary::CFDictionary,
    string::CFString,
};
use core_video::pixel_buffer::{CVPixelBuffer, CVPixelBufferKeys, kCVPixelFormatType_32BGRA};

use crate::{Error, renderer::check_pixel_buffer};

pub fn new_pixel_buffer(width: u32, height: u32) -> Result<CVPixelBuffer, Error> {
    check_pixel_buffer(width, height)?;
    let surface_properties: CFDictionary<CFString, CFType> = CFDictionary::from_CFType_pairs(&[]);
    let options = CFDictionary::from_CFType_pairs(&[
        (
            CFString::from(CVPixelBufferKeys::IOSurfaceProperties),
            surface_properties.as_CFType(),
        ),
        (
            CFString::from(CVPixelBufferKeys::MetalCompatibility),
            CFBoolean::true_value().as_CFType(),
        ),
    ]);
    CVPixelBuffer::new(
        kCVPixelFormatType_32BGRA,
        width as usize,
        height as usize,
        Some(&options),
    )
    .map_err(|status| Error(format!("CVPixelBufferCreate failed: {status}")))
}
