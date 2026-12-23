//! The sample book of the structure of a page: an EPUB 3 that we make, for the checks of
//! screen readers, links and footnotes, continuous reading, read-along audio, and maths.
//!
//! The book is in English. It has three chapters of several pages each, with headings of
//! levels 1 to 3, an image with a description, a decorative image with an empty `alt`, a
//! bulleted list and a numbered list, a table with a header row, a passage in French, a
//! MathML formula with `alttext` and formulas without one, internal links, a link to a
//! web page (`https://example.com/tides`, an address for examples), and footnotes
//! (`aside epub:type="footnote"` with a `noteref`). The text is synthetic.

use std::io::{Cursor, Write};

use crate::books::cover_jpeg_sized;

/// The title of the sample book.
pub const TITLE: &str = "The Keeper's Almanac";

/// The author of the sample book.
pub const AUTHOR: &str = "Wren Ashdown";

/// Sentences about a lighthouse, for the plain paragraphs. The text is synthetic.
const SENTENCES: [&str; 20] = [
    "The keeper climbed the iron stair before the sun went down",
    "Salt had gathered on the windows of the lamp room during the afternoon",
    "A ship passed to the north with its lights already burning",
    "The log book lay open on the table beside a cold cup of tea",
    "Wind pressed against the tower and found every gap in the old frames",
    "Gulls settled on the gallery rail and watched the water",
    "The clockwork that turned the lens needed winding every four hours",
    "Far below, the tide moved over the rocks with a patient sound",
    "Each evening the keeper wrote the weather in a careful hand",
    "The paraffin store smelled of oil and wet stone",
    "A thin fog came in from the sea and softened the edge of the cliffs",
    "The brass fittings shone where the cloth had passed over them",
    "Supply boats came once a month when the sea allowed it",
    "The beam swept across the water and lit the crests of the waves",
    "Inside the kitchen the stove ticked as it cooled",
    "There were three hundred and twelve steps from the door to the lamp",
    "On clear nights the light of the next station showed on the horizon",
    "Rain arrived in long grey curtains that hid the mainland",
    "The keeper counted the seconds between the flashes out of habit",
    "Spare mantles were kept in a tin box under the bench",
];

/// A paragraph of `count` sentences, chosen by `seed`.
fn sentences(seed: usize, count: usize) -> String {
    (0..count)
        .map(|i| format!("{}.", SENTENCES[(seed * 7 + i * 3) % SENTENCES.len()]))
        .collect::<Vec<_>>()
        .join(" ")
}

/// `count` plain paragraphs from `seed` on.
fn paragraphs(seed: usize, count: usize) -> String {
    (0..count)
        .map(|i| format!("<p>{}</p>\n", sentences(seed + i, 4)))
        .collect()
}

fn document(title: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n\
         <head><title>{title}</title><link rel=\"stylesheet\" type=\"text/css\" href=\"../styles/book.css\"/></head>\n\
         <body>\n{body}</body>\n</html>\n"
    )
}

/// The first chapter: headings of levels 1 to 3, the images, and the two lists.
fn chapter_one() -> String {
    let mut body = String::new();
    body.push_str("<section epub:type=\"chapter\" role=\"doc-chapter\">\n");
    body.push_str("<h1 id=\"lamp-room\">The Lamp Room</h1>\n");
    body.push_str(&paragraphs(0, 3));
    body.push_str(
        "<p>The keeper kept <a href=\"https://example.com/tides\">the times of the tides</a> in a table of their own \
         (<a href=\"chapter2.xhtml#tide-table\">see The Tide Tables</a>), and checked them \
         every morning<a epub:type=\"noteref\" role=\"doc-noteref\" href=\"#note-1\" id=\"ref-1\">1</a>.</p>\n",
    );
    body.push_str("<h2 id=\"lens\">The Lens</h2>\n");
    body.push_str(&paragraphs(3, 2));
    body.push_str(
        "<figure><img src=\"../images/lens.jpg\" alt=\"A brass lens with rings of glass prisms around a lamp\"/>\
         <figcaption>The lens of the lamp room</figcaption></figure>\n",
    );
    body.push_str(&paragraphs(5, 3));
    body.push_str("<p class=\"ornament\"><img src=\"../images/ornament.jpg\" alt=\"\"/></p>\n");
    body.push_str("<h3 id=\"cleaning\">Cleaning the Glass</h3>\n");
    body.push_str("<p>The keeper took these things up the stair each morning:</p>\n");
    body.push_str(
        "<ul>\n<li>A soft linen cloth</li>\n<li>A jar of spirit for the brass</li>\n\
         <li>A feather brush for the prisms</li>\n</ul>\n",
    );
    body.push_str("<p>The work went in this order:</p>\n");
    body.push_str(
        "<ol>\n<li>Draw the curtains around the lens.</li>\n<li>Brush the dust from each prism.</li>\n\
         <li>Wipe the glass from the top down.</li>\n<li>Polish the brass last.</li>\n</ol>\n",
    );
    body.push_str(&paragraphs(8, 10));
    body.push_str("<h2 id=\"night\">The Night Watch</h2>\n");
    body.push_str(&paragraphs(18, 10));
    body.push_str(
        "<aside epub:type=\"footnote\" role=\"doc-footnote\" id=\"note-1\">\
         <p>The tide tables came from the harbour office twice a year.</p></aside>\n",
    );
    body.push_str("</section>\n");
    document("The Lamp Room", &body)
}

/// The second chapter: the table with a header row and the passage in French.
fn chapter_two() -> String {
    let mut body = String::new();
    body.push_str("<section epub:type=\"chapter\" role=\"doc-chapter\">\n");
    body.push_str("<h1 id=\"tides\">The Tide Tables</h1>\n");
    body.push_str(&paragraphs(30, 3));
    body.push_str("<h2 id=\"tide-table\">High and Low Water</h2>\n");
    body.push_str(
        "<table>\n<thead><tr><th>Day</th><th>High water</th><th>Low water</th></tr></thead>\n<tbody>\n\
         <tr><td>Monday</td><td>06:12</td><td>12:30</td></tr>\n\
         <tr><td>Tuesday</td><td>06:58</td><td>13:15</td></tr>\n\
         <tr><td>Wednesday</td><td>07:41</td><td>13:59</td></tr>\n\
         </tbody>\n</table>\n",
    );
    body.push_str(&paragraphs(33, 3));
    body.push_str("<h2 id=\"letter\">A Letter from Brittany</h2>\n");
    body.push_str("<p>A keeper on the coast of Brittany wrote back in her own language:</p>\n");
    body.push_str(
        "<blockquote xml:lang=\"fr\" lang=\"fr\"><p>Chère amie, la mer est calme ce soir et le phare \
         tourne sans bruit. Les bateaux de pêche sont rentrés avant la nuit, et je vous écris \
         près de la lampe.</p></blockquote>\n",
    );
    body.push_str(
        "<p>The keeper read the letter twice and answered with a word she knew, \
         <span xml:lang=\"fr\" lang=\"fr\">merci</span>, at the end.</p>\n",
    );
    body.push_str(&paragraphs(36, 10));
    body.push_str("<h2 id=\"storms\">Storms</h2>\n");
    body.push_str(&paragraphs(46, 10));
    body.push_str(
        "<p>The worst storm of the year came in October<a epub:type=\"noteref\" role=\"doc-noteref\" \
         href=\"#note-2\" id=\"ref-2\">2</a>. The keeper went back to \
         <a href=\"chapter1.xhtml#night\">the night watch</a> for the rest of the week.</p>\n",
    );
    body.push_str(
        "<aside epub:type=\"footnote\" role=\"doc-footnote\" id=\"note-2\">\
         <p>The harbour office recorded a wind of force ten.</p></aside>\n",
    );
    body.push_str("</section>\n");
    document("The Tide Tables", &body)
}

/// A formula of MathML: `display="block"` for a formula of its own.
fn math(body: &str, block: bool) -> String {
    let display = if block { " display=\"block\"" } else { "" };
    format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\"{display}>{body}</math>")
}

/// The section "Sums and Roots": the formulas of the board of maths in the reader
/// (`design/quire/ReaderMaths.dc.html`): fractions, scripts, a square root and a cube
/// root, a sum with limits, a 2 by 2 matrix, and an integral. None has a description: a
/// screen reader speaks the words of its structure.
fn sums_and_roots() -> String {
    // U+2061 FUNCTION APPLICATION, U+2212 MINUS SIGN, U+00B1 PLUS-MINUS SIGN, U+2248
    // ALMOST EQUAL TO, U+2026 ELLIPSIS, U+2211 SUMMATION, U+00B7 MIDDLE DOT, U+03B8 THETA,
    // U+222B INTEGRAL, U+221E INFINITY, U+03C0 PI.
    let apply = "<mo>\u{2061}</mo>";
    let minus = "<mo>\u{2212}</mo>";
    let theta = "<mi>\u{3b8}</mi>";
    let function = |name: &str| format!("<mi>{name}</mi>{apply}{theta}");
    let cubic = math(
        &format!("<mi>y</mi><mo>=</mo><msup><mi>x</mi><mn>3</mn></msup>{minus}<mi>x</mi>"),
        false,
    );
    let half_way = math(
        "<mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac>",
        false,
    );
    let small_angle = math(
        &format!("<mi>sin</mi>{apply}<mi>x</mi><mo>\u{2248}</mo><mi>x</mi>"),
        false,
    );
    let quadratic = math(
        &format!(
            "<mi>x</mi><mo>=</mo><mfrac><mrow>{minus}<mi>b</mi><mo>\u{b1}</mo><msqrt>\
             <msup><mi>b</mi><mn>2</mn></msup>{minus}<mn>4</mn><mi>a</mi><mi>c</mi></msqrt>\
             </mrow><mrow><mn>2</mn><mi>a</mi></mrow></mfrac>"
        ),
        true,
    );
    let root_two = math("<msqrt><mn>2</mn></msqrt>", false);
    let cube_root = math("<mroot><mn>27</mn><mn>3</mn></mroot>", false);
    let sequence = math(
        "<msub><mi>x</mi><mn>1</mn></msub><mo>,</mo><msub><mi>x</mi><mn>2</mn></msub>\
         <mo>,</mo><mo>\u{2026}</mo>",
        false,
    );
    let next_term = math(
        "<msub><mi>x</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow></msub>",
        false,
    );
    let one_half = math("<mfrac><mn>1</mn><mn>2</mn></mfrac>", false);
    let term = math("<msub><mi>x</mi><mi>i</mi></msub>", false);
    let squares = math(
        "<munderover><mo>\u{2211}</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi>\
         </munderover><msup><mi>i</mi><mn>2</mn></msup><mo>=</mo><mfrac><mrow><mi>n</mi>\
         <mo>(</mo><mi>n</mi><mo>+</mo><mn>1</mn><mo>)</mo><mo>(</mo><mn>2</mn><mi>n</mi>\
         <mo>+</mo><mn>1</mn><mo>)</mo></mrow><mn>6</mn></mfrac>",
        true,
    );
    let ten = math("<mi>n</mi><mo>=</mo><mn>10</mn>", false);
    let product = math(
        "<mfrac><mrow><mn>10</mn><mo>\u{b7}</mo><mn>11</mn><mo>\u{b7}</mo><mn>21</mn></mrow>\
         <mn>6</mn></mfrac>",
        false,
    );
    let matrix = math(
        &format!(
            "<mi>R</mi><mo>=</mo><mrow><mo>(</mo><mtable><mtr><mtd>{cos}</mtd><mtd>{minus}{sin}</mtd>\
             </mtr><mtr><mtd>{sin}</mtd><mtd>{cos}</mtd></mtr></mtable><mo>)</mo></mrow>",
            cos = function("cos"),
            sin = function("sin"),
        ),
        true,
    );
    let determinant = math(
        &format!(
            "<msup><mi>cos</mi><mn>2</mn></msup>{apply}{theta}<mo>+</mo><msup><mi>sin</mi>\
             <mn>2</mn></msup>{apply}{theta}<mo>=</mo><mn>1</mn>"
        ),
        false,
    );
    let bell = math(
        &format!(
            "<msubsup><mo>\u{222b}</mo><mrow>{minus}<mi>\u{221e}</mi></mrow><mi>\u{221e}</mi>\
             </msubsup><msup><mi>e</mi><mrow>{minus}<msup><mi>x</mi><mn>2</mn></msup></mrow>\
             </msup><mspace width=\"thinmathspace\"/><mi>d</mi><mi>x</mi><mo>=</mo><msqrt>\
             <mi>\u{3c0}</mi></msqrt>"
        ),
        true,
    );
    let power = math(
        "<mi>y</mi><mo>=</mo><msup><mi>x</mi><mi>n</mi></msup>",
        false,
    );
    let area = math(
        "<mfrac><mn>1</mn><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></mfrac>",
        false,
    );
    let root_curve = math(
        "<mi>y</mi><mo>=</mo><msqrt><mi>x</mi><mo>+</mo><mn>1</mn></msqrt>",
        false,
    );
    format!(
        "<h2 id=\"sums\">Sums and Roots</h2>\n\
         <p>The beam sweeps the curve {cubic}, which crosses the axis three times. Halfway \
         between <i>x</i> and 1 lies {half_way}, and a small angle has {small_angle}. Each \
         root of a quadratic is {quadratic} The square root {root_two} is near 1.414, and \
         the cube root {cube_root} is 3. In a sequence {sequence} each term {next_term} adds \
         {one_half} of the gap to {term}. The squares add up to {squares} For {ten} the sum \
         is 385, and the formula gives {product}, the same number.</p>\n\
         <p>A turn of the lens through an angle <i>\u{3b8}</i> moves each point by the \
         matrix {matrix} Its determinant is {determinant}, so a turn keeps every area. The \
         beam has a famous area under it: {bell} In the same way, the area under {power} \
         from 0 to 1 is {area}, and the area under {root_curve} takes one more step.</p>\n"
    )
}

/// The third chapter: the formulas.
fn chapter_three() -> String {
    let mut body = String::new();
    body.push_str("<section epub:type=\"chapter\" role=\"doc-chapter\">\n");
    body.push_str("<h1 id=\"distance\">Light and Distance</h1>\n");
    body.push_str(&paragraphs(60, 3));
    body.push_str("<h2 id=\"horizon\">The Distance to the Horizon</h2>\n");
    body.push_str(
        "<p>A light at a height of <i>h</i> metres shows to a distance of about \
         <math xmlns=\"http://www.w3.org/1998/Math/MathML\" alttext=\"d equals 3.57 times the square root of h\">\
         <mi>d</mi><mo>=</mo><mn>3.57</mn><msqrt><mi>h</mi></msqrt></math> kilometres.</p>\n",
    );
    body.push_str(&paragraphs(63, 3));
    body.push_str("<p>The keeper wrote the sum of two heights as a fraction:</p>\n");
    body.push_str(
        "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\">\
         <mfrac><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mn>2</mn></mfrac></math>\n",
    );
    body.push_str(
        "<p>A simpler rule, <math xmlns=\"http://www.w3.org/1998/Math/MathML\"><mi>x</mi><mo>+</mo><mn>1</mn></math>, \
         counts the extra hour of a winter night.</p>\n",
    );
    body.push_str(&sums_and_roots());
    body.push_str(&paragraphs(66, 10));
    body.push_str("<h3 id=\"flashes\">Counting the Flashes</h3>\n");
    body.push_str(&paragraphs(76, 10));
    body.push_str(
        "<p>The keeper went back to <a href=\"chapter1.xhtml#lamp-room\">the lamp room</a> \
         to check the clock<a epub:type=\"noteref\" role=\"doc-noteref\" href=\"#note-3\" id=\"ref-3\">3</a>.</p>\n",
    );
    body.push_str(
        "<aside epub:type=\"footnote\" role=\"doc-footnote\" id=\"note-3\">\
         <p>The clock lost a minute each week in cold weather.</p></aside>\n",
    );
    body.push_str("</section>\n");
    document("Light and Distance", &body)
}

const CHAPTERS: [(&str, &str); 3] = [
    ("chapter1.xhtml", "The Lamp Room"),
    ("chapter2.xhtml", "The Tide Tables"),
    ("chapter3.xhtml", "Light and Distance"),
];

fn nav() -> String {
    let items: String = CHAPTERS
        .iter()
        .map(|(file, title)| format!("<li><a href=\"text/{file}\">{title}</a></li>\n"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n\
         <html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\" xml:lang=\"en\" lang=\"en\">\n\
         <head><title>Contents</title></head>\n<body>\n\
         <nav epub:type=\"toc\" id=\"toc\"><h1>Contents</h1>\n<ol>\n{items}</ol>\n</nav>\n</body>\n</html>\n"
    )
}

fn package() -> String {
    let manifest: String = CHAPTERS
        .iter()
        .enumerate()
        .map(|(i, (file, _))| {
            let math = if i == 2 { " properties=\"mathml\"" } else { "" };
            format!(
                "    <item id=\"c{i}\" href=\"text/{file}\" media-type=\"application/xhtml+xml\"{math}/>\n"
            )
        })
        .collect();
    let spine: String = (0..CHAPTERS.len())
        .map(|i| format!("    <itemref idref=\"c{i}\"/>\n"))
        .collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\" xml:lang=\"en\">\n\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
         <dc:identifier id=\"uid\">urn:uuid:5a1e0b0c-7d2f-4c1e-9a3b-000000000b0b</dc:identifier>\n\
         <dc:title>{TITLE}</dc:title>\n<dc:creator>{AUTHOR}</dc:creator>\n<dc:language>en</dc:language>\n\
         <meta property=\"dcterms:modified\">2026-11-20T00:00:00Z</meta>\n\
         </metadata>\n<manifest>\n\
         <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n\
         <item id=\"css\" href=\"styles/book.css\" media-type=\"text/css\"/>\n\
         <item id=\"lens\" href=\"images/lens.jpg\" media-type=\"image/jpeg\"/>\n\
         <item id=\"ornament\" href=\"images/ornament.jpg\" media-type=\"image/jpeg\"/>\n\
         {manifest}</manifest>\n<spine>\n{spine}</spine>\n</package>\n"
    )
}

const CSS: &str = "p { margin: 0; text-indent: 1.5em }\n\
                   h1, h2, h3 { text-indent: 0 }\n\
                   blockquote p, li p, figcaption, .ornament { text-indent: 0 }\n\
                   .ornament { text-align: center }\n";

/// The files of the book: the path in the archive and the bytes, `mimetype` first.
pub fn files() -> Vec<(String, Vec<u8>)> {
    let mut files = vec![
        ("mimetype".to_owned(), b"application/epub+zip".to_vec()),
        (
            "META-INF/container.xml".to_owned(),
            b"<?xml version=\"1.0\"?>\n<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n<rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles>\n</container>\n".to_vec(),
        ),
        ("OEBPS/content.opf".to_owned(), package().into_bytes()),
        ("OEBPS/nav.xhtml".to_owned(), nav().into_bytes()),
        ("OEBPS/styles/book.css".to_owned(), CSS.as_bytes().to_vec()),
        (
            "OEBPS/images/lens.jpg".to_owned(),
            cover_jpeg_sized([214, 178, 92], [96, 70, 30], 320, 240),
        ),
        (
            "OEBPS/images/ornament.jpg".to_owned(),
            cover_jpeg_sized([120, 120, 120], [60, 60, 60], 120, 16),
        ),
    ];
    for (i, chapter) in [chapter_one(), chapter_two(), chapter_three()]
        .into_iter()
        .enumerate()
    {
        files.push((
            format!("OEBPS/text/{}", CHAPTERS[i].0),
            chapter.into_bytes(),
        ));
    }
    files
}

/// The EPUB file of the sample book.
pub fn epub() -> Vec<u8> {
    archive(files())
}

pub fn archive(files: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = crate::zip_options().compression_method(zip::CompressionMethod::Stored);
    let deflated = crate::zip_options();
    for (path, bytes) in files {
        let options = if path == "mimetype" { stored } else { deflated };
        zip.start_file(path, options).expect("a new entry");
        zip.write_all(&bytes).expect("the entry takes the bytes");
    }
    zip.finish().expect("the archive ends").into_inner()
}

#[cfg(test)]
#[path = "structure_tests.rs"]
mod tests;
