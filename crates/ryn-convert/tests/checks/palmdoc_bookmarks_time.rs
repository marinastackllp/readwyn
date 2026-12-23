use std::sync::mpsc;
use std::thread;
use std::time::Duration;

const SPACES: usize = 1_000_000;
const BOOKMARKS: usize = 65_000;

fn put_u16(out: &mut Vec<u8>, value: u16) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn put_u32(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_be_bytes());
}

fn palmdoc_with_many_bookmarks() -> Vec<u8> {
    let mut records: Vec<Vec<u8>> = Vec::new();

    let mut record0 = Vec::new();
    put_u16(&mut record0, 1);
    put_u16(&mut record0, 0);
    put_u32(&mut record0, 0);
    put_u16(&mut record0, 1);
    put_u16(&mut record0, 4096);
    put_u16(&mut record0, 0);
    put_u16(&mut record0, 0);
    records.push(record0);

    let mut text = vec![b' '; SPACES];
    text.push(b'x');
    records.push(text);

    for _ in 0..BOOKMARKS {
        let mut mark = Vec::with_capacity(20);
        let mut name = [0u8; 16];
        name[..4].copy_from_slice(b"Mark");
        mark.extend_from_slice(&name);
        put_u32(&mut mark, 0);
        records.push(mark);
    }

    let count = records.len();
    assert!(count <= usize::from(u16::MAX));
    let mut file = Vec::new();
    let mut name = [0u8; 32];
    name[..4].copy_from_slice(b"Book");
    file.extend_from_slice(&name);
    file.resize(60, 0);
    file.extend_from_slice(b"TEXt");
    file.extend_from_slice(b"REAd");
    file.resize(76, 0);
    put_u16(&mut file, count as u16);
    let mut offset = 78 + 8 * count + 2;
    for (index, record) in records.iter().enumerate() {
        put_u32(&mut file, offset as u32);
        put_u32(&mut file, index as u32 & 0x00FF_FFFF);
        offset += record.len();
    }
    file.extend_from_slice(&[0, 0]);
    for record in &records {
        file.extend_from_slice(record);
    }
    file
}

#[test]
fn sec_palmdoc_bookmarks_before_long_whitespace_convert_in_time() {
    let file = palmdoc_with_many_bookmarks();
    let size = file.len();
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let result = ryn_convert::convert(&file);
        let _ = sender.send(result.map(|c| c.epub.len()).map_err(|e| e.to_string()));
    });
    match receiver.recv_timeout(Duration::from_secs(10)) {
        Ok(_) => {}
        Err(mpsc::RecvTimeoutError::Timeout) => panic!(
            "the conversion of a PalmDOC file of {size} bytes ({BOOKMARKS} bookmarks at \
             offset 0 before {SPACES} spaces) did not end in 10 s: each bookmark scans the \
             whitespace before the next paragraph again"
        ),
        Err(mpsc::RecvTimeoutError::Disconnected) => {
            panic!("the conversion thread ended without a result (a panic)")
        }
    }
}
