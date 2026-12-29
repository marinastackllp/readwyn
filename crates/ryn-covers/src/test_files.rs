use std::borrow::Cow;
use std::path::PathBuf;

use ryn_api::{BookId, BookRow, Timestamp};

pub fn row(id: u64, cover: Option<PathBuf>) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: Vec::new(),
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(1),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: cover,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

pub fn grey_png(width: u32, height: u32, profile: Option<Vec<u8>>, texts: usize) -> Vec<u8> {
    let mut info = png::Info::with_size(width, height);
    info.icc_profile = profile.map(Cow::Owned);
    let mut out = Vec::new();
    let mut encoder = png::Encoder::with_info(&mut out, info).unwrap();
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    for _ in 0..texts {
        encoder
            .add_text_chunk("Comment".to_owned(), "zoo".to_owned())
            .unwrap();
    }
    let mut writer = encoder.write_header().unwrap();
    writer
        .write_image_data(&vec![0x80u8; (width * height) as usize])
        .unwrap();
    writer.finish().unwrap();
    out
}
