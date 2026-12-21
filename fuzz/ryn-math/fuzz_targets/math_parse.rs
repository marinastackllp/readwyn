#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let source = String::from_utf8_lossy(data);
    if let Ok(formula) = ryn_math::parse(&source) {
        let _ = formula.words();
        let _ = formula.structure_words();
        let _ = formula.parts();
    }
});
