#![no_main]

// The input is the JSON text of one event. An event that decodes must encode and decode
// again to the same event, because compaction writes the records of the log again.

use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    // A version that the app does not read is an error, never a panic.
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
