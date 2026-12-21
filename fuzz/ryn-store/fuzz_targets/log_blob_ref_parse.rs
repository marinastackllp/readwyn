#![no_main]

// A reference that parses must give back the same text.

use libfuzzer_sys::fuzz_target;
use ryn_store::BlobRef;

fuzz_target!(|data: &[u8]| {
    let _ = serde_json::from_slice::<BlobRef>(data);
    let text = String::from_utf8_lossy(data);
    let Ok(blob) = text.parse::<BlobRef>() else {
        return;
    };
    assert_eq!(blob.file_name(), text);
    assert_eq!(blob.file_name().parse::<BlobRef>(), Ok(blob));
});
