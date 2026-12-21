#![no_main]

// The input is fields separated by NUL bytes: the chapter HTML, the start span ID, the
// start offset, the end span ID, the end offset, and the highlight text.

use libfuzzer_sys::fuzz_target;
use ryn_formats::ChapterText;

fn offset(field: Option<&str>) -> usize {
    field.and_then(|f| f.trim().parse().ok()).unwrap_or(0)
}

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data);
    let mut fields = text.split('\0');
    let html = fields.next().unwrap_or("");
    let start_id = fields.next().unwrap_or("kobo.1.1");
    let start = offset(fields.next());
    let end_id = fields.next().unwrap_or(start_id);
    let end = offset(fields.next());
    let quote = fields.next().unwrap_or("");
    let chapter = ChapterText::parse(html);
    let _ = ryn_kobo::kepub::locate(&chapter, (start_id, start), (end_id, end), quote);
    // The spans that the converter makes, over the same text.
    let _ = ryn_kobo::kepub::locate(&chapter, ("kobo.1.1", start), ("kobo.1.1", end), quote);
});
