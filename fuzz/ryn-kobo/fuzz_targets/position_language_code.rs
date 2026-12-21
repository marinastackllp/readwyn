#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kobo::words::{dict_suffix, language_code};

fuzz_target!(|data: &[u8]| {
    let Ok(language) = std::str::from_utf8(data) else {
        return;
    };
    let _ = language_code(language);
    let available = ["de".to_owned(), "fr".to_owned(), "ta".to_owned()];
    let _ = dict_suffix(Some(language), &available);
});
