use super::*;
use ryn_api::BookId;
use ryn_library3d::physical::Format;

fn book(id: u64) -> Library3dBook {
    Library3dBook {
        id: BookId(id),
        title: "A Title".into(),
        authors: vec!["Ann Author".into()],
        surname: "Author".into(),
        series: None,
        year: None,
        pages: None,
        genre: Genre::LiteraryFiction,
        genre_chosen: false,
        has_cover: false,
        cover_color: None,
        readable: true,
        status: None,
        percent_read: None,
        language: None,
        spine_ratio: None,
    }
}

fn size(format: Format) -> BookSize {
    let f = format.size();
    BookSize {
        format,
        height: f.height,
        depth: f.depth,
        thickness: 0.02,
        hard: f.hard,
    }
}

fn luminance(c: [f32; 3]) -> f32 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn contrast(a: [f32; 3], b: [f32; 3]) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

#[test]
fn a_book_with_a_spine_image_is_paper_without_bands_or_foil() {
    for id in 0..400 {
        let with_cover = Library3dBook {
            has_cover: true,
            cover_color: Some(Rgb((id * 37 % 256) as u8, 90, 60)),
            ..book(id)
        };
        let printed = Library3dBook {
            spine_ratio: Some(0.2),
            ..book(id)
        };
        for b in [&with_cover, &printed] {
            for format in [Format::Trade, Format::Hardcover, Format::Large] {
                let look = look(b, Genre::LiteraryFiction, &size(format));
                let s = look.style;
                assert_eq!(s.material, CoverMaterial::Paper, "{id}");
                assert_eq!(s.bands, Bands::None);
                assert!(!s.foil);
                assert_eq!(s.ink, Ink::Band);
                assert_eq!(s.hardcover, format.size().hard);
                assert_eq!(s.jacket, format.size().hard);
                assert_eq!(look.roughness, if s.jacket { 0.45 } else { 0.68 });
                assert!(
                    contrast(look.band_color, look.color) >= 3.5,
                    "{id}: {:?} on {:?}",
                    look.band_color,
                    look.color
                );
            }
        }
    }
}

#[test]
fn a_book_without_a_spine_image_keeps_its_bindings() {
    let (mut cloth, mut leather, mut bands, mut foil) = (0, 0, 0, 0);
    for id in 0..2000 {
        let s = look(&book(id), Genre::History, &size(Format::Hardcover)).style;
        cloth += usize::from(s.material == CoverMaterial::Cloth);
        leather += usize::from(s.material == CoverMaterial::Leather);
        bands += usize::from(s.bands != Bands::None);
        foil += usize::from(s.foil);
    }
    assert!(cloth > 500 && leather > 20 && bands > 1000 && foil > 100);
}

#[test]
fn the_spine_text_takes_its_direction_from_the_language_and_the_pages() {
    let text = |language: Option<&str>, pages: Option<u32>| {
        spine_text(&Library3dBook {
            language: language.map(str::to_string),
            pages,
            ..book(11)
        })
        .direction
    };
    assert_eq!(text(None, None), SpineDirection::TopToBottom);
    assert_eq!(text(Some("eng"), Some(300)), SpineDirection::TopToBottom);
    assert_eq!(text(Some("jpn"), None), SpineDirection::Upright);
    assert_eq!(text(Some("zh-TW"), None), SpineDirection::Upright);
    assert_eq!(text(Some("eng"), Some(60)), SpineDirection::Blank);
    let german: Vec<SpineDirection> = (0..200)
        .map(|id| {
            spine_text(&Library3dBook {
                language: Some("ger".into()),
                ..book(id)
            })
            .direction
        })
        .collect();
    assert!(german.contains(&SpineDirection::BottomToTop));
    assert!(german.contains(&SpineDirection::TopToBottom));
}
