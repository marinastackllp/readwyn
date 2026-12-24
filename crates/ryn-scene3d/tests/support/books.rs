use ryn_api::{BookId, Genre, Library3dBook};

const GENRES: [Genre; 6] = [
    Genre::LiteraryFiction,
    Genre::MysteryThriller,
    Genre::ScienceFiction,
    Genre::History,
    Genre::Poetry,
    Genre::Other,
];

pub fn books(n: usize) -> Vec<Library3dBook> {
    (0..n)
        .map(|i| {
            let surname = format!("Author{:03}", (i * 7) % 211);
            Library3dBook {
                language: None,
                spine_ratio: None,
                id: BookId(i as u64 + 1),
                title: format!("Book {i}"),
                authors: vec![format!("Anna {surname}")],
                surname,
                series: None,
                year: Some(1950 + (i % 70) as i32),
                pages: Some(120 + ((i * 37) % 600) as u32),
                genre: GENRES[(i * 3) % GENRES.len()],
                genre_chosen: false,
                has_cover: false,
                cover_color: None,
                readable: true,
                status: None,
                percent_read: None,
            }
        })
        .collect()
}
