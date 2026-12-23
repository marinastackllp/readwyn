use image::metadata::Orientation;
use ryn_api::{ApiError, ApiResult, CoverImage, CoverOrigin};
use ryn_formats::svg::SvgRefusal;
use ryn_text::text;

pub fn checked_image(bytes: &[u8]) -> ApiResult<CoverImage> {
    checked_within(bytes, crate::MAX_CHOSEN_COVER_PIXELS)
}

fn checked_within(bytes: &[u8], max_pixels: u64) -> ApiResult<CoverImage> {
    let invalid = || ApiError::invalid(text!("core-cover-not-image"));
    let Some(format) = ryn_formats::raster::format_of(bytes) else {
        let picture = ryn_formats::svg::svg_to_png(bytes).map_err(|refusal| match refusal {
            SvgRefusal::NoFont => ApiError::invalid(text!("core-cover-no-font")),
            _ => invalid(),
        })?;
        return Ok(CoverImage {
            bytes: picture.png,
            extension: "png".to_owned(),
            width: picture.width,
            height: picture.height,
            origin: CoverOrigin::Chosen,
            replaces: None,
        });
    };
    let header = ryn_formats::raster::header(bytes).ok_or_else(invalid)?;
    let mut decoded =
        ryn_formats::raster::decode_within(bytes, max_pixels, ryn_formats::MAX_DECODED_IMAGE_BYTES)
            .ok_or_else(invalid)?;
    let scaled = (decoded.width(), decoded.height()) != (header.width, header.height);
    let orientation = ryn_formats::raster::orientation_and_size(bytes)
        .map_or(Orientation::NoTransforms, |(orientation, ..)| orientation);
    let upright = orientation == Orientation::NoTransforms;
    decoded.apply_orientation(orientation);
    let as_is = ryn_formats::raster::window_decodes_as_is(bytes);
    let (bytes, extension) = match format {
        image::ImageFormat::Jpeg | image::ImageFormat::Png if !scaled && upright && as_is => {
            let mut kept = bytes.to_vec();
            ryn_formats::image_end::cut_at_image_end(&mut kept);
            (kept, ryn_formats::raster::extension(format))
        }
        image::ImageFormat::Jpeg => {
            let mut jpeg = Vec::new();
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, SCALED_JPEG_QUALITY)
                .encode_image(&decoded.to_rgb8())
                .map_err(|_| invalid())?;
            (jpeg, "jpg")
        }
        _ => {
            let mut png = std::io::Cursor::new(Vec::new());
            decoded
                .write_to(&mut png, image::ImageFormat::Png)
                .map_err(|_| invalid())?;
            (png.into_inner(), "png")
        }
    };
    Ok(CoverImage {
        bytes,
        extension: extension.to_owned(),
        width: decoded.width(),
        height: decoded.height(),
        origin: CoverOrigin::Chosen,
        replaces: None,
    })
}

const SCALED_JPEG_QUALITY: u8 = 92;

#[cfg(test)]
#[path = "chosen_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "chosen_svg_cover_tests.rs"]
mod svg_cover_tests;

#[cfg(test)]
#[path = "chosen_cover_limits_tests.rs"]
mod chosen_cover_limits_tests;

#[cfg(test)]
#[path = "chosen_window_decodes_as_is_tests.rs"]
mod window_decodes_as_is_tests;
