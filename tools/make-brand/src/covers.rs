use std::path::Path;

use crate::raster;
use crate::svg::{num, svg};
use crate::wordmark::outline;

pub const FOLDER: &str = "design/quire/covers";
pub const FONT_FOLDER: &str = "crates/ryn-ui/assets/fonts";

const W: f64 = 100.0;
const H: f64 = 150.0;
const PX: (u32, u32) = (480, 720);
const QUALITY: u8 = 86;

const TOP: f64 = 14.0;
const SIDE: f64 = 9.0;
const BOTTOM: f64 = 11.0;

const TITLE: f64 = 17.0;
const AUTHOR: f64 = 6.6;
const AUTHOR_TRACKING: f64 = 0.12;

#[derive(Clone, Copy)]
enum Art {
    Frame,
    Volume(&'static str),
    Moon,
    Rings,
    Stripes,
    Dots,
    Arches,
    Discs,
    Waves,
    Rays,
    Stars,
    Bars,
    Island,
}

pub struct Cover {
    pub id: &'static str,
    title: &'static [&'static str],
    author: &'static [&'static str],
    ground: &'static str,
    ink: &'static str,
    art: Art,
}

const TROLLOPE: &[&str] = &["Anthony Trollope"];
const LE_GUIN: &[&str] = &["Ursula K. Le Guin"];

pub const COVERS: [Cover; 28] = [
    Cover {
        id: "9b44e71b3afd349252d784403214dea6",
        title: &["Middlemarch"],
        author: &["George Eliot"],
        ground: "#1f4d3a",
        ink: "#e2c26e",
        art: Art::Frame,
    },
    Cover {
        id: "0000f742168d09e111a122597f799205",
        title: &["Tomorrow,", "and Tomorrow,", "and Tomorrow"],
        author: &["Gabrielle Zevin"],
        ground: "#e9c46a",
        ink: "#1f3b47",
        art: Art::Discs,
    },
    Cover {
        id: "a85168fdd9dcfd63cdc01e1ed7807c93",
        title: &["பொன்னியின்", "செல்வன்"],
        author: &["Kalki", "Krishnamurthy"],
        ground: "#6e1530",
        ink: "#f3cfa8",
        art: Art::Waves,
    },
    Cover {
        id: "ee11d266856f27904ffe479b32ef46e8",
        title: &["Persuasion"],
        author: &["Jane Austen"],
        ground: "#2b3a67",
        ink: "#f0b6bc",
        art: Art::Dots,
    },
    Cover {
        id: "97b2cddc4bb4dfee750585f69f7bd3b6",
        title: &["Piranesi"],
        author: &["Susanna Clarke"],
        ground: "#dccfbb",
        ink: "#3a4560",
        art: Art::Arches,
    },
    Cover {
        id: "201323320a97fa8b93ee7db4918d7c88",
        title: &["Klara and", "the Sun"],
        author: &["Kazuo Ishiguro"],
        ground: "#1f3b47",
        ink: "#f2b84b",
        art: Art::Rays,
    },
    Cover {
        id: "98a746acd552474ada91c2659a1f9134",
        title: &["Frankenstein"],
        author: &["Mary Shelley"],
        ground: "#17181c",
        ink: "#a6d86e",
        art: Art::Stripes,
    },
    Cover {
        id: "62d184e5493d58aece6597d8d737633f",
        title: &["Project", "Hail Mary"],
        author: &["Andy Weir"],
        ground: "#131c44",
        ink: "#9fdcec",
        art: Art::Rings,
    },
    Cover {
        id: "47d662afef4b8d890b8c4fc2fc597db2",
        title: &["Station", "Eleven"],
        author: &["Emily St. John Mandel"],
        ground: "#2f6b5e",
        ink: "#f5d58a",
        art: Art::Stars,
    },
    Cover {
        id: "ad9e50c620ef9c68d15cca9b55e53f9c",
        title: &["Jane Eyre"],
        author: &["Charlotte Brontë"],
        ground: "#5a1f2c",
        ink: "#f4ead8",
        art: Art::Moon,
    },
    Cover {
        id: "262a5a6e78911767da324e1b53fe6016",
        title: &["The Remains", "of the Day"],
        author: &["Kazuo Ishiguro"],
        ground: "#f3e3cf",
        ink: "#7b3f2a",
        art: Art::Bars,
    },
    Cover {
        id: "a4d39055927b6c735802152afdaba8ea",
        title: &["The Warden"],
        author: TROLLOPE,
        ground: "#26323f",
        ink: "#e7b85b",
        art: Art::Volume("I"),
    },
    Cover {
        id: "e87d2c08db4842c22d454fbd703dd838",
        title: &["Barchester", "Towers"],
        author: TROLLOPE,
        ground: "#8c2f39",
        ink: "#f6dcc6",
        art: Art::Volume("II"),
    },
    Cover {
        id: "f1f85e1cc102324f7c878796bd5f3220",
        title: &["Doctor", "Thorne"],
        author: TROLLOPE,
        ground: "#2f5d50",
        ink: "#f5d58a",
        art: Art::Volume("III"),
    },
    Cover {
        id: "0f55f0cf5a2c1f1ac0d9cf0d19fd5606",
        title: &["The Small", "House at", "Allington"],
        author: TROLLOPE,
        ground: "#4a5a70",
        ink: "#e9edf2",
        art: Art::Volume("V"),
    },
    Cover {
        id: "1d80dc8f4cdafae151e7b84ce20f14f5",
        title: &["The Last", "Chronicle", "of Barset"],
        author: TROLLOPE,
        ground: "#5b3a6b",
        ink: "#ecd9c6",
        art: Art::Volume("VI"),
    },
    Cover {
        id: "d7203c66357f55a865aa9793f8da7802",
        title: &["A Wizard", "of Earthsea"],
        author: LE_GUIN,
        ground: "#1d4e89",
        ink: "#f1efe8",
        art: Art::Island,
    },
    Cover {
        id: "c322025677e53f79d4bc27fc6216b822",
        title: &["The Tombs", "of Atuan"],
        author: LE_GUIN,
        ground: "#3b2f2a",
        ink: "#e9a56b",
        art: Art::Island,
    },
    Cover {
        id: "38749d7a631861f54fff513a6920f937",
        title: &["The Farthest", "Shore"],
        author: LE_GUIN,
        ground: "#0e5560",
        ink: "#f2e6c9",
        art: Art::Island,
    },
    Cover {
        id: "111c23bf3d9f9a52cb92d3d6cfff5b61",
        title: &["The Harbour", "at Wexley"],
        author: &["Edith Marlowe"],
        ground: "#f0e4d2",
        ink: "#23506b",
        art: Art::Bars,
    },
    Cover {
        id: "1aac497b3c0c6eee82aeacadec940848",
        title: &["The Clocks", "of Lindau"],
        author: &["Konrad Weissmann"],
        ground: "#2c2a4a",
        ink: "#e8b98a",
        art: Art::Rings,
    },
    Cover {
        id: "ac7d9ff5235ee7d6a6720e9f8db44e5b",
        title: &["Letters from", "the High Pass"],
        author: &["Margaret Thornbury"],
        ground: "#7a3b2e",
        ink: "#f6d9a8",
        art: Art::Rays,
    },
    Cover {
        id: "e1635c2ece38a8e49fd773f2d056ff62",
        title: &["The Keeping", "of Bees"],
        author: &["Josiah Penhallow"],
        ground: "#e6b84c",
        ink: "#3a2a14",
        art: Art::Dots,
    },
    Cover {
        id: "b15829b707918550711ca0078fa1f4a8",
        title: &["The Voyage of", "the Constance"],
        author: &["Elias Rudd"],
        ground: "#17414a",
        ink: "#cfe6df",
        art: Art::Waves,
    },
    Cover {
        id: "2be4ec8eaba149b86ba6ca9e2a38c157",
        title: &["The Old", "Observatory"],
        author: &["Clara Winterbourne"],
        ground: "#1b2440",
        ink: "#dfe6f5",
        art: Art::Stars,
    },
    Cover {
        id: "7de796f754d662bee9075ba9011c35c8",
        title: &["The Miller’s", "Orchards"],
        author: &["Agnes Fairweather"],
        ground: "#dfe7d2",
        ink: "#7a2f2a",
        art: Art::Discs,
    },
    Cover {
        id: "7af7840d5472e049eecdb82ed483f4a5",
        title: &["Evenings", "at Thornby"],
        author: &["Augustus Pell"],
        ground: "#3a2340",
        ink: "#efe1c8",
        art: Art::Moon,
    },
    Cover {
        id: "6e05d8c113ef401e111ea727af032d17",
        title: &["The Grammar", "of Rivers"],
        author: &["Isidore Lacombe"],
        ground: "#cfdfe3",
        ink: "#1f4a5c",
        art: Art::Arches,
    },
];

pub struct Faces<'a> {
    title: rustybuzz::Face<'a>,
    author: rustybuzz::Face<'a>,
    tamil: rustybuzz::Face<'a>,
}

pub const FONTS: [&str; 3] = [
    "Literata-Medium.ttf",
    "Geist-SemiBold.ttf",
    "script-names/tamil.ttf",
];

impl<'a> Faces<'a> {
    pub fn new(data: &'a [Vec<u8>; 3]) -> Result<Faces<'a>, String> {
        let face = |i: usize| {
            rustybuzz::Face::from_slice(&data[i], 0)
                .ok_or_else(|| format!("{} does not load", FONTS[i]))
        };
        Ok(Faces {
            title: face(0)?,
            author: face(1)?,
            tamil: face(2)?,
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Align {
    Left,
    Middle,
}

struct Text {
    lines: Vec<(String, f64)>,
    cap: f64,
    lead: f64,
}

impl Text {
    fn new(
        face: &rustybuzz::Face<'_>,
        lines: &[String],
        most: f64,
        room: f64,
        tracking: f64,
        lead: f64,
    ) -> Text {
        let upm = f64::from(face.units_per_em());
        let width = |line: &str, size: f64, path: &mut String| {
            outline(
                face,
                line,
                size / upm,
                tracking * size,
                0.0,
                path,
                &mut None,
            ) - tracking * size
        };
        let widest = lines
            .iter()
            .map(|line| width(line, 1.0, &mut String::new()))
            .fold(0.0, f64::max);
        let size = if widest > 0.0 {
            most.min(room / widest)
        } else {
            most
        };
        let lines = lines
            .iter()
            .map(|line| {
                let mut path = String::new();
                let width = width(line, size, &mut path);
                (path, width)
            })
            .collect();
        // The Tamil face has no capitals: the height of its letters is near 0.7 em.
        let cap = face
            .capital_height()
            .map_or(0.7, |cap| f64::from(cap) / upm);
        Text {
            lines,
            cap: cap * size,
            lead: lead * size,
        }
    }

    fn height(&self) -> f64 {
        self.cap + self.lead * (self.lines.len().saturating_sub(1)) as f64
    }

    fn width(&self) -> f64 {
        self.lines.iter().map(|(_, w)| *w).fold(0.0, f64::max)
    }

    fn at(&self, x: f64, top: f64, align: Align, fill: &str) -> String {
        let mut out = String::new();
        for (i, (path, width)) in self.lines.iter().enumerate() {
            let left = match align {
                Align::Left => x,
                Align::Middle => x - width / 2.0,
            };
            let baseline = top + self.cap + self.lead * i as f64;
            out.push_str(&format!(
                "<path fill=\"{fill}\" transform=\"translate({} {})\" d=\"{path}\"/>",
                num(left),
                num(baseline)
            ));
        }
        out
    }
}

fn rect(x: f64, y: f64, w: f64, h: f64, attributes: &str) -> String {
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" {attributes}/>",
        num(x),
        num(y),
        num(w),
        num(h)
    )
}

fn disc(cx: f64, cy: f64, r: f64, attributes: &str) -> String {
    format!(
        "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" {attributes}/>",
        num(cx),
        num(cy),
        num(r)
    )
}

fn line(x1: f64, y1: f64, x2: f64, y2: f64, attributes: &str) -> String {
    format!(
        "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" {attributes}/>",
        num(x1),
        num(y1),
        num(x2),
        num(y2)
    )
}

fn arch(half: f64, top: f64, attributes: &str) -> String {
    let (left, right) = (W / 2.0 - half, W / 2.0 + half);
    format!(
        "<path d=\"M{} {H}V{}A{} {} 0 0 1 {} {}V{H}Z\" {attributes}/>",
        num(left),
        num(top + half),
        num(half),
        num(half),
        num(right),
        num(top + half)
    )
}

fn frame(ink: &str) -> String {
    format!(
        "<g fill=\"none\" stroke=\"{ink}\" opacity=\"0.85\">{}{}</g>",
        rect(5.0, 5.0, W - 10.0, H - 10.0, "stroke-width=\"0.9\""),
        rect(8.0, 8.0, W - 16.0, H - 16.0, "stroke-width=\"0.45\"")
    )
}

fn lozenge(x: f64, y: f64, r: f64, ink: &str) -> String {
    format!(
        "<path fill=\"{ink}\" d=\"M{} {}L{} {}L{} {}L{} {}Z\"/>",
        num(x),
        num(y - r),
        num(x + r),
        num(y),
        num(x),
        num(y + r),
        num(x - r),
        num(y)
    )
}

fn waves(top: f64, ink: &str) -> String {
    const STEP: f64 = 12.5;
    const ROW: f64 = 7.0;
    let mut out = format!(
        "<g fill=\"none\" stroke=\"{ink}\" stroke-width=\"0.9\" stroke-linecap=\"round\" opacity=\"0.9\">"
    );
    let mut y = top;
    let mut row = 0;
    while y < H + ROW {
        let mut x = if row % 2 == 0 { 0.0 } else { -STEP / 2.0 };
        let mut d = format!("M{} {}", num(x), num(y));
        while x < W {
            d.push_str(&format!(
                "Q{} {} {} {}",
                num(x + STEP / 2.0),
                num(y - ROW * 0.8),
                num(x + STEP),
                num(y)
            ));
            x += STEP;
        }
        out.push_str(&format!("<path d=\"{d}\"/>"));
        y += ROW;
        row += 1;
    }
    out.push_str("</g>");
    out
}

fn on_ground(text: &Text, x: f64, top: f64, ground: &str) -> String {
    rect(
        x - text.width() / 2.0 - 4.0,
        top - 3.2,
        text.width() + 8.0,
        text.height() + 6.4,
        &format!("fill=\"{ground}\""),
    )
}

struct Numbers(u32);

impl Numbers {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.0 >> 8) / f64::from(1u32 << 24)
    }
}

const ROOM: f64 = W - 2.0 * SIDE;
const MIDDLE: f64 = W / 2.0;
const FOOT: f64 = H - BOTTOM;

struct Page<'a> {
    ground: &'a str,
    ink: &'a str,
    faces: &'a Faces<'a>,
    title: Vec<String>,
    author: Vec<String>,
}

impl Page<'_> {
    fn title(&self, most: f64, room: f64) -> Text {
        let tamil = self
            .title
            .iter()
            .any(|line| line.chars().any(|c| ('\u{0b80}'..='\u{0bff}').contains(&c)));
        let face = if tamil {
            &self.faces.tamil
        } else {
            &self.faces.title
        };
        Text::new(face, &self.title, most, room, 0.0, 1.08)
    }

    fn author(&self, room: f64) -> Text {
        Text::new(
            &self.faces.author,
            &self.author,
            AUTHOR,
            room,
            AUTHOR_TRACKING,
            1.35,
        )
    }

    fn fill(&self) -> String {
        format!("fill=\"{}\"", self.ink)
    }

    fn text_at_the_foot(&self, title: &Text, author: &Text, gap: f64, align: Align) -> String {
        let x = match align {
            Align::Left => SIDE,
            Align::Middle => MIDDLE,
        };
        let author_top = FOOT - author.height();
        format!(
            "{}{}",
            author.at(x, author_top, align, self.ink),
            title.at(x, author_top - gap - title.height(), align, self.ink)
        )
    }

    fn text_at_the_head(
        &self,
        title: &Text,
        author: &Text,
        drop: f64,
        gap: f64,
        align: Align,
    ) -> String {
        let x = match align {
            Align::Left => SIDE,
            Align::Middle => MIDDLE,
        };
        format!(
            "{}{}",
            title.at(x, TOP + drop, align, self.ink),
            author.at(x, TOP + drop + title.height() + gap, align, self.ink)
        )
    }
}

fn framed(page: &Page<'_>, number: Option<&str>) -> String {
    let ink = page.ink;
    let (title, author) = (page.title(TITLE, W - 24.0), page.author(W - 24.0));
    let mut out = frame(ink);
    if let Some(number) = number {
        let number = Text::new(
            &page.faces.title,
            &[number.to_owned()],
            7.0,
            ROOM,
            0.08,
            1.0,
        );
        out.push_str(&number.at(MIDDLE, 17.0, Align::Middle, ink));
        out.push_str(&line(
            MIDDLE - 6.0,
            27.5,
            MIDDLE + 6.0,
            27.5,
            &format!("stroke=\"{ink}\" stroke-width=\"0.45\""),
        ));
        let top = 70.0 - title.height() / 2.0;
        out.push_str(&title.at(MIDDLE, top, Align::Middle, ink));
        out.push_str(&lozenge(MIDDLE, 118.0, 1.6, ink));
        out.push_str(&author.at(MIDDLE, 133.0 - author.height(), Align::Middle, ink));
    } else {
        let gap = 9.0;
        let all = title.height() + 2.0 * gap + author.height();
        let top = H / 2.0 - all / 2.0;
        out.push_str(&title.at(MIDDLE, top, Align::Middle, ink));
        out.push_str(&lozenge(MIDDLE, top + title.height() + gap, 1.6, ink));
        out.push_str(&author.at(MIDDLE, top + title.height() + 2.0 * gap, Align::Middle, ink));
    }
    out
}

fn moon(page: &Page<'_>) -> String {
    let (title, author) = (page.title(TITLE, ROOM), page.author(ROOM));
    let mut out = disc(
        MIDDLE,
        58.0,
        31.0,
        &format!("{} opacity=\"0.94\"", page.fill()),
    );
    for y in [58.0, 64.0, 70.0] {
        out.push_str(&line(
            0.0,
            y,
            W,
            y,
            &format!("stroke=\"{}\" stroke-width=\"0.8\"", page.ground),
        ));
    }
    out.push_str(&page.text_at_the_foot(&title, &author, 7.0, Align::Middle));
    out
}

fn rings(page: &Page<'_>) -> String {
    let (ground, ink) = (page.ground, page.ink);
    let (title, author) = (page.title(TITLE, ROOM - 8.0), page.author(ROOM));
    let (cx, cy) = (MIDDLE, 92.0);
    let mut out =
        format!("<g fill=\"none\" stroke=\"{ink}\" stroke-width=\"0.7\" opacity=\"0.42\">");
    for n in 1..=22 {
        out.push_str(&disc(cx, cy, 5.8 * f64::from(n), ""));
    }
    out.push_str("</g>");
    out.push_str(&disc(cx, cy, 3.2, &page.fill()));
    let turn = -0.62_f64;
    out.push_str(&disc(
        cx + 23.2 * turn.cos(),
        cy + 23.2 * turn.sin(),
        1.9,
        &page.fill(),
    ));
    out.push_str(&rect(
        MIDDLE - title.width() / 2.0 - 4.0,
        TOP - 3.5,
        title.width() + 8.0,
        title.height() + 9.5,
        &format!("fill=\"{ground}\""),
    ));
    out.push_str(&title.at(MIDDLE, TOP, Align::Middle, ink));
    out.push_str(&on_ground(&author, MIDDLE, FOOT - author.height(), ground));
    out.push_str(&author.at(MIDDLE, FOOT - author.height(), Align::Middle, ink));
    out
}

fn stripes(page: &Page<'_>) -> String {
    let (ground, ink) = (page.ground, page.ink);
    let (title, author) = (page.title(TITLE, ROOM), page.author(ROOM));
    let mut out = format!("<g stroke=\"{ink}\" stroke-width=\"1.5\" opacity=\"0.45\">");
    let mut x = -H;
    while x < W {
        out.push_str(&line(x, H, x + H, 0.0, ""));
        x += 8.5;
    }
    out.push_str("</g>");
    let pad = 6.5;
    let top = 44.0;
    out.push_str(&rect(
        0.0,
        top,
        W,
        title.height() + 2.0 * pad,
        &format!("fill=\"{ground}\""),
    ));
    for y in [top, top + title.height() + 2.0 * pad] {
        out.push_str(&line(
            0.0,
            y,
            W,
            y,
            &format!("stroke=\"{ink}\" stroke-width=\"0.7\""),
        ));
    }
    out.push_str(&title.at(MIDDLE, top + pad, Align::Middle, ink));
    let author_top = FOOT - author.height();
    out.push_str(&on_ground(&author, MIDDLE, author_top, ground));
    out.push_str(&author.at(MIDDLE, author_top, Align::Middle, ink));
    out
}

fn dots(page: &Page<'_>) -> String {
    let (title, author) = (page.title(TITLE, ROOM), page.author(ROOM));
    let (full, none) = (0.3 * H, 0.7 * H);
    let mut out = format!("<g {}>", page.fill());
    let mut y = 6.5;
    while y < none {
        let strength = 0.6 * ((none - y) / (none - full)).clamp(0.0, 1.0);
        let mut x = 5.0;
        while x < W {
            out.push_str(&disc(x, y, 1.15, &format!("opacity=\"{}\"", num(strength))));
            x += 9.0;
        }
        y += 9.0;
    }
    out.push_str("</g>");
    out.push_str(&page.text_at_the_foot(&title, &author, 7.0, Align::Left));
    out
}

fn arches(page: &Page<'_>) -> String {
    let (ground, ink) = (page.ground, page.ink);
    let (title, author) = (page.title(TITLE, ROOM), page.author(ROOM));
    let mut out = String::new();
    for (half, top, fill, strength) in [
        (36.0, 56.0, ink, 1.0),
        (29.0, 63.0, ground, 1.0),
        (22.0, 72.0, ink, 0.72),
        (15.5, 80.0, ground, 1.0),
        (9.0, 91.0, ink, 0.45),
    ] {
        out.push_str(&arch(
            half,
            top,
            &format!("fill=\"{fill}\" opacity=\"{}\"", num(strength)),
        ));
    }
    out.push_str(&page.text_at_the_head(&title, &author, 0.0, 7.0, Align::Middle));
    out
}

fn discs(page: &Page<'_>) -> String {
    let (title, author) = (page.title(13.0, ROOM), page.author(ROOM));
    let mut out = String::new();
    for (x, strength) in [(27.0, 0.28), (50.0, 0.58), (73.0, 1.0)] {
        out.push_str(&disc(
            x,
            112.0,
            17.0,
            &format!("{} opacity=\"{}\"", page.fill(), num(strength)),
        ));
    }
    out.push_str(&page.text_at_the_head(&title, &author, 0.0, 8.0, Align::Left));
    out
}

fn sea(page: &Page<'_>) -> String {
    let (title, author) = (page.title(TITLE, ROOM), page.author(ROOM));
    let mut out = waves(96.0, page.ink);
    out.push_str(&page.text_at_the_head(&title, &author, 3.0, 10.0, Align::Middle));
    out
}

fn rays(page: &Page<'_>) -> String {
    let (title, author) = (page.title(15.0, ROOM), page.author(ROOM));
    let (cx, cy) = (66.0, 44.0);
    let mut out = format!(
        "<g stroke=\"{}\" stroke-width=\"0.6\" stroke-linecap=\"round\" opacity=\"0.6\">",
        page.ink
    );
    for n in 0..32 {
        let turn = std::f64::consts::TAU * f64::from(n) / 32.0;
        let (dx, dy) = (turn.cos(), turn.sin());
        let reach = if dy > 0.25 { 44.0 } else { 190.0 };
        out.push_str(&line(
            cx + 20.0 * dx,
            cy + 20.0 * dy,
            cx + reach * dx,
            cy + reach * dy,
            "",
        ));
    }
    out.push_str("</g>");
    out.push_str(&disc(cx, cy, 14.0, &page.fill()));
    out.push_str(&page.text_at_the_foot(&title, &author, 7.0, Align::Left));
    out
}

fn stars(page: &Page<'_>) -> String {
    let ink = page.ink;
    let (title, author) = (page.title(TITLE, ROOM), page.author(ROOM));
    let horizon = 84.0;
    let mut numbers = Numbers(11);
    let mut out = format!("<g {}>", page.fill());
    for _ in 0..46 {
        let x = 6.0 + 88.0 * numbers.next();
        let y = 8.0 + (horizon - 16.0) * numbers.next();
        let r = 0.35 + 0.75 * numbers.next();
        let strength = 0.55 + 0.45 * numbers.next();
        out.push_str(&disc(x, y, r, &format!("opacity=\"{}\"", num(strength))));
    }
    out.push_str("</g>");
    out.push_str(&line(
        0.0,
        horizon,
        W,
        horizon,
        &format!("stroke=\"{ink}\" stroke-width=\"0.8\""),
    ));
    out.push_str(&line(
        0.0,
        horizon + 2.6,
        W,
        horizon + 2.6,
        &format!("stroke=\"{ink}\" stroke-width=\"0.35\" opacity=\"0.7\""),
    ));
    out.push_str(&page.text_at_the_foot(&title, &author, 8.0, Align::Middle));
    out
}

fn bars(page: &Page<'_>) -> String {
    let (title, author) = (page.title(14.5, ROOM), page.author(ROOM));
    let horizon = 92.0;
    let mut out = format!(
        "<path {} d=\"M{} {}A22 22 0 0 1 {} {}Z\"/>",
        page.fill(),
        num(MIDDLE - 22.0),
        num(horizon),
        num(MIDDLE + 22.0),
        num(horizon)
    );
    let mut y = horizon + 3.0;
    for height in [1.0, 1.8, 2.8, 4.2, 6.0, 8.4, 30.0] {
        out.push_str(&rect(0.0, y, W, height, &page.fill()));
        y += height + 3.0;
    }
    out.push_str(&page.text_at_the_head(&title, &author, 0.0, 8.0, Align::Middle));
    out
}

fn island(page: &Page<'_>) -> String {
    let (title, author) = (page.title(15.0, ROOM), page.author(ROOM));
    let sea = 112.0;
    let mut out = disc(70.0, 66.0, 4.2, &format!("{} opacity=\"0.9\"", page.fill()));
    out.push_str(&format!(
        "<path {} d=\"M20 {s}L44 74L57 95L65 86L82 {s}Z\"/>",
        page.fill(),
        s = num(sea - 5.0)
    ));
    out.push_str(&waves(sea, page.ink));
    out.push_str(&page.text_at_the_head(&title, &author, 0.0, 7.0, Align::Middle));
    out
}

pub fn cover_svg(cover: &Cover, faces: &Faces<'_>) -> String {
    let page = Page {
        ground: cover.ground,
        ink: cover.ink,
        faces,
        title: cover.title.iter().map(|l| (*l).to_owned()).collect(),
        author: cover.author.iter().map(|l| l.to_uppercase()).collect(),
    };
    let mut body = rect(0.0, 0.0, W, H, &format!("fill=\"{}\"", cover.ground));
    body.push_str(&match cover.art {
        Art::Frame => framed(&page, None),
        Art::Volume(number) => framed(&page, Some(number)),
        Art::Moon => moon(&page),
        Art::Rings => rings(&page),
        Art::Stripes => stripes(&page),
        Art::Dots => dots(&page),
        Art::Arches => arches(&page),
        Art::Discs => discs(&page),
        Art::Waves => sea(&page),
        Art::Rays => rays(&page),
        Art::Stars => stars(&page),
        Art::Bars => bars(&page),
        Art::Island => island(&page),
    });
    body.push_str(
        "<defs><linearGradient id=\"fold\" x1=\"0\" x2=\"1\" y1=\"0\" y2=\"0\">\
         <stop offset=\"0\" stop-color=\"#000000\" stop-opacity=\"0.2\"/>\
         <stop offset=\"0.45\" stop-color=\"#ffffff\" stop-opacity=\"0.07\"/>\
         <stop offset=\"1\" stop-color=\"#ffffff\" stop-opacity=\"0\"/>\
         </linearGradient></defs>",
    );
    body.push_str(&rect(0.0, 0.0, 9.0, H, "fill=\"url(#fold)\""));
    svg(W, H, &format!("0 0 {W} {H}"), &body)
}

pub fn drawings(fonts: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let read = |name: &str| {
        let path = fonts.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let data = [read(FONTS[0])?, read(FONTS[1])?, read(FONTS[2])?];
    let faces = Faces::new(&data)?;
    COVERS
        .iter()
        .map(|cover| {
            let image = raster::render_size(&cover_svg(cover, &faces), PX.0, PX.1)?;
            Ok((format!("{}.jpg", cover.id), raster::jpeg(&image, QUALITY)?))
        })
        .collect()
}

#[cfg(test)]
#[path = "covers_tests.rs"]
mod tests;
