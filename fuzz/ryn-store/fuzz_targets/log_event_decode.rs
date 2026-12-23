#![no_main]

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let _ = ryn_store::event::decode(ryn_store::event::CURRENT_VERSION + 1, text);
    let Ok(event) = ryn_store::event::decode(ryn_store::event::CURRENT_VERSION, text) else {
        return;
    };
    let _ = event.book();
    let _ = event.blobs();
    let again = serde_json::to_string(&event).expect("events always serialize");
    let decoded = ryn_store::event::decode(ryn_store::event::CURRENT_VERSION, &again)
        .expect("an event that the app wrote decodes again");
    assert_eq!(decoded, event);
});
