use super::*;

pub fn comic_detail() -> BookDetail {
    let mut row = row(1, "The Lantern Keeper", &["Mira Okafor"]);
    row.formats = vec![Format::Cbz];
    let mut detail = detail(row);
    detail.page_count = Some(10);
    detail
}

pub fn comic(direction: ReadingDirection) -> ComicBook {
    let mut comic = plain_comic(direction);
    (comic.pages[2].width, comic.pages[2].height) = (0, 0);
    comic.pages[5].width = 2000;
    comic.pages[5].spread = true;
    comic
}

pub fn plain_comic(direction: ReadingDirection) -> ComicBook {
    let pages = (1..=10)
        .map(|n| ComicPage {
            name: format!("p{n:02}.jpg"),
            width: 1000,
            height: 1500,
            spread: false,
        })
        .collect();
    ComicBook {
        book: BookId(1),
        title: "The Lantern Keeper #1".into(),
        pages,
        direction,
        position: None,
        series: Some(SeriesRef {
            name: "The Lantern Keeper".into(),
            index: 1.0,
        }),
        bookmarks: Vec::new(),
    }
}
