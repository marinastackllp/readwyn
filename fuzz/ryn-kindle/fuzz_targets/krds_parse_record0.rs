#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_formats::palm;
use ryn_kindle::header;

fn record0(data: &[u8]) -> Option<&[u8]> {
    if !palm::is_book(data) {
        return None;
    }
    let count = palm::record_count(data)?;
    if count == 0 {
        return None;
    }
    let start = palm::record_start(data, 0)? as usize;
    let end = if count > 1 {
        palm::record_start(data, 1)? as usize
    } else {
        data.len()
    };
    data.get(start..end)
}

// Input: a whole book file (record 0 is cut out of its record list, and the Palm database
// name is its first 32 bytes), or else 32 bytes of a Palm database name and then the
// bytes of record 0.
fuzz_target!(|data: &[u8]| {
    let name = &data[..data.len().min(32)];
    match record0(data) {
        Some(record) => {
            let _ = header::parse_record0(record, name);
        }
        None => {
            let _ = header::parse_record0(&data[name.len()..], name);
        }
    }
});
