use std::io::Read;

use ryn_convert::{SourceKind, convert, inspect};

fn pdf(pages: &[String], annots: &[&str], outline: Option<&str>) -> Vec<u8> {
    pdf_with(pages, annots, outline, &[])
}

fn pdf_with(
    pages: &[String],
    annots: &[&str],
    outline: Option<&str>,
    more: &[(u32, String)],
) -> Vec<u8> {
    let mut objects: Vec<(u32, String)> = more.to_vec();
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", 10 + i))
        .collect();
    let outlines = if outline.is_some() {
        " /Outlines 30 0 R"
    } else {
        ""
    };
    objects.push((
        1,
        format!("<< /Type /Catalog /Pages 2 0 R{outlines} /Lang (en) >>"),
    ));
    objects.push((
        2,
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} /MediaBox [0 0 400 600] >>",
            kids.join(" "),
            pages.len()
        ),
    ));
    let widths = |name: &str| {
        format!(
            "<< /Type /Font /Subtype /Type1 /BaseFont /{name} /FirstChar 32 /LastChar 255 /Widths [{}] /Encoding /WinAnsiEncoding >>",
            vec!["500"; 224].join(" ")
        )
    };
    objects.push((3, widths("Times-Roman")));
    objects.push((4, widths("Times-Italic")));
    for (i, content) in pages.iter().enumerate() {
        let annot = annots.get(i).copied().unwrap_or("");
        let annots = if annot.is_empty() {
            String::new()
        } else {
            format!(" /Annots [{annot}]")
        };
        objects.push((
            10 + i as u32,
            format!(
                "<< /Type /Page /Parent 2 0 R /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 40 0 R >> /XObject << /Im 5 0 R >> >> /Contents {} 0 R{annots} >>",
                20 + i
            ),
        ));
        objects.push((
            20 + i as u32,
            format!(
                "<< /Length {} >>\nstream\n{content}\nendstream",
                content.len()
            ),
        ));
    }
    if let Some(outline) = outline {
        objects.push((30, outline.to_owned()));
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, body) in &objects {
        out.extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
    }
    let rows: Vec<u8> = vec![0, 255, 0, 0, 0, 255, 0, 0, 0, 0, 255, 255, 255, 255];
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    std::io::Write::write_all(&mut z, &rows).unwrap();
    let data = z.finish().unwrap();
    out.extend_from_slice(
        format!(
            "5 0 obj\n<< /Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /DecodeParms << /Predictor 15 /Colors 3 /Columns 2 >> /Length {} >>\nstream\n",
            data.len()
        )
        .as_bytes(),
    );
    out.extend_from_slice(&data);
    out.extend_from_slice(b"\nendstream\nendobj\n");
    out.extend_from_slice(b"6 0 obj\n<< /Title (The Test Book) /Author (Ann Writer) >>\nendobj\n");
    out.extend_from_slice(b"trailer\n<< /Root 1 0 R /Info 6 0 R >>\n%%EOF\n");
    out
}

fn line(font: &str, size: f64, x: f64, y: f64, text: &str) -> String {
    format!("BT /{font} {size} Tf {x} {y} Td ({text}) Tj ET\n")
}

fn body(lines: &[&str], top: f64) -> String {
    lines
        .iter()
        .enumerate()
        .map(|(i, t)| line("F1", 10.0, 40.0, top - 12.0 * i as f64, t))
        .collect()
}

fn book() -> Vec<u8> {
    let full = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn";
    let mut cover = String::from("q 400 0 0 600 0 0 cm /Im Do Q\n");
    cover.push_str(&line("F1", 9.0, 180.0, 20.0, "1"));
    let mut page2 = line("F1", 9.0, 40.0, 570.0, "THE TEST BOOK");
    page2.push_str(&line("F1", 20.0, 40.0, 520.0, "Chapter One"));
    page2.push_str(&body(
        &[full, full, "the first paragraph ends here."],
        480.0,
    ));
    page2.push_str(&body(
        &[
            &format!("   {}", &full[3..]),
            full,
            "a word that breaks at the end of this line, a long one, for an exam-",
        ],
        440.0,
    ));
    page2.push_str(&line(
        "F1",
        8.0,
        40.0,
        60.0,
        "1 The note at the foot of the page.",
    ));
    page2.push_str(&line("F1", 9.0, 180.0, 20.0, "2"));
    let mut page3 = line("F1", 9.0, 40.0, 570.0, "THE TEST BOOK");
    page3.push_str(&body(
        &[
            "ple of hyphenation, and the paragraph goes on over the page break and",
            "ends here.",
        ],
        540.0,
    ));
    page3.push_str("BT /F1 6 Tf 90 532 Td (1) Tj ET\n");
    page3.push_str(&line("F1", 20.0, 40.0, 480.0, "Chapter Two"));
    page3.push_str(&line(
        "F2",
        10.0,
        40.0,
        440.0,
        "Italic words start the chapter.",
    ));
    page3.push_str(&line("F1", 10.0, 40.0, 420.0, "See chapter one again."));
    page3.push_str(&line("F1", 9.0, 180.0, 20.0, "3"));
    let mut page4 = line("F1", 9.0, 40.0, 570.0, "THE TEST BOOK");
    page4.push_str(&body(&["The last page has a short text."], 540.0));
    page4.push_str(&line("F1", 9.0, 180.0, 20.0, "4"));
    let outline = "<< /First 31 0 R /Last 32 0 R >>\nendobj\n\
        31 0 obj\n<< /Title (Chapter One) /Parent 30 0 R /Next 32 0 R /Dest [11 0 R /XYZ 0 540 0] >>\nendobj\n\
        32 0 obj\n<< /Title (Chapter Two) /Parent 30 0 R /Prev 31 0 R /Dest [12 0 R /XYZ 0 500 0] >>";
    let link =
        "<< /Type /Annot /Subtype /Link /Rect [40 415 160 430] /Dest [11 0 R /XYZ 0 540 0] >>";
    pdf(
        &[cover, page2, page3, page4],
        &["", "", link],
        Some(outline),
    )
}

fn read_zip(epub: &[u8], suffix: &str) -> Vec<(String, Vec<u8>)> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    let mut out = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        if f.name().ends_with(suffix) {
            let mut data = Vec::new();
            f.read_to_end(&mut data).unwrap();
            out.push((f.name().to_owned(), data));
        }
    }
    out
}

#[test]
fn a_pdf_converts_to_a_reflowed_epub3() {
    let pdf = book();
    let conversion = convert(&pdf).unwrap();
    assert_eq!(conversion.kind, SourceKind::Pdf);
    assert!(conversion.notes.is_empty(), "{:?}", conversion.notes);
    let structure = inspect::epub_structure(&conversion.epub).unwrap();
    let text = &structure.inspection.text;
    assert!(!text.contains("THE TEST BOOK"), "{text}");
    assert!(
        text.contains("for an example of hyphenation, and the paragraph goes on over the page break and ends here.1 1 The note"),
        "{text}"
    );
    assert!(!text.contains(" 2 ") && !text.contains(" 3 "), "{text}");
    let headings: Vec<String> = structure
        .headings
        .iter()
        .map(|(_, r)| text.chars().skip(r.start).take(r.end - r.start).collect())
        .collect();
    assert_eq!(headings, ["Chapter One", "Chapter Two"]);
    let toc: Vec<(String, String)> = structure
        .inspection
        .toc
        .iter()
        .map(|(label, at)| (label.clone(), text.chars().skip(*at).take(11).collect()))
        .collect();
    assert_eq!(
        toc,
        [
            ("Chapter One".to_owned(), "Chapter One".to_owned()),
            ("Chapter Two".to_owned(), "Chapter Two".to_owned())
        ]
    );
    let target = text.find("Chapter One").unwrap();
    assert!(
        structure
            .inspection
            .links
            .iter()
            .any(|&(_, to)| to == target),
        "{:?}",
        structure.inspection.links
    );
    let cover = structure.inspection.cover.clone().expect("a cover");
    let decoded = image::load_from_memory(&cover).unwrap().to_rgb8();
    assert_eq!(decoded.dimensions(), (2, 2));
    assert_eq!(
        decoded.into_raw(),
        [255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255]
    );
    let xhtml: String = read_zip(&conversion.epub, ".xhtml")
        .into_iter()
        .map(|(_, d)| String::from_utf8(d).unwrap())
        .collect();
    assert!(
        xhtml.contains("<i>Italic words start the chapter.</i>"),
        "{xhtml}"
    );
    assert!(xhtml.contains("<sup>1</sup>"), "{xhtml}");
    let pictures = read_zip(&conversion.epub, ".png");
    let shown = xhtml
        .matches("<img src=\"../images/image0001.png\"")
        .count();
    assert_eq!((pictures.len(), shown), (1, 1), "{xhtml}");
    let opf = String::from_utf8(read_zip(&conversion.epub, ".opf")[0].1.clone()).unwrap();
    assert!(opf.contains("<dc:title>The Test Book</dc:title>"), "{opf}");
    assert!(opf.contains("Ann Writer"), "{opf}");
    assert!(opf.contains("<dc:language>en</dc:language>"), "{opf}");
    assert_eq!(convert(&pdf).unwrap().epub, conversion.epub);
}

#[test]
fn a_pdf_of_scanned_pages_without_a_text_layer_does_not_convert() {
    let scan = String::from("q 400 0 0 600 0 0 cm /Im Do Q\n");
    let pdf = pdf(&[scan.clone(), scan.clone(), scan], &[], None);
    match convert(&pdf) {
        Err(ryn_convert::ConvertError::Unsupported(reason)) => {
            assert_eq!(reason, ryn_text::text!("convert-pdf-no-text"));
        }
        other => panic!(
            "a PDF without a text layer must not convert: {:?}",
            other.map(|c| c.notes)
        ),
    }
}

#[test]
fn a_chapter_number_alone_at_the_top_of_a_page_is_a_heading() {
    let full = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn";
    for header in [false, true] {
        let pages: Vec<String> = [Some("1"), None, None, Some("2"), None]
            .iter()
            .zip(7..)
            .map(|(chapter, number)| {
                let mut page = body(&[full; 12], 500.0);
                if header {
                    page.push_str(&line("F1", 9.0, 40.0, 570.0, "THE TEST BOOK"));
                }
                if let Some(chapter) = chapter {
                    page.push_str(&line("F1", 20.0, 190.0, 540.0, chapter));
                }
                page.push_str(&line("F1", 9.0, 180.0, 20.0, &number.to_string()));
                page
            })
            .collect();
        let conversion = convert(&pdf(&pages, &[], None)).unwrap();
        let structure = inspect::epub_structure(&conversion.epub).unwrap();
        let text = &structure.inspection.text;
        let headings: Vec<String> = structure
            .headings
            .iter()
            .map(|(_, r)| text.chars().skip(r.start).take(r.end - r.start).collect())
            .collect();
        assert_eq!(headings, ["1", "2"], "{text}");
        let toc: Vec<&str> = structure
            .inspection
            .toc
            .iter()
            .map(|(label, _)| label.as_str())
            .collect();
        assert_eq!(toc, ["1", "2"]);
        assert!(!text.contains("THE TEST BOOK"), "{text}");
        assert!(!text.contains('7') && !text.contains("10"), "{text}");
    }
}

fn contents(epub: &[u8]) -> Vec<(usize, String)> {
    let nav = String::from_utf8(read_zip(epub, "nav.xhtml")[0].1.clone()).unwrap();
    let start = nav.find("epub:type=\"toc\"").expect("a table of contents");
    let toc = &nav[start..start + nav[start..].find("</nav>").unwrap()];
    let mut depth = 0;
    let mut out = Vec::new();
    for tag in toc.split('<') {
        if tag.starts_with("ol") {
            depth += 1;
        } else if tag.starts_with("/ol") {
            depth -= 1;
        } else if tag.starts_with("a ") {
            out.push((depth, tag.split_once('>').unwrap().1.to_owned()));
        }
    }
    out
}

#[test]
fn an_outline_entry_without_a_destination_keeps_its_place_above_its_children() {
    let pages: Vec<String> = (1..=3)
        .map(|n| {
            line("F1", 20.0, 40.0, 520.0, &format!("Chapter {n}"))
                + &body(&["The text of the chapter."], 480.0)
        })
        .collect();
    let outline = "<< /First 31 0 R /Last 36 0 R >>\nendobj\n\
        31 0 obj\n<< /Title (Part One) /Next 33 0 R /First 32 0 R /Dest [10 0 R /XYZ 0 540 0] >>\nendobj\n\
        32 0 obj\n<< /Title (Chapter 1) /Dest [10 0 R /XYZ 0 540 0] >>\nendobj\n\
        33 0 obj\n<< /Title (Part Two) /Next 36 0 R /First 34 0 R >>\nendobj\n\
        34 0 obj\n<< /Title (Chapter 2) /Next 35 0 R /Dest [11 0 R /XYZ 0 540 0] >>\nendobj\n\
        35 0 obj\n<< /Title (Chapter 3) /Dest [12 0 R /XYZ 0 540 0] >>\nendobj\n\
        36 0 obj\n<< /Title (Nowhere) /First 37 0 R /Dest (missing) >>\nendobj\n\
        37 0 obj\n<< /Title (Nowhere else) >>";
    let conversion = convert(&pdf(&pages, &[], Some(outline))).unwrap();
    let toc = contents(&conversion.epub);
    let toc: Vec<(usize, &str)> = toc.iter().map(|(d, l)| (*d, l.as_str())).collect();
    assert_eq!(
        toc,
        [
            (1, "Part One"),
            (2, "Chapter 1"),
            (1, "Part Two"),
            (2, "Chapter 2"),
            (2, "Chapter 3"),
        ]
    );
    let structure = inspect::epub_structure(&conversion.epub).unwrap();
    let text = &structure.inspection.text;
    let part_two = structure.inspection.toc[2].1;
    assert!(
        text.chars()
            .skip(part_two)
            .collect::<String>()
            .starts_with("Chapter 2"),
        "{text}"
    );
}

#[test]
fn a_line_that_an_outline_entry_names_is_a_heading() {
    let full = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn";
    let page = body(&["A quiet beginning"], 540.0) + &body(&[full; 6], 500.0);
    let outline = "<< /First 31 0 R /Last 31 0 R >>\nendobj\n\
        31 0 obj\n<< /Title (A quiet beginning) /Dest [10 0 R /XYZ 0 555 0] >>";
    for (outline, expected) in [(Some(outline), 1), (None, 0)] {
        let conversion = convert(&pdf(std::slice::from_ref(&page), &[], outline)).unwrap();
        let structure = inspect::epub_structure(&conversion.epub).unwrap();
        assert_eq!(structure.headings.len(), expected, "{outline:?}");
    }
}

fn web_links(epub: &[u8]) -> Vec<(String, String)> {
    read_zip(epub, ".xhtml")
        .iter()
        .filter(|(name, _)| name.contains("part"))
        .flat_map(|(_, data)| {
            let chapter = std::str::from_utf8(data).unwrap();
            chapter
                .split("<a href=\"https://example.com/")
                .skip(1)
                .map(|rest| {
                    let (address, rest) = rest.split_once("\">").unwrap();
                    let text = rest.split_once("</a>").unwrap().0;
                    (address.to_owned(), text.to_owned())
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn a_link_covers_only_the_words_under_its_rectangle() {
    let mut page = String::new();
    let mut annots = String::new();
    let mut expected = Vec::new();
    let mut add = |y: f64, text: &str, operators: &str, links: &[(&str, f64, f64)]| {
        page.push_str(&format!(
            "BT /F1 10 Tf {operators} 40 {y} Td ({text}) Tj ET\n"
        ));
        for (linked, x0, x1) in links {
            let address = expected.len().to_string();
            annots.push_str(&format!(
                "<< /Type /Annot /Subtype /Link /Rect [{x0} {} {x1} {}] \
                 /A << /S /URI /URI (https://example.com/{address}) >> >> ",
                y - 3.0,
                y + 9.0
            ));
            expected.push((address, (*linked).to_owned()));
        }
    };
    add(
        520.0,
        "See chapter one for the details of this method.",
        "",
        &[("chapter one", 60.0, 115.0)],
    );
    add(
        480.0,
        "Abbey, 23, 45, 67",
        "",
        &[
            ("23", 75.0, 85.0),
            ("45", 95.0, 105.0),
            ("67", 115.0, 125.0),
        ],
    );
    add(
        440.0,
        "It is in two notes [12,13].",
        "",
        &[("12", 140.0, 150.0), ("13", 155.0, 165.0)],
    );
    add(
        400.0,
        "Wide spaces stand apart",
        "10 Tw",
        &[("stand", 120.0, 145.0)],
    );
    page.push_str(&line("F1", 10.0, 40.0, 360.0, "The"));
    page.push_str(&line("F2", 10.0, 60.0, 360.0, "last chapter, too"));
    annots.push_str(
        "<< /Type /Annot /Subtype /Link /Rect [84 357 121 369] \
         /A << /S /URI /URI (https://example.com/last) >> >>",
    );
    expected.push(("last".to_owned(), "<i>chapter</i>".to_owned()));
    let conversion = convert(&pdf(&[page], &[&annots], None)).unwrap();
    assert_eq!(web_links(&conversion.epub), expected);
}

#[test]
fn a_link_that_goes_on_in_the_next_line_leaves_the_words_around_it() {
    let page = line(
        "F1",
        10.0,
        40.0,
        520.0,
        "The method is given in full in the second",
    ) + &line(
        "F1",
        10.0,
        40.0,
        508.0,
        "chapter, and the proof is in an annex.",
    );
    let link = |rect: &str, address: &str| {
        format!(
            "<< /Type /Annot /Subtype /Link /Rect [{rect}] \
             /A << /S /URI /URI (https://example.com/{address}) >> "
        )
    };
    let annots = link("40 505 245 529", "method")
        + "/QuadPoints [195 529 245 529 195 517 245 517 40 517 75 517 40 505 75 505] >> "
        + &link("200 505 225 517", "proof")
        + ">>";
    let conversion = convert(&pdf(&[page], &[&annots], None)).unwrap();
    let expected = [("method", "the second chapter"), ("proof", "annex")]
        .map(|(address, text)| (address.to_owned(), text.to_owned()));
    assert_eq!(web_links(&conversion.epub), expected);
}

fn sideways(x: f64, y: f64, text: &str) -> String {
    format!("BT /F1 10 Tf 0 1 -1 0 {x} {y} Tm ({text}) Tj ET\n")
}

#[test]
fn a_link_on_a_page_of_sideways_text_covers_its_own_words() {
    let page = sideways(100.0, 100.0, "Its proof is in note twelve.")
        + &sideways(300.0, 100.0, "The table has a second row here.");
    let annots = "<< /Type /Annot /Subtype /Link /Rect [91 200 103 230] \
         /A << /S /URI /URI (https://example.com/note) >> >> \
         << /Type /Annot /Subtype /Link /Rect [291 180 303 210] \
         /A << /S /URI /URI (https://example.com/row) >> >>";
    let conversion = convert(&pdf(&[page], &[annots], None)).unwrap();
    let expected = [("note", "twelve"), ("row", "second")]
        .map(|(address, text)| (address.to_owned(), text.to_owned()));
    assert_eq!(web_links(&conversion.epub), expected);
}

fn chapter_of(epub: &[u8], part: &str) -> String {
    read_zip(epub, ".xhtml")
        .into_iter()
        .map(|(_, data)| String::from_utf8(data).unwrap())
        .find(|text| text.contains(part))
        .unwrap()
}

#[test]
fn an_image_between_two_rows_of_sideways_text_stays_between_them() {
    let page = sideways(100.0, 100.0, "The first row of the table.")
        + "q 40 0 0 40 180 40 cm /Im Do Q\n"
        + &sideways(300.0, 100.0, "The second row of the table.");
    let conversion = convert(&pdf(&[page], &[], None)).unwrap();
    let text = chapter_of(&conversion.epub, "The second row");
    let place = |part: &str| text.find(part).unwrap();
    assert!(place("The first row") < place("<img"), "{text}");
    assert!(place("<img") < place("The second row"), "{text}");
}

#[test]
fn a_link_to_a_page_of_turned_text_opens_the_row_or_the_page() {
    let linked = |turn: &str, starts: [(f64, f64); 3], destination: &str| {
        let rows = ["The first row", "The second row", "The third row"];
        let table: String = rows
            .iter()
            .zip(starts)
            .map(|(row, (x, y))| {
                format!("BT /F1 10 Tf {turn} {x} {y} Tm ({row} of the table.) Tj ET\n")
            })
            .collect();
        let last = line("F1", 10.0, 40.0, 520.0, "See the second row of the table.");
        let annots = format!(
            "<< /Type /Annot /Subtype /Link /Rect [60 517 110 529] /Dest [10 0 R {destination}] >>"
        );
        let conversion = convert(&pdf(&[table, last], &["", &annots], None)).unwrap();
        let text = chapter_of(&conversion.epub, "The second row");
        let (_, rest) = text.split_once("href=\"#").unwrap();
        let (anchor, _) = rest.split_once('"').unwrap();
        let (_, block) = text.split_once(&format!("id=\"{anchor}\">")).unwrap();
        block.split_once(" of the").unwrap().0.to_owned()
    };
    let up = ("0 1 -1 0", [(100.0, 100.0), (200.0, 100.0), (300.0, 100.0)]);
    let down = ("0 -1 1 0", [(300.0, 500.0), (200.0, 500.0), (100.0, 500.0)]);
    let over = (
        "-1 0 0 -1",
        [(300.0, 100.0), (300.0, 200.0), (300.0, 300.0)],
    );
    for ((turn, starts), destination) in [
        (up, "/XYZ 190 310 null"),
        (down, "/XYZ 210 310 null"),
        (over, "/XYZ 310 190 null"),
        (up, "/FitR 190 100 205 500"),
        (down, "/FitR 195 100 210 500"),
        (over, "/FitR 100 190 310 205"),
    ] {
        let row = linked(turn, starts, destination);
        assert_eq!(row, "The second row", "{turn} {destination}");
    }
    for (turn, starts) in [up, down, over] {
        let row = linked(turn, starts, "/XYZ 0 600 null");
        assert_eq!(row, "The first row", "{turn}");
    }
}

fn converted_text(pages: &[String]) -> String {
    let conversion = convert(&pdf(pages, &[], None)).unwrap();
    let structure = inspect::epub_structure(&conversion.epub).unwrap();
    structure.inspection.text
}

#[test]
fn a_book_with_one_sentence_on_each_page_keeps_its_text() {
    let animals = ["cat", "dog", "cow", "hen", "fox", "owl", "bee", "ant"];
    let sentences = animals.map(|animal| format!("Here we see the {animal} at home."));
    let pages: Vec<String> = sentences
        .iter()
        .zip(1..)
        .map(|(sentence, number)| {
            line("F1", 14.0, 40.0, 500.0, sentence)
                + &line("F1", 9.0, 180.0, 20.0, &number.to_string())
        })
        .collect();
    let text = converted_text(&pages);
    for sentence in &sentences {
        assert!(text.contains(sentence), "{sentence}: {text}");
    }
}

#[test]
fn a_list_keeps_the_numbers_that_hang_left_of_its_text() {
    let full = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll";
    for numbers in [["1.", "2.", "3.", "4."], ["[12]", "[13]", "[14]", "[15]"]] {
        let mut page = String::new();
        for (i, number) in (0u8..).zip(numbers) {
            let top = 540.0 - 36.0 * f64::from(i);
            page.push_str(&line("F2", 10.0, 36.0, top, number));
            for k in 0..3u8 {
                page.push_str(&line("F1", 10.0, 60.0, top - 12.0 * f64::from(k), full));
            }
        }
        let text = converted_text(&[page]);
        for number in numbers {
            assert!(text.contains(&format!("{number} aaaa")), "{text}");
        }
    }
}

#[test]
fn a_chinese_heading_of_two_lines_has_no_space_in_the_table_of_contents() {
    let full = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn";
    let page = line("F2", 20.0, 40.0, 540.0, &"abcd".repeat(8))
        + &line("F2", 20.0, 40.0, 516.0, "efg")
        + &body(&[full; 12], 470.0);
    let file = String::from_utf8_lossy(&pdf(&[page], &[], None)).replace(
        "/Times-Italic /FirstChar 32 /LastChar 255",
        "/Times-Italic /FirstChar 32 /LastChar 255 /ToUnicode 40 0 R",
    );
    let map = "1 begincodespacerange <00> <FF> endcodespacerange 7 beginbfchar \
               <61> <4E2D> <62> <534E> <63> <4EBA> <64> <6C11> <65> <5171> <66> <548C> \
               <67> <56FD> endbfchar";
    let map = format!(
        "40 0 obj\n<< /Length {} >>\nstream\n{map}\nendstream\nendobj\ntrailer",
        map.len()
    );
    let conversion = convert(file.replace("trailer", &map).as_bytes()).unwrap();
    let structure = inspect::epub_structure(&conversion.epub).unwrap();
    let toc = &structure.inspection.toc;
    assert_eq!(toc[0].0, "中华人民".repeat(8) + "共和国");
}

const HEBREW_CODE: u32 = 0xC0;

fn hebrew_font() -> Vec<(u32, String)> {
    let names: String = (0x5D0..=0x5EA).map(|c| format!("/uni{c:04X} ")).collect();
    vec![(
        40,
        format!(
            "<< /Type /Font /Subtype /TrueType /BaseFont /David /FirstChar 32 /Widths [{}] \
             /Encoding << /BaseEncoding /WinAnsiEncoding /Differences [{HEBREW_CODE} {names}] >> >>",
            vec!["500"; 224].join(" ")
        ),
    )]
}

/// The page draws the letters from the left to the right, so a Hebrew text goes in backwards.
fn hebrew_line(right: f64, y: f64, text: &str) -> String {
    let mut drawn: Vec<char> = text.chars().collect();
    if !text.is_ascii() {
        drawn.reverse();
    }
    let codes: String = drawn
        .into_iter()
        .map(|c| match u32::from(c) {
            letter @ 0x5D0..=0x5EA => format!("{:02X}", letter - 0x5D0 + HEBREW_CODE),
            other => format!("{other:02X}"),
        })
        .collect();
    let x = right - 5.0 * text.chars().count() as f64;
    format!("BT /F3 10 Tf {x} {y} Td <{codes}> Tj ET\n")
}

fn paragraphs(epub: &[u8]) -> Vec<String> {
    read_zip(epub, ".xhtml")
        .into_iter()
        .filter(|(name, _)| name.contains("part"))
        .flat_map(|(_, data)| {
            let chapter = String::from_utf8(data).unwrap();
            let parts = chapter.split("<p>").skip(1);
            parts
                .map(|p| p.split_once("</p>").unwrap().0.to_owned())
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn the_lines_of_a_hebrew_paragraph_join_and_a_link_covers_its_own_word() {
    let (first, second, last) = ("הספר הזה מספר עליו", "בעיר קטנה אשר ליד הים", "עם הוריו");
    let mut page = String::new();
    let mut y = 540.0;
    for _ in 0..3 {
        for (right, text) in [
            (345.0, first),
            (360.0, second),
            (360.0, second),
            (360.0, last),
        ] {
            page.push_str(&hebrew_line(right, y, text));
            y -= 12.0;
        }
    }
    let annots = "<< /Type /Annot /Subtype /Link /Rect [280 537 300 549] \
         /A << /S /URI /URI (https://example.com/tells) >> >>";
    let pdf = pdf_with(&[page], &[annots], None, &hebrew_font());
    let conversion = convert(&pdf).unwrap();
    let text = format!("{first} {second} {second} {last}");
    let link = "<a href=\"https://example.com/tells\">מספר</a>";
    let linked = text.replacen("מספר", link, 1);
    assert_eq!(paragraphs(&conversion.epub), [linked, text.clone(), text]);
}

#[test]
fn a_paragraph_under_a_table_stays_under_it() {
    let full = "aaaa bbbb cccc dddd eeee ffff gggg hhhh iiii jjjj kkkk llll mmmm nnnn";
    let mut page = body(&[full; 4], 560.0) + &body(&["under the table", full, full], 420.0);
    for (row, y) in [["Year", "Town"], ["1901", "Rome"], ["1902", "Oslo"]]
        .iter()
        .zip([500.0, 480.0, 460.0])
    {
        for (cell, x) in row.iter().zip([80.0, 240.0]) {
            page.push_str(&line("F1", 10.0, x, y, cell));
        }
    }
    let conversion = convert(&pdf(&[page], &[], None)).unwrap();
    let chapter = chapter_of(&conversion.epub, "<table");
    let (_, under) = chapter.split_once("</table>").unwrap();
    assert!(under.contains("under the table"), "{chapter}");
}

#[test]
fn a_hebrew_table_keeps_its_rows_and_starts_at_the_right() {
    let rows = [
        ["שם", "עיר", "גיל"],
        ["דוד", "חיפה", "42"],
        ["רות", "יפו", "37"],
        ["Excel", "Word", "2019"],
    ];
    let page: String = rows
        .iter()
        .zip([540.0, 520.0, 500.0, 480.0])
        .flat_map(|(row, y)| {
            let cells = row.iter().zip([360.0, 260.0, 160.0]);
            cells.map(move |(cell, right)| hebrew_line(right, y, cell))
        })
        .collect();
    let conversion = convert(&pdf_with(&[page], &[], None, &hebrew_font())).unwrap();
    let chapter = chapter_of(&conversion.epub, "<table");
    let cells: Vec<&str> = chapter
        .split("<td>")
        .skip(1)
        .map(|cell| cell.split_once("</td>").unwrap().0)
        .collect();
    assert_eq!(cells, rows.concat());
}

fn vertical_font() -> Vec<(u32, String)> {
    let map = "1 begincodespacerange <0000> <FFFF> endcodespacerange \
               3 beginbfrange <3000> <30FF> <3000> <4E00> <9FFF> <4E00> <FE30> <FE4F> <FE30> \
               endbfrange";
    vec![
        (
            40,
            "<< /Type /Font /Subtype /Type0 /BaseFont /Mincho /Encoding /Identity-V \
             /DescendantFonts [41 0 R] /ToUnicode 42 0 R >>"
                .to_owned(),
        ),
        (
            41,
            "<< /Type /Font /Subtype /CIDFontType0 /BaseFont /Mincho /DW 1000 >>".to_owned(),
        ),
        (
            42,
            format!("<< /Length {} >>\nstream\n{map}\nendstream", map.len()),
        ),
    ]
}

/// `x` is the middle of the column, and `y` is its top.
fn column(x: f64, y: f64, text: &str) -> String {
    let codes: String = text
        .chars()
        .map(|c| format!("{:04X}", u32::from(c)))
        .collect();
    format!("BT /F3 10 Tf {x} {y} Td <{codes}> Tj ET\n")
}

#[test]
fn the_columns_of_a_vertical_page_read_from_right_to_left() {
    let page = column(300.0, 500.0, "吾輩は猫である名前はまだ無い。どこで")
        + &column(280.0, 500.0, "生れたか頓と見当がつかぬ。何でも薄暗")
        + &column(260.0, 500.0, "いじめじめした所で泣いていた。")
        + &column(240.0, 490.0, "吾輩はここで始めて人間というもの")
        + &column(220.0, 500.0, "を見た。");
    let conversion = convert(&pdf_with(&[page], &[], None, &vertical_font())).unwrap();
    assert_eq!(
        paragraphs(&conversion.epub),
        [
            "吾輩は猫である名前はまだ無い。どこで生れたか頓と見当がつかぬ。何でも薄暗いじめじめした所で泣いていた。",
            "吾輩はここで始めて人間というものを見た。"
        ]
    );
}

#[test]
fn the_horizontal_text_of_a_vertical_page_stays() {
    let page = column(300.0, 480.0, "時は平成")
        + &line("F1", 10.0, 295.0, 431.2, "20")
        + &column(300.0, 430.0, "年四月の朝である。︵春の雨が静かに降る︶")
        + &column(280.0, 480.0, "町の人はまだ眠っていて通りには誰もいない。")
        + &line("F1", 14.0, 100.0, 560.0, "A Morning in Spring")
        + &line("F1", 10.0, 100.0, 60.0, "Printed in Tokyo by the author.");
    let conversion = convert(&pdf_with(&[page], &[], None, &vertical_font())).unwrap();
    let structure = inspect::epub_structure(&conversion.epub).unwrap();
    let text = structure.inspection.text;
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(
        text,
        "A Morning in Spring \
         時は平成20年四月の朝である。（春の雨が静かに降る）町の人はまだ眠っていて通りには誰もいない。 \
         Printed in Tokyo by the author."
    );
}

#[test]
fn a_vertical_column_on_a_horizontal_page_stays() {
    let lines = [
        "The poem on the right is by a student,",
        "and the page shows it as she wrote it.",
    ];
    let page = body(&lines, 500.0) + &column(340.0, 500.0, "春の雨が静かに降る");
    let conversion = convert(&pdf_with(&[page], &[], None, &vertical_font())).unwrap();
    let structure = inspect::epub_structure(&conversion.epub).unwrap();
    let text = structure.inspection.text;
    assert_eq!(
        text.split_whitespace().collect::<Vec<_>>().join(" "),
        lines.join(" ") + " 春の雨が静かに降る"
    );
}
