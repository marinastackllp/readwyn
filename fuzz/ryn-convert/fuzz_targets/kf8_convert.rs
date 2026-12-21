#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_convert::SourceKind;

// `convert` runs on its own thread with the stack of the app, as in production. Other
// kinds have their own targets.
fuzz_target!(|data: &[u8]| {
    if !matches!(
        ryn_convert::classify(data),
        Ok(SourceKind::Azw3 | SourceKind::Combo)
    ) {
        return;
    }
    let _ = ryn_convert::convert(data);
});
