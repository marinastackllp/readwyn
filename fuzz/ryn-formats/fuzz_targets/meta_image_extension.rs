#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let _ = ryn_formats::image_extension(data);
    let _ = ryn_formats::fuzz_api::meta_cover_from_bytes(data.to_vec());
});
