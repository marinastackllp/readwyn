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
        image::ImageFormat::Jpeg => (jpeg_of(&decoded).ok_or_else(invalid)?, "jpg"),
        _ => (png_of(&decoded).ok_or_else(invalid)?, "png"),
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

/// `None`: the picture and the image that [`checked_image`] makes of it have at most `max` bytes.
pub fn picture_within(bytes: &[u8], max: usize) -> ApiResult<Option<CoverImage>> {
    // 16-bit RGBA has 8 bytes for each pixel, and an encoder adds less than one.
    let small = |header: ryn_formats::raster::Header| header.pixels() * 9 <= max as u64;
    if bytes.len() <= max && ryn_formats::raster::header(bytes).is_some_and(small) {
        return Ok(None);
    }
    let image = checked_image(bytes)?;
    if bytes.len() <= max && image.bytes.len() <= max {
        return Ok(None);
    }
    image_within(image, max).map(Some)
}

pub fn image_within(mut image: CoverImage, max: usize) -> ApiResult<CoverImage> {
    if image.bytes.len() <= max {
        return Ok(image);
    }
    let invalid = || ApiError::invalid(text!("core-cover-not-image"));
    let full = ryn_formats::raster::decode_within(
        &image.bytes,
        crate::MAX_CHOSEN_COVER_PIXELS,
        ryn_formats::MAX_DECODED_IMAGE_BYTES,
    )
    .ok_or_else(invalid)?;
    let jpeg = image.extension == "jpg";
    while image.bytes.len() > max && image.width.max(image.height) > 1 {
        // The bytes of a picture do not follow its pixels exactly: aim 5 % lower.
        let scale = (max as f64 / image.bytes.len() as f64).sqrt() * 0.95;
        let side = |side: u32| ((f64::from(side) * scale) as u32).max(1);
        let (width, height) = (side(image.width), side(image.height));
        let small = full.resize_exact(width, height, image::imageops::FilterType::Triangle);
        image = CoverImage {
            bytes: if jpeg {
                jpeg_of(&small)
            } else {
                png_of(&small)
            }
            .ok_or_else(invalid)?,
            width,
            height,
            ..image
        };
    }
    Ok(image)
}

/// `None`: the picture is narrower than `width`.
pub fn jpeg_of_width(bytes: &[u8], width: u32) -> ApiResult<Option<CoverImage>> {
    let invalid = || ApiError::invalid(text!("core-cover-not-image"));
    let image = checked_image(bytes)?;
    if width == 0 || image.width < width {
        return Ok(None);
    }
    let full = ryn_formats::raster::decode_within(
        &image.bytes,
        crate::MAX_CHOSEN_COVER_PIXELS,
        ryn_formats::MAX_DECODED_IMAGE_BYTES,
    )
    .ok_or_else(invalid)?;
    let height = f64::from(image.height) * f64::from(width) / f64::from(image.width);
    let height = (height.round() as u32).max(1);
    let small = full.resize_exact(width, height, image::imageops::FilterType::Lanczos3);
    Ok(Some(CoverImage {
        bytes: jpeg_of(&small).ok_or_else(invalid)?,
        extension: "jpg".to_owned(),
        width,
        height,
        ..image
    }))
}

fn jpeg_of(picture: &image::DynamicImage) -> Option<Vec<u8>> {
    let mut jpeg = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, SCALED_JPEG_QUALITY)
        .encode_image(&picture.to_rgb8())
        .ok()?;
    Some(jpeg)
}

fn png_of(picture: &image::DynamicImage) -> Option<Vec<u8>> {
    let mut png = std::io::Cursor::new(Vec::new());
    picture.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(png.into_inner())
}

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

#[cfg(test)]
#[path = "chosen_jpeg_of_width_tests.rs"]
mod jpeg_of_width_tests;
