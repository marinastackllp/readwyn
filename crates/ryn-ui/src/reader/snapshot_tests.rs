use ryn_view::reader::layout::{Fragment, Line};

use super::*;

#[cfg(target_os = "macos")]
const FAMILY: &str = "Georgia";
#[cfg(target_os = "macos")]
const FOLIO_FAMILY: &str = "Helvetica Neue";
#[cfg(not(target_os = "macos"))]
const FAMILY: &str = "Literata";
#[cfg(not(target_os = "macos"))]
const FOLIO_FAMILY: &str = "Geist";

pub(super) fn look() -> PageLook {
    PageLook {
        family: FAMILY.into(),
        spacing: Spacing::NONE,
        folio_family: FOLIO_FAMILY.into(),
        paper: gpui::rgb(0xfbfaf7).into(),
        text: gpui::rgb(0x1f1d1a).into(),
        link: gpui::rgb(0x2f5fb3).into(),
        rule: gpui::rgb(0xcfcac0).into(),
        muted: gpui::rgb(0x8a857b).into(),
        spine: gpui::rgba(0x0d10170e).into(),
        ribbon: gpui::transparent_black(),
        page_width: 200.0,
        page_height: 120.0,
        margin_x: 20.0,
        margin_top: 20.0,
        head_top: 2.0,
        head_height: 16.0,
        number_top: 100.0,
        number_height: 20.0,
        scale: 2.0,
    }
}

pub(super) fn page() -> Page {
    #[cfg(target_os = "macos")]
    const TEXT: &str = "MMMM";
    #[cfg(not(target_os = "macos"))]
    const TEXT: &str = "HHHH";
    let fragment = Fragment {
        text: TEXT.into(),
        start: 0,
        x: 0.0,
        width: 58.0,
        size: 16.0,
        font: FragmentFont::default(),
        shift: 0.0,
        underline: false,
        strikethrough: false,
        overline: false,
        link: None,
        math: None,
        generated: false,
        ruby: None,
        picture: None,
    };
    Page {
        lines: vec![Line {
            top: 0.0,
            height: 20.0,
            baseline: 16.0,
            fragments: vec![fragment],
            marker: None,
            hyphen: None,
            goes_on: false,
            generated: Vec::new(),
        }],
        ..Page::default()
    }
}

fn darkness(bitmap: &Bitmap, x0: usize, x1: usize, y0: usize, y1: usize) -> u64 {
    let paper: u64 = 0xfb + 0xfa + 0xf7;
    let mut sum = 0;
    for y in y0..y1 {
        for x in x0..x1 {
            let (r, g, b) = bitmap.rgb(x, y);
            sum += paper.saturating_sub(r as u64 + g as u64 + b as u64);
        }
    }
    sum
}

#[test]
fn a_marked_page_paints_its_ribbon() {
    let page = page();
    let mut look = look();
    look.ribbon = gpui::rgb(0x0000ff).into();
    let art = PageArt {
        page: Some(&page),
        marks: &[],
        notes: &[],
        head: None,
        number: None,
        spine: None,
        ribbon: true,
    };
    let bitmap = paint(&art, &look, Side::Front, &Pictures::default());
    let scale = look.scale;
    let at = |x: f32, y: f32| {
        let (r, _, b) = bitmap.rgb((x * scale) as usize, (y * scale) as usize);
        b > 200 && r < 60
    };
    let right = look.page_width - RIBBON_RIGHT;
    let left = right - RIBBON_WIDTH;
    assert!(at(left + 1.0, 1.0) && at(right - 1.0, 1.0));
    assert!(!at(left - 2.0, 1.0) && !at(right + 2.0, 1.0));
    assert!(at(left + 1.0, RIBBON_HEIGHT - 2.0));
    assert!(at(right - 1.0, RIBBON_HEIGHT - 2.0));
    assert!(!at(left + RIBBON_WIDTH / 2.0, RIBBON_HEIGHT - 2.0));
    assert!(!at(left + 1.0, RIBBON_HEIGHT + 2.0));
}

#[test]
fn a_page_picture_has_paper_ink_and_marks_where_the_page_has_them() {
    let page = page();
    let marks = [(
        Rect {
            x: 100.0,
            y: 40.0,
            width: 40.0,
            height: 20.0,
        },
        gpui::Hsla::from(gpui::rgb(0xf59ac0)),
    )];
    let art = PageArt {
        page: Some(&page),
        marks: &marks,
        notes: &[],
        head: None,
        number: Some(7),
        spine: None,
        ribbon: false,
    };
    let bitmap = paint(&art, &look(), Side::Front, &Pictures::default());
    assert_eq!((bitmap.width, bitmap.height), (400, 240));
    assert_eq!(bitmap.rgb(2, 2), (0xfb, 0xfa, 0xf7));
    let ink = darkness(&bitmap, 40, 200, 40, 72);
    let blank = darkness(&bitmap, 220, 380, 40, 72);
    assert!(ink > 100 * 765, "{ink}");
    assert_eq!(blank, 0);
    let (r, g, b) = bitmap.rgb(250, 130);
    assert!(r > 0xe0 && b > 0xa0 && g < 0xb0, "{r} {g} {b}");
    assert!(darkness(&bitmap, 0, 400, 200, 240) > 0);
}

#[test]
fn a_page_picture_spaces_its_letters_as_the_page_does() {
    let page = page();
    let art = PageArt {
        page: Some(&page),
        marks: &[],
        notes: &[],
        head: None,
        number: None,
        spine: None,
        ribbon: false,
    };
    let right_edge = |look: &PageLook| {
        let bitmap = paint(&art, look, Side::Front, &Pictures::default());
        (40..400)
            .rev()
            .find(|&x| darkness(&bitmap, x, x + 1, 40, 72) > 0)
            .unwrap()
    };
    let plain = right_edge(&look());
    let spaced = right_edge(&PageLook {
        spacing: Spacing {
            letter: 0.2,
            word: 0.0,
        },
        ..look()
    });
    let moved = spaced as f32 - plain as f32;
    assert!(
        (moved - 19.2).abs() <= 2.0,
        "the last letter moved by {moved}"
    );
}

#[test]
fn a_page_picture_draws_the_note_mark_after_the_text_in_the_muted_ink() {
    let page = page();
    let notes = [Rect {
        x: 60.0,
        y: 1.0,
        width: 12.0,
        height: 12.0,
    }];
    let art = PageArt {
        page: Some(&page),
        marks: &[],
        notes: &notes,
        head: None,
        number: None,
        spine: None,
        ribbon: false,
    };
    let bitmap = paint(&art, &look(), Side::Front, &Pictures::default());
    assert!(darkness(&bitmap, 160, 184, 42, 66) > 0);
    assert_eq!(
        darkness(&bitmap, 168, 176, 49, 57),
        0,
        "the mark is an outline, as the icon of the page is"
    );
    let darkest = (160..184)
        .flat_map(|x| (42..66).map(move |y| (x, y)))
        .map(|(x, y)| {
            let (r, g, b) = bitmap.rgb(x, y);
            r as u32 + g as u32 + b as u32
        })
        .min()
        .unwrap();
    assert!(darkest >= 0x8a + 0x85 + 0x7b - 12, "{darkest}");
    assert!(darkness(&bitmap, 40, 140, 40, 80) > 0);
}

#[test]
fn the_back_of_a_sheet_is_the_page_mirrored_with_faint_ink() {
    let page = page();
    let art = PageArt {
        page: Some(&page),
        marks: &[],
        notes: &[],
        head: None,
        number: None,
        spine: None,
        ribbon: false,
    };
    let front = paint(&art, &look(), Side::Front, &Pictures::default());
    let back = paint(&art, &look(), Side::Back, &Pictures::default());
    let front_ink = darkness(&front, 40, 200, 40, 72);
    let back_ink = darkness(&back, 200, 360, 40, 72);
    assert_eq!(darkness(&back, 40, 200, 40, 72), 0);
    assert!(back_ink > 0);
    assert!(back_ink * 4 < front_ink, "{back_ink} {front_ink}");
}

#[test]
fn a_picture_draws_in_its_rectangle_and_faintly_mirrored_on_the_back() {
    let dir = std::env::temp_dir().join(format!("ryn-picture-rect-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("blue.png");
    image::RgbaImage::from_pixel(80, 40, image::Rgba([10, 120, 200, 255]))
        .save(&path)
        .unwrap();
    let page = Page {
        images: vec![ryn_view::reader::layout::PlacedImage {
            path,
            rect: Rect {
                x: 100.0,
                y: 40.0,
                width: 40.0,
                height: 20.0,
            },
            offset: 0,
            alt: None,
            link: None,
            in_line: false,
            natural: None,
        }],
        ..Page::default()
    };
    let art = PageArt {
        page: Some(&page),
        marks: &[],
        notes: &[],
        head: None,
        number: None,
        spine: None,
        ribbon: false,
    };
    let pictures = Pictures::default();
    let near = |(r, g, b): (u8, u8, u8), (er, eg, eb): (f32, f32, f32)| {
        (r as f32 - er).abs() <= 3.0 && (g as f32 - eg).abs() <= 3.0 && (b as f32 - eb).abs() <= 3.0
    };
    let front = paint(&art, &look(), Side::Front, &pictures);
    let (inside, outside) = (front.rgb(280, 140), front.rgb(230, 140));
    assert!(near(inside, (10.0, 120.0, 200.0)), "{inside:?}");
    assert_eq!(outside, (0xfb, 0xfa, 0xf7));
    assert_eq!(front.rgb(280, 115), (0xfb, 0xfa, 0xf7));
    let back = paint(&art, &look(), Side::Back, &pictures);
    let faint = |ink: f32, paper: f32| paper + (ink - paper) * 0.14;
    let shown = back.rgb(400 - 280, 140);
    let expected = (faint(10.0, 251.0), faint(120.0, 250.0), faint(200.0, 247.0));
    assert!(near(shown, expected), "{shown:?} {expected:?}");
    assert_eq!(back.rgb(280, 140), (0xfb, 0xfa, 0xf7));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_page_picture_paints_on_another_thread() {
    let pictures = std::sync::Arc::new(Pictures::default());
    let art = OwnedArt {
        page: Some(Arc::new(page())),
        marks: Vec::new(),
        notes: Vec::new(),
        head: Some("Chapter".into()),
        number: Some(3),
        spine: Some(Spine::Left),
        ribbon: false,
    };
    let here = paint(&art.art(), &look(), Side::Front, &pictures);
    let shared = pictures.clone();
    let there = std::thread::spawn(move || paint(&art.art(), &look(), Side::Front, &shared))
        .join()
        .unwrap();
    assert_eq!(here.bytes, there.bytes);
}

#[test]
fn a_picture_is_decoded_at_the_size_that_the_page_draws_it() {
    let dir = std::env::temp_dir().join(format!("ryn-pictures-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("wide.png");
    image::RgbaImage::from_pixel(400, 300, image::Rgba([10, 20, 30, 255]))
        .save(&path)
        .unwrap();
    let pictures = Pictures::default();
    let small = pictures.get(&path, 100, 100).unwrap();
    assert_eq!((small.width(), small.height()), (100, 75));
    let large = pictures.get(&path, 1000, 1000).unwrap();
    assert_eq!((large.width(), large.height()), (400, 300));
    pictures.get(&path, 100, 100).unwrap();
    assert_eq!(pictures.len(), 2);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_read_through_a_book_of_pictures_keeps_only_the_last_pictures() {
    let dir = std::env::temp_dir().join(format!("ryn-many-pictures-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let pictures = Pictures::default();
    let paths: Vec<_> = (0..60).map(|n| dir.join(format!("{n}.png"))).collect();
    for path in &paths {
        image::RgbaImage::from_pixel(4, 6, image::Rgba([10, 20, 30, 255]))
            .save(path)
            .unwrap();
        assert!(pictures.get(path, 100, 100).is_some());
        assert!(pictures.get(path, 100, 100).is_some());
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        pictures.len() <= 24,
        "{} pictures in memory",
        pictures.len()
    );
    let last = paths.last().unwrap();
    assert!(
        pictures.get(last, 100, 100).is_some(),
        "the last one is kept"
    );
}

#[test]
fn the_paint_measure_measures_with_the_faces_of_the_painter() {
    use ryn_view::reader::layout::Measure;
    let measure = PaintMeasure::new(FAMILY);
    let font = FragmentFont::default();
    let one = measure.width("a", font, 19.0);
    let two = measure.width("ab", font, 19.0);
    assert!(one > 0.0 && two > one, "the widths grow: {one}, {two}");
    assert_eq!(measure.x_for_char("ab", font, 19.0, 1), one);
    assert_eq!(measure.x_for_char("ab", font, 19.0, 2), two);
    assert_eq!(measure.char_at_x("ab", font, 19.0, one + 0.1), 1);
    assert_eq!(measure.char_at_x("ab", font, 19.0, two + 5.0), 2);
    let (ascent, descent) = measure.metrics(font, 19.0);
    assert!(ascent > descent && descent > 0.0, "{ascent}, {descent}");
}

#[test]
fn a_scaled_picture_has_no_fringe_of_its_transparent_pixels() {
    let white = image::LumaA([255u8, 255]);
    let clear = image::LumaA([0u8, 0]);
    let stroke =
        image::GrayAlphaImage::from_fn(4, 1, |x, _| if x % 2 == 0 { white } else { clear });
    let small = scaled(image::DynamicImage::ImageLumaA8(stroke), 2, 1);
    for pixel in small.pixels() {
        let [r, g, b, a] = pixel.0;
        assert!(a > 0 && a < 255, "{:?}", pixel.0);
        assert_eq!([r, g, b], [255, 255, 255]);
    }
}

#[test]
fn a_page_picture_shows_an_svg_and_a_picture_whose_name_has_no_extension() {
    let dir = std::env::temp_dir().join(format!("ryn-picture-kinds-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let svg = dir.join("fig.svg");
    // Not UI text: an SVG whose right half is half transparent.
    let markup = r##"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"><path fill="#ff0000" d="M0 0h40v40H0z"/><path fill="#ff0000" fill-opacity="0.5" d="M40 0h40v40H40z"/></svg>"##;
    std::fs::write(&svg, markup).unwrap();
    let png = dir.join("fig");
    image::RgbaImage::from_fn(80, 40, |x, _| {
        image::Rgba([255, 0, 0, if x < 40 { 255 } else { 128 }])
    })
    .save_with_format(&png, image::ImageFormat::Png)
    .unwrap();
    for path in [svg, png] {
        let name = path.display().to_string();
        let page = Page {
            images: vec![ryn_view::reader::layout::PlacedImage {
                path,
                rect: Rect {
                    x: 40.0,
                    y: 20.0,
                    width: 80.0,
                    height: 40.0,
                },
                offset: 0,
                alt: None,
                link: None,
                in_line: false,
                natural: None,
            }],
            ..Page::default()
        };
        let art = PageArt {
            page: Some(&page),
            marks: &[],
            notes: &[],
            head: None,
            number: None,
            spine: None,
            ribbon: false,
        };
        let bitmap = paint(&art, &look(), Side::Front, &Pictures::default());
        let opaque = bitmap.rgb(160, 120);
        assert_eq!(opaque, (255, 0, 0), "{name}");
        let (r, g, b) = bitmap.rgb(240, 120);
        assert!(
            r >= 250 && (120..=130).contains(&g) && (120..=130).contains(&b),
            "{name}: {:?}",
            (r, g, b)
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

struct CountingCanvas {
    measured: usize,
    drawn: String,
}

impl Canvas for CountingCanvas {
    type Font = ();

    fn new(_: f32, _: Option<f32>, _: usize, _: usize) -> Self {
        CountingCanvas {
            measured: 0,
            drawn: String::new(),
        }
    }

    fn font(&mut self, _: &str, _: FragmentFont, _: f32) -> Option<()> {
        Some(())
    }

    fn fill(&mut self, _: Hsla, _: f32, _: f32, _: f32, _: f32) {}

    fn stroke(&mut self, _: Hsla, _: f64, _: &[PathStep]) {}

    fn fill_path(&mut self, _: Hsla, _: &[PathStep]) {}

    fn text(&mut self, text: &str, _: &(), _: Hsla, _: (f32, f32), _: &[(usize, f32)]) {
        self.drawn = text.to_owned();
    }

    fn bounds(&mut self, text: &str, _: &()) -> LineBounds {
        self.measured += 1;
        LineBounds {
            width: text.chars().count() as f32,
            ascent: 8.0,
            descent: 2.0,
        }
    }

    fn image(&mut self, _: &Image, _: f32, _: f32, _: f32, _: f32, _: Option<f32>) {}

    fn into_bytes(self) -> Vec<u8> {
        Vec::new()
    }
}

#[test]
fn a_very_long_running_head_is_cut_with_few_measures() {
    let look = look();
    let mut painter = Painter {
        canvas: CountingCanvas::new(1.0, None, 1, 1),
        look: &look,
        side: Side::Front,
        pictures: &Pictures::default(),
    };
    painter.folio(&"a".repeat(20_000), look.head_top, look.head_height);
    let column = (look.page_width - 2.0 * look.margin_x) as usize;
    assert_eq!(painter.canvas.drawn, format!("{}…", "a".repeat(column - 1)));
    let measured = painter.canvas.measured;
    assert!(measured <= 40, "{measured} measures");
}
