#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_book_sources::list::{check_entry, read_list, write_list};

fuzz_target!(|data: &[u8]| {
    let Ok(list) = read_list(data) else {
        return;
    };
    for entry in &list.entries {
        assert_eq!(check_entry(entry.clone()).as_ref(), Ok(entry));
    }
    let written = write_list(&list.entries).expect("each entry of a read list is valid");
    assert_eq!(read_list(&written).map(|read| read.entries), Ok(list.entries));
});
