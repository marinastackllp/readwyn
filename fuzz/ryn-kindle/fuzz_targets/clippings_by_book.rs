#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_device::titles::NamedBook;
use ryn_kindle::clippings::{self, Clipping};

fuzz_target!(|data: &[u8]| {
    let (list, file) = match data.iter().position(|&b| b == 0) {
        Some(at) => (Some(&data[..at]), &data[at + 1..]),
        None => (None, data),
    };
    let file = String::from_utf8_lossy(file);
    let clips = clippings::parse(&file);
    let book = |path: String, names: Vec<String>| NamedBook {
        path,
        names,
        authors: Vec::new(),
    };
    let books: Vec<NamedBook> = match list {
        Some(list) => String::from_utf8_lossy(list)
            .lines()
            .map(|line| {
                let mut fields = line.split('\t');
                let path = fields.next().unwrap_or_default().to_owned();
                book(path, fields.map(str::to_owned).collect())
            })
            .collect(),
        None => clips
            .iter()
            .enumerate()
            .map(|(i, clip)| {
                let cut: String = clip
                    .title
                    .chars()
                    .take(clip.title.chars().count() / 2)
                    .collect();
                book(format!("documents/{i}.azw"), vec![clip.title.clone(), cut])
            })
            .collect(),
    };
    let found = clippings::by_book(&clips, &books);
    for (path, group) in &found.found {
        let group: &[&Clipping] = group;
        for annotation in clippings::annotations(path, group) {
            let _ = clippings::location_of(&annotation);
        }
    }
});
