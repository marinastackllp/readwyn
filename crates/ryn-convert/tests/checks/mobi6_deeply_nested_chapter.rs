// A stack overflow aborts the whole test process. The test therefore runs the conversion
// in a child process: the parent test starts this test binary again, with a filter that
// selects only the child test and with `CHILD_ENV` set. The child test does nothing
// without `CHILD_ENV`.

use std::process::Command;
use std::time::Duration;

const CHILD_ENV: &str = "RYN_MOBI6_DEEPLY_NESTED_CHAPTER_CHILD";

/// The count of unclosed `<b>` start tags. The input is 150 KB. The drop of each level
/// takes several frames, so 50,000 levels need far more than 2 MiB of stack. The
/// conversion thread has 512 MiB, about 10 KB for each level.
const DEPTH: usize = 50_000;

const NO_INDEX: u32 = u32::MAX;

fn mobi_database(records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..4].copy_from_slice(b"Deep");
    out[60..68].copy_from_slice(b"BOOKMOBI");
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8 + 2;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((index as u32) * 2).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in records {
        out.extend_from_slice(record);
    }
    out
}

/// Record 0 of a MOBI 6 book: no compression, UTF-8, one text record of `text_length`
/// bytes, no EXTH, no images, no NCX index. The MOBI header is 232 bytes long.
fn mobi6_record0(text_length: u32) -> Vec<u8> {
    let length = 232usize;
    let mut r = vec![0u8; 16 + length];
    // Compression 1: none.
    r[0..2].copy_from_slice(&1u16.to_be_bytes());
    r[4..8].copy_from_slice(&text_length.to_be_bytes());
    // One text record.
    r[8..10].copy_from_slice(&1u16.to_be_bytes());
    r[10..12].copy_from_slice(&4096u16.to_be_bytes());
    r[16..20].copy_from_slice(b"MOBI");
    r[20..24].copy_from_slice(&(length as u32).to_be_bytes());
    // MOBI type 2 (a book), UTF-8, version 6.
    r[0x18..0x1C].copy_from_slice(&2u32.to_be_bytes());
    r[0x1C..0x20].copy_from_slice(&65001u32.to_be_bytes());
    r[0x24..0x28].copy_from_slice(&6u32.to_be_bytes());
    for at in [0x50usize, 0x54, 0x58, 0x6C, 0x70, 0xA8, 0xC0, 0xC4, 0xF4] {
        r[at..at + 4].copy_from_slice(&NO_INDEX.to_be_bytes());
    }
    r
}

fn deeply_nested_mobi(depth: usize) -> Vec<u8> {
    let mut text = "<b>".repeat(depth);
    text.push('x');
    let text = text.into_bytes();
    mobi_database(&[mobi6_record0(text.len() as u32), text])
}

fn run_child(name: &str) {
    let exe = std::env::current_exe().expect("the path of the test binary");
    let output = Command::new(exe)
        .arg(name)
        .arg("--nocapture")
        .arg("--test-threads=1")
        .env(CHILD_ENV, "1")
        .output()
        .expect("the child test process starts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "converting a MOBI 6 book with {DEPTH} nested unclosed <b> elements ended the \
         process ({:?}); a stack overflow in the drop of the documents aborts the app:\n\
         {stdout}\n{stderr}",
        output.status
    );
    assert!(
        stdout.contains("1 passed"),
        "the filter {name} did not select exactly one test:\n{stdout}"
    );
}

/// In a child process: converts the deeply nested book. The documents are freed on a
/// detached thread, so the child waits a little before it ends, so that the drop runs.
#[test]
fn sec_deeply_nested_mobi_chapter_child() {
    if std::env::var_os(CHILD_ENV).is_none() {
        return;
    }
    let book = deeply_nested_mobi(DEPTH);
    let result = ryn_convert::convert(&book);
    println!("the conversion returned: ok = {}", result.is_ok());
    drop(result);
    std::thread::sleep(Duration::from_secs(3));
}

#[test]
fn sec_deeply_nested_mobi_chapter_does_not_abort_the_process() {
    run_child("sec_deeply_nested_mobi_chapter_child");
}
