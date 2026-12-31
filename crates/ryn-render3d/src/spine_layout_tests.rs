use super::*;

#[test]
fn the_seeds_give_every_mark_and_a_mark_does_not_depend_on_its_size() {
    let kind = |seed: u8, w: f64, h: f64| MarkShape::of(seed, w, h).kind;
    for seed in 0..=255u8 {
        assert_eq!(kind(seed, 4.0, 4.0), kind(seed, 10.0, 20.0), "seed {seed}");
    }
    for mark in [
        MarkKind::Circle,
        MarkKind::Diamond,
        MarkKind::Square,
        MarkKind::Triangle,
    ] {
        assert!((0..=255u8).any(|s| kind(s, 1.0, 1.0) == mark), "{mark:?}");
    }
}

#[test]
fn the_apex_of_a_triangle_points_to_the_head_in_both_directions_of_y() {
    let mark = MarkShape {
        kind: MarkKind::Triangle,
        w: 10.0,
        h: 10.0,
    };
    for up in [1.0, -1.0] {
        let corners = mark.corners(100.0, 200.0, up);
        let [left, apex, right] = corners[..] else {
            panic!("{corners:?}");
        };
        assert_eq!(apex.0, 100.0, "the apex is in the middle: {corners:?}");
        assert_eq!((left.0, right.0), (95.0, 105.0), "the base: {corners:?}");
        assert_eq!(left.1, right.1, "the base is level: {corners:?}");
        assert!((apex.1 - 200.0) * up > 0.0, "up {up}: {corners:?}");
        assert!((left.1 - 200.0) * up < 0.0, "up {up}: {corners:?}");
        let height = (apex.1 - left.1).abs();
        assert!((5.0..=10.0).contains(&height), "in its box: {corners:?}");
    }
}

#[test]
fn a_square_mark_is_a_little_smaller_than_the_box_of_a_circle() {
    let of = |kind| {
        MarkShape {
            kind,
            w: 10.0,
            h: 20.0,
        }
        .rect(100.0, 200.0)
    };
    assert_eq!(of(MarkKind::Circle), (95.0, 190.0, 10.0, 20.0));
    let (x, y, w, h) = of(MarkKind::Square);
    assert_eq!((x + w / 2.0, y + h / 2.0), (100.0, 200.0), "the centre");
    assert!((7.0..10.0).contains(&w), "the width {w} beside 10");
    assert!((14.0..20.0).contains(&h), "the height {h} beside 20");
}

#[derive(Default)]
struct Chars {
    size: (f64, f64),
    drawn: Vec<Drawn>,
}

#[derive(Clone, Debug)]
struct CharsLine {
    text: String,
    size: f64,
}

/// `x` counts from the middle of the spine or the page, `y` from its start.
#[derive(Debug)]
struct Drawn {
    text: String,
    x: (f64, f64),
    y: (f64, f64),
}

const CAP: f64 = 0.7;

fn around(middle: f64, length: f64) -> (f64, f64) {
    (middle - length / 2.0, middle + length / 2.0)
}

impl Chars {
    fn new(w: f64, h: f64) -> Chars {
        Chars {
            size: (w, h),
            drawn: Vec::new(),
        }
    }

    fn draw(&mut self, text: &str, x: (f64, f64), y: (f64, f64)) {
        let text = text.to_string();
        self.drawn.push(Drawn { text, x, y });
    }

    fn check_room(&self, x: f64, y: (f64, f64), case: &str) {
        for (i, a) in self.drawn.iter().enumerate() {
            assert!(
                a.x.0 >= -x - 1e-6 && a.x.1 <= x + 1e-6,
                "{case}: {a:?} is wider than ±{x}"
            );
            assert!(
                a.y.0 >= y.0 - 1e-6 && a.y.1 <= y.1 + 1e-6,
                "{case}: {a:?} is not between {y:?}"
            );
            for b in &self.drawn[..i] {
                let apart = |a: (f64, f64), b: (f64, f64)| a.1 <= b.0 + 1e-6 || b.1 <= a.0 + 1e-6;
                assert!(
                    apart(a.x, b.x) || apart(a.y, b.y),
                    "{case}: {a:?} covers {b:?}"
                );
            }
        }
    }
}

impl TextLine for CharsLine {
    fn width(&self) -> f64 {
        self.text.chars().count() as f64 * self.size
    }
}

impl TextEngine for Chars {
    type Face = ();
    type Line = CharsLine;

    fn line(&mut self, _: &(), size: f64, text: &str, _: f64) -> CharsLine {
        let text = text.to_string();
        CharsLine { text, size }
    }

    fn cap_ratio(&self, _: &()) -> f64 {
        CAP
    }
}

impl SpineSurface for Chars {
    fn vertical(&mut self, line: &CharsLine, along: f64, across: f64) {
        let x = around(across, line.size * CAP);
        self.draw(&line.text, x, (along, along + line.width()));
    }

    fn horizontal(&mut self, line: &CharsLine, y: f64) {
        let x = around(0.0, line.width());
        self.draw(&line.text, x, around(y, line.size * CAP));
    }

    fn mark(&mut self, shape: MarkShape, x: f64, y: f64) {
        let x = around(x - self.size.0 / 2.0, shape.w);
        self.draw("a mark", x, around(y, shape.h));
    }
}

impl PageSurface for Chars {
    fn background(&mut self, _: [f64; 3]) {}

    fn ink(&mut self, _: [f64; 3]) {}

    fn stroke_rect(&mut self, _: f64, _: f64, _: f64, _: f64, _: f64) {}

    fn text_under(&mut self, line: &CharsLine, x: f64, y: f64) {
        let x = x - self.size.0 / 2.0;
        self.draw(&line.text, (x, x + line.width()), (y, y + line.size * CAP));
    }

    fn text_over_foot(&mut self, line: &CharsLine, x: f64, y: f64) {
        let y = self.size.1 - y - line.size * CAP;
        self.text_under(line, x, y);
    }

    fn rule(&mut self, length: f64, y: f64, thickness: f64) {
        self.draw("a rule", around(0.0, length), around(y, thickness));
    }

    fn mark(&mut self, shape: MarkShape, y: f64) {
        let y = self.size.1 - y;
        self.draw("a mark", around(0.0, shape.w), around(y, shape.h));
    }
}

const FACES: FaceTable<()> = FaceTable {
    serif: (),
    serif_bold: (),
    serif_regular: (),
    sans: (),
    system: [const { Vec::new() }; 4],
};

fn styles_of_each_layout() -> Vec<SpineStyle> {
    let mut styles = Vec::new();
    for layout in [
        SpineLayout::Classic,
        SpineLayout::AuthorFirst,
        SpineLayout::BigAuthor,
        SpineLayout::Literary,
        SpineLayout::Stacked,
    ] {
        for with_mark in [false, true] {
            let style = (0..=255u8)
                .map(|seed| SpineStyle {
                    seed,
                    ..SpineStyle::default()
                })
                .find(|&s| spine_layout(s, 40.0) == layout && (rand(s.seed, 9) < 0.35) == with_mark)
                .unwrap_or_else(|| panic!("no seed for {layout:?}, mark {with_mark}"));
            styles.push(style);
        }
    }
    styles
}

/// In mm from the head and from the tail, on a spine of 200 mm: where the bands that `spine_bands` of
/// `shaders/scene.metal` draws there end. Of the raised bands, only the first one counts.
const ROOM_OF_BANDS: [(Bands, f64, f64); 6] = [
    (Bands::None, 0.0, 0.0),
    (Bands::Lines, 14.0, 14.0),
    (Bands::Head, 30.0, 0.0),
    (Bands::HeadTail, 22.0, 22.0),
    (Bands::Raised, 42.7, 0.0),
    (Bands::Tail, 0.0, 28.0),
];

#[test]
fn a_surname_of_each_length_has_a_layout_on_each_spine() {
    const H: f64 = 200.0;
    let styles = styles_of_each_layout();
    for (bands, head, tail) in ROOM_OF_BANDS {
        for style in &styles {
            let style = SpineStyle { bands, ..*style };
            for w in [5.0, 13.0, 18.0, 28.0, 40.0] {
                for chars in [0, 7, 30, 60] {
                    let text = SpineText {
                        title: "The Left Hand of Darkness".into(),
                        surname: "x".repeat(chars),
                        series_number: Some("3".into()),
                        ..SpineText::default()
                    };
                    let mut spine = Chars::new(w, H);
                    spine_text(&mut spine, &FACES, &text, style, (w, H), (1.0, 1.0));
                    let case = format!("{bands:?}, seed {}, {w} mm, {chars} letters", style.seed);
                    let title = |d: &Drawn| d.text.to_lowercase().starts_with("the");
                    assert!(spine.drawn.iter().any(title), "{case}: {:?}", spine.drawn);
                    spine.check_room(w / 2.0, (head, H - tail), &case);
                    for d in &spine.drawn {
                        let shown = d.text.to_lowercase().matches('x').count();
                        let whole = shown == 0 || shown == chars;
                        assert!(whole || d.text.ends_with('…'), "{case}: {d:?} is cut");
                    }
                }
            }
        }
    }
}

#[test]
fn a_book_opens_on_a_title_page_or_on_a_half_title() {
    let text = SpineText {
        title: "The Left Hand of Darkness".into(),
        surname: "Le Guin".into(),
        author: "Ursula K. Le Guin".into(),
        ..SpineText::default()
    };
    let (w, h) = (512.0, 770.0);
    let mut title_pages = 0;
    for seed in 0..=255u8 {
        let style = SpineStyle {
            seed,
            ..SpineStyle::default()
        };
        let mut page = Chars::new(w, h);
        title_page_text(&mut page, &FACES, &text, style, (w, h));
        let case = format!("seed {seed}");
        page.check_room(w * 0.38, (h * 0.15, h * 0.95), &case);
        for d in &page.drawn {
            assert!((d.x.0 + d.x.1).abs() < 1e-6, "{case}: {d:?} is not centred");
        }
        let texts: Vec<&str> = page.drawn.iter().map(|d| &*d.text).collect();
        let title = texts.iter().take_while(|t| !t.starts_with("a ")).count();
        assert_eq!(texts[..title].join(" "), text.title, "{case}");
        match texts[title..] {
            [] => {}
            ["a rule", "URSULA K. LE GUIN", "a mark"] => title_pages += 1,
            _ => panic!("{case}: {texts:?}"),
        }
    }
    assert!((128..256).contains(&title_pages), "{title_pages} of 256");
}

#[test]
fn a_book_without_a_picture_has_a_cover_with_its_title_over_its_author() {
    let (w, h) = (512.0, 770.0);
    for (title, author, expected) in [
        ("Dune", "Frank Herbert", vec!["Dune", "FRANK HERBERT"]),
        (
            "The Left Hand of Darkness",
            "",
            vec!["The", "Left", "Hand of", "Darkness", "LE GUIN"],
        ),
    ] {
        let text = SpineText {
            title: title.into(),
            surname: "Le Guin".into(),
            author: author.into(),
            ..SpineText::default()
        };
        let mut cover = Chars::new(w, h);
        let colors = ([0.1; 3], [0.8; 3]);
        cover_text(
            &mut cover,
            &FACES,
            &text,
            SpineStyle::default(),
            colors,
            (w, h),
        );
        let texts: Vec<&str> = cover.drawn.iter().map(|d| &*d.text).collect();
        assert_eq!(texts, expected);
        cover.check_room(w * 0.4, (h * 0.1, h * 0.9), title);
        for d in &cover.drawn {
            assert!((d.x.0 + d.x.1).abs() < 1e-6, "{d:?} is not centred");
        }
        for pair in cover.drawn.windows(2) {
            assert!(pair[0].y.1 < pair[1].y.0, "{pair:?}");
        }
    }
}

#[test]
fn a_title_wraps_at_its_spaces() {
    let lines = wrap(
        &mut Chars::default(),
        &(),
        1.0,
        "The Moon and Sixpence",
        0.0,
        10.0,
    );
    assert_eq!(lines, ["The Moon", "and", "Sixpence"]);
}

#[test]
fn a_japanese_title_wraps_between_its_characters() {
    let lines = wrap(&mut Chars::default(), &(), 1.0, "吾輩は猫である", 0.0, 4.0);
    assert_eq!(lines, ["吾輩は猫", "である"]);
    let lines = wrap(&mut Chars::default(), &(), 1.0, "あいう「猫」", 0.0, 4.0);
    assert_eq!(lines, ["あいう", "「猫」"]);
    let lines = wrap(&mut Chars::default(), &(), 1.0, "채식주의자 한강", 0.0, 6.0);
    assert_eq!(lines, ["채식주의자", "한강"]);
}

#[test]
fn a_japanese_title_splits_into_two_lines_between_its_characters() {
    assert_eq!(
        two_lines("吾輩は猫である"),
        Some(("吾輩は".to_owned(), "猫である".to_owned()))
    );
    assert_eq!(
        two_lines("The Moon and Sixpence"),
        Some(("The Moon".to_owned(), "and Sixpence".to_owned()))
    );
    assert_eq!(two_lines("Middlemarch"), None);
}
