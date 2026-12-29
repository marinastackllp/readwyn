use super::*;

fn pdf(objects: &[(usize, String)], info: Option<usize>) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n".to_vec();
    for (id, body) in objects {
        out.extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
    }
    let info = info
        .map(|id| format!(" /Info {id} 0 R"))
        .unwrap_or_default();
    out.extend_from_slice(format!("trailer\n<< /Root 1 0 R{info} >>\n%%EOF\n").as_bytes());
    out
}

fn stream(dict: &str, data: &str) -> String {
    format!(
        "<< {dict} /Length {} >>\nstream\n{data}\nendstream",
        data.len()
    )
}

const FONT: &str =
    "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>";

#[test]
fn image_runs_keep_the_declared_pixels_of_a_run_within_the_limit() {
    let big = MAX_RUN_PIXELS;
    let costs = [big, big, 1, 1, big / 2, big / 2, big / 2];
    let runs: Vec<Vec<u64>> = image_runs(&costs, |&c| c)
        .into_iter()
        .map(<[u64]>::to_vec)
        .collect();
    assert_eq!(
        runs,
        [
            vec![big],
            vec![big],
            vec![1, 1, big / 2],
            vec![big / 2, big / 2]
        ]
    );
    let over = [big * 2, 0];
    let runs = image_runs(&over, |&c| c);
    assert_eq!(runs.len(), 2);
    let small = vec![1u64; IMAGE_RUN * 2 + 1];
    let sizes: Vec<usize> = image_runs(&small, |&c| c).iter().map(|r| r.len()).collect();
    assert_eq!(sizes, [IMAGE_RUN, IMAGE_RUN, 1]);
}

fn block(page: usize, top: f64) -> Block {
    Block {
        kind: Kind::Paragraph,
        lines: Vec::new(),
        page,
        top,
    }
}

fn scanned(blocks: &[Block], destination: &Destination) -> Option<usize> {
    let on_page: Vec<usize> = (0..blocks.len())
        .filter(|&i| blocks[i].page == destination.page)
        .collect();
    let next_page = || (0..blocks.len()).find(|&i| blocks[i].page > destination.page);
    if let Some(top) = destination.top {
        let below = on_page
            .iter()
            .copied()
            .find(|&i| blocks[i].top >= top - 1.0);
        return below.or_else(next_page);
    }
    on_page.first().copied().or_else(next_page)
}

#[test]
fn block_index_finds_the_block_that_a_scan_finds() {
    let blocks = [
        block(2, 100.0),
        block(0, 50.0),
        block(2, 400.0),
        block(2, 200.0),
        block(5, 10.0),
        block(1, f64::NAN),
        block(1, 300.0),
        block(4, 700.0),
    ];
    let index = BlockIndex::new(&blocks, Vec::new());
    for page in 0..8 {
        for top in [
            None,
            Some(0.0),
            Some(150.0),
            Some(301.0),
            Some(401.0),
            Some(f64::NAN),
        ] {
            let destination = Destination {
                page,
                left: None,
                top,
                lower_right: None,
            };
            assert_eq!(
                index.block_at(&destination),
                scanned(&blocks, &destination),
                "page {page}, top {top:?}"
            );
        }
    }
}

fn line(page: usize, column: usize, baseline: f64) -> Line {
    Line {
        page,
        x0: 0.0,
        x1: 100.0,
        baseline,
        size: 10.0,
        pieces: Vec::new(),
        column,
        column_x0: 0.0,
        column_x1: 100.0,
    }
}

#[test]
fn a_destination_finds_a_paragraph_that_goes_on_in_the_next_page_or_column() {
    let paragraph = |top: f64, lines: Vec<Line>| Block {
        lines,
        ..block(0, top)
    };
    for (page, column) in [(1, 0), (0, 1)] {
        let blocks = [
            paragraph(632.0, vec![line(0, 0, 640.0)]),
            paragraph(650.0, vec![line(0, 0, 658.0), line(page, column, 100.0)]),
            Block {
                page,
                ..paragraph(120.0, vec![line(page, column, 128.0)])
            },
        ];
        let destination = Destination {
            page: 0,
            left: None,
            top: Some(650.0),
            lower_right: None,
        };
        assert_eq!(
            BlockIndex::new(&blocks, Vec::new()).block_at(&destination),
            Some(1),
            "the paragraph goes on in column {column} of page {page}"
        );
    }
}

#[test]
fn sec_block_search_of_many_links_is_fast() {
    let book = |size: usize| -> (usize, Vec<Block>) {
        (size, (0..size).map(|i| block(i / 5, 100.0)).collect())
    };
    ryn_test_rules::cpu::assert_linear(
        "one search for the block of a link for each block",
        1_000,
        book,
        |(size, blocks)| {
            let index = BlockIndex::new(&blocks, Vec::new());
            let below_the_last = Destination {
                page: size / 5 - 1,
                left: None,
                top: Some(900.0),
                lower_right: None,
            };
            let found = (0..size).filter(|_| index.block_at(&below_the_last).is_some());
            assert_eq!(found.count(), 0);
        },
    );
}

#[test]
fn many_chapter_starts_make_at_most_the_chapter_limit() {
    for (count, step) in [
        (10, 1),
        (MAX_CHAPTERS, 1),
        (MAX_CHAPTERS + 1, 2),
        (MAX_CHAPTERS * 3 + 7, 4),
    ] {
        let starts: HashSet<usize> = (0..count).map(|i| i * 3).collect();
        let kept: HashSet<usize> = (0..count).step_by(step).map(|i| i * 3).collect();
        assert!(kept.len() <= MAX_CHAPTERS);
        assert!(
            thin_starts(starts) == kept,
            "of {count} starts, each {step}"
        );
    }
}

#[test]
fn sec_long_title_is_cut_in_each_chapter() {
    let pages = 3;
    let title = "Z".repeat(5_000);
    let kids: String = (0..pages).map(|k| format!("{} 0 R ", 100 + k)).collect();
    let mut objects = vec![
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (
            2,
            format!("<< /Type /Pages /Count {pages} /Kids [{kids}] >>"),
        ),
        (3, FONT.to_owned()),
        (4, format!("<< /Title (Zoo Book {title}) >>")),
        (7, "<< /Font << /F1 3 0 R >> >>".to_owned()),
    ];
    for k in 0..pages {
        let content = format!(
            "BT /F1 24 Tf 72 740 Td (Chapter {k} of the Zoo) Tj ET\n\
             BT /F1 12 Tf 14 TL 72 690 Td (The body text of page {k} runs on here.) Tj T* \
             (The last line of the page.) Tj ET"
        );
        objects.push((
            100 + k,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources 7 0 R \
                 /Contents {} 0 R >>",
                200 + k
            ),
        ));
        objects.push((200 + k, stream("", &content)));
    }
    let converted = convert(&pdf(&objects, Some(4))).unwrap();
    let chapters = &converted.book.chapters;
    assert!(chapters.len() > 1, "{} chapters", chapters.len());
    for chapter in chapters {
        assert!(
            chapter.doc.title.len() <= 4_096,
            "a chapter repeats a title of {} bytes",
            chapter.doc.title.len()
        );
    }
}

#[test]
fn sec_images_of_one_conversion_get_at_most_the_file_limit() {
    let limits = ImageLimits {
        files: 5,
        ..ImageLimits::of_file(0)
    };
    let images = 25usize;
    let first = 1000;
    let mut objects = vec![
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (
            2,
            "<< /Type /Pages /Count 2 /Kids [10 0 R 11 0 R] >>".to_owned(),
        ),
        (3, FONT.to_owned()),
    ];
    let half = images.div_ceil(2);
    for (page, range) in [(0, 0..half), (1, half..images)] {
        let names: String = range
            .clone()
            .map(|i| format!("/I{i} {} 0 R ", first + i))
            .collect();
        let mut content =
            String::from("BT /F1 12 Tf 72 720 Td (words that a reader can search) Tj ET\n");
        for i in range {
            content.push_str(&format!("q 1 0 0 1 72 72 cm /I{i} Do Q\n"));
        }
        objects.push((
            10 + page,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font \
                 << /F1 3 0 R >> /XObject << {names}>> >> /Contents {} 0 R >>",
                20 + page
            ),
        ));
        objects.push((20 + page, stream("", &content)));
    }
    for i in 0..images {
        objects.push((
            first + i,
            stream(
                "/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray \
                 /BitsPerComponent 8",
                "x",
            ),
        ));
    }
    let converted = convert_with(&pdf(&objects, None), String::new, &limits).unwrap();
    let files = converted
        .book
        .resources
        .iter()
        .filter(|r| r.path.starts_with("images/"))
        .count();
    assert_eq!(files, limits.files);
    assert_eq!(
        converted.notes,
        [ryn_api::conversion::ConversionNote::ImagesOverLimit { count: 20 }]
    );
}

#[test]
fn sec_a_lang_that_is_no_language_code_is_left_out() {
    let content = "BT /F1 12 Tf 14 TL 72 720 Td (Zoo Book, a page of the zoo.) Tj T* \
                   (The words that a reader can search.) Tj ET";
    let objects = vec![
        (
            1,
            "<< /Type /Catalog /Pages 2 0 R \
             /Lang (../../../../../../etc/passwd\" onload=\"x) >>"
                .to_owned(),
        ),
        (2, "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".to_owned()),
        (3, FONT.to_owned()),
        (4, "<< /Title (Zoo Book) /Author (Zoo Author) >>".to_owned()),
        (
            5,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] \
             /Resources << /Font << /F1 3 0 R >> >> /Contents 6 0 R >>"
                .to_owned(),
        ),
        (6, stream("", content)),
    ];
    let converted = convert(&pdf(&objects, Some(4))).unwrap();
    let metadata = &converted.book.metadata;
    assert_eq!(metadata.lang, None);
    assert!(
        metadata.dc.iter().all(|dc| dc.name != "language"),
        "{:?}",
        metadata.dc
    );
    for chapter in &converted.book.chapters {
        assert_eq!(chapter.doc.lang, None);
    }
}

fn over_limit(side: usize, bytes: usize, predictor: u8) -> Vec<bool> {
    use std::io::Write;
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::best());
    encoder.write_all(&vec![0; bytes]).unwrap();
    let hex: String = encoder
        .finish()
        .unwrap()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    let mut objects = vec![
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned()),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>".to_owned(),
        ),
    ];
    let ids = 10..50;
    for id in ids.clone() {
        objects.push((
            id,
            stream(
                &format!(
                    "/Subtype /Image /Width {side} /Height {side} /ColorSpace /DeviceRGB \
                     /BitsPerComponent 8 /Filter [/ASCIIHexDecode /FlateDecode] \
                     /DecodeParms [null << /Predictor {predictor} >>]"
                ),
                &hex,
            ),
        ));
    }
    let document = PdfDocument::load(&pdf(&objects, None)).unwrap();
    let pages = document.pages(1);
    let keys: Vec<(usize, ImageSource)> = ids
        .map(|id| (0, ImageSource::XObject(u32::try_from(id).unwrap())))
        .collect();
    let limits = ImageLimits {
        bytes: 64 * 1024,
        ..ImageLimits::of_file(0)
    };
    decode_images(&document, &pages, &keys, &limits)
        .iter()
        .map(|image| image.as_ref().is_err_and(|e| e == OVER_LIMIT))
        .collect()
}

#[test]
fn sec_the_data_that_images_inflate_past_their_pixels_has_a_budget() {
    for (what, side, bytes, predictor) in [
        ("more data than its pixels", 1, 16 * 1024, 1),
        ("more data than an image can have", 1, 2 << 20, 1),
        ("a predictor that no PDF has", 64, 64 * 64 * 3, 5),
    ] {
        let over = over_limit(side, bytes, predictor);
        assert!(!over[0], "{what}");
        assert!(
            over[IMAGE_RUN..].iter().all(|&over| over),
            "{what}: {over:?}"
        );
    }
    let real = over_limit(64, 64 * 64 * 3, 1);
    assert!(real.iter().all(|&over| !over), "{real:?}");
}

fn small_photos_with_large_masks(side: usize, limits: &ImageLimits) -> Vec<bool> {
    let ids = 10..50;
    let mut objects = vec![
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned()),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>".to_owned(),
        ),
        (
            4,
            stream(
                &format!("/Subtype /Image /Width {side} /Height {side} /ImageMask true"),
                &"@".repeat(side * side / 8),
            ),
        ),
    ];
    for id in ids.clone() {
        let photo = "/Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray \
                     /BitsPerComponent 8 /Mask 4 0 R";
        objects.push((id, stream(photo, "x")));
    }
    let document = PdfDocument::load(&pdf(&objects, None)).unwrap();
    let pages = document.pages(1);
    let keys: Vec<(usize, ImageSource)> = ids
        .map(|id| (0, ImageSource::XObject(u32::try_from(id).unwrap())))
        .collect();
    decode_images(&document, &pages, &keys, limits)
        .iter()
        .map(|image| image.as_ref().is_err_and(|e| e == OVER_LIMIT))
        .collect()
}

#[test]
fn sec_the_masks_of_small_photos_count_in_the_budget_of_the_images() {
    let few_pixels = ImageLimits {
        pixels: 16 * 1024,
        ..ImageLimits::of_file(0)
    };
    let over = small_photos_with_large_masks(64, &few_pixels);
    assert!(!over[0]);
    assert!(over[IMAGE_RUN..].iter().all(|&over| over), "{over:?}");
    let few_bytes = ImageLimits {
        bytes: 64 * 1024,
        ..ImageLimits::of_file(0)
    };
    let real = small_photos_with_large_masks(64, &few_bytes);
    assert!(real.iter().all(|&over| !over), "{real:?}");
}

#[test]
fn an_image_that_loses_its_mask_gets_a_note() {
    use ryn_api::conversion::ConversionNote;
    let notes = |entries: &str| {
        let content = "BT /F1 12 Tf 72 720 Td (words that a reader can search) Tj ET\n\
                       q 100 0 0 100 72 400 cm /I Do Q";
        let objects = [
            (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
            (2, "<< /Type /Pages /Count 1 /Kids [10 0 R] >>".to_owned()),
            (3, FONT.to_owned()),
            (
                10,
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font \
                 << /F1 3 0 R >> /XObject << /I 5 0 R >> >> /Contents 20 0 R >>"
                    .to_owned(),
            ),
            (20, stream("", content)),
            (
                5,
                stream(
                    &format!(
                        "/Subtype /Image /Width 2 /Height 1 /ColorSpace /DeviceGray \
                         /BitsPerComponent 8 {entries}"
                    ),
                    "xy",
                ),
            ),
            (
                6,
                stream("/Subtype /Image /Width 2 /Height 1 /ImageMask true", "@"),
            ),
            (
                7,
                stream("/Subtype /Image /Width 8 /Height 1 /ImageMask true", "@"),
            ),
            (
                9,
                stream(
                    "/Subtype /Image /Width 8192 /Height 8192 /ImageMask true",
                    "@",
                ),
            ),
            (
                8,
                stream(
                    "/Subtype /Image /Width 2 /Height 1 /ImageMask true /Filter /JBIG2Decode",
                    "@",
                ),
            ),
        ];
        convert(&pdf(&objects, None)).unwrap().notes
    };
    assert_eq!(notes(""), []);
    assert_eq!(notes("/Mask 6 0 R"), []);
    assert_eq!(notes("/Mask 7 0 R"), []);
    assert_eq!(notes("/Mask [0 1]"), []);
    assert_eq!(notes("/Filter /DCTDecode"), []);
    for mask in [
        "/Mask 8 0 R",
        "/Mask 9 0 R",
        "/SMask 7 0 R",
        "/Filter /DCTDecode /SMask 7 0 R",
        "/Filter /DCTDecode /Mask 6 0 R",
    ] {
        assert_eq!(
            notes(mask),
            [ConversionNote::ImageMaskLeftOut { page: 1 }],
            "{mask}"
        );
    }
}
