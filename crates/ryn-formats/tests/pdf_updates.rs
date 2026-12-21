//! A PDF that a PDF editor changed and saved as an incremental update (ISO 32000-1,
//! 7.5.6): of two definitions of an object, the one later in the file wins, also when
//! the later one or the earlier one is in an object stream.

use ryn_formats::pdf::read_metadata_bytes;

/// A PDF writer of the test: the bytes, and the offset of each object for the
/// cross-reference streams.
struct Pdf {
    bytes: Vec<u8>,
}

impl Pdf {
    fn new() -> Pdf {
        Pdf {
            bytes: b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n".to_vec(),
        }
    }

    /// Writes `id 0 obj ... endobj` and returns its offset.
    fn object(&mut self, id: u32, body: &str) -> u32 {
        let at = self.bytes.len() as u32;
        self.bytes
            .extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
        at
    }

    /// Writes a stream object with the dictionary entries `dict` and the data `data`.
    fn stream(&mut self, id: u32, dict: &str, data: &[u8]) -> u32 {
        let at = self.bytes.len() as u32;
        self.bytes.extend_from_slice(
            format!("{id} 0 obj\n<< {dict} /Length {} >>\nstream\n", data.len()).as_bytes(),
        );
        self.bytes.extend_from_slice(data);
        self.bytes.extend_from_slice(b"\nendstream\nendobj\n");
        at
    }

    /// An object stream that holds object `id` with the text `object`.
    fn object_stream(&mut self, stream_id: u32, id: u32, object: &str) -> u32 {
        let header = format!("{id} 0 ");
        let data = format!("{header}{object}");
        self.stream(
            stream_id,
            &format!("/Type /ObjStm /N 1 /First {}", header.len()),
            data.as_bytes(),
        )
    }

    /// A cross-reference stream (`/W [1 4 2]`) with `entries` of `(type, field 2, field
    /// 3)`, then `startxref` and `%%EOF`.
    fn xref_stream(&mut self, id: u32, dict: &str, entries: &[(u8, u32, u16)]) -> u32 {
        let mut data = Vec::new();
        for (kind, field, index) in entries {
            data.push(*kind);
            data.extend_from_slice(&field.to_be_bytes());
            data.extend_from_slice(&index.to_be_bytes());
        }
        let at = self.stream(id, &format!("/Type /XRef /W [1 4 2] {dict}"), &data);
        self.bytes
            .extend_from_slice(format!("startxref\n{at}\n%%EOF\n").as_bytes());
        at
    }

    /// The catalog (1), the page tree (2), and one page (3).
    fn pages(&mut self) -> [u32; 3] {
        [
            self.object(1, "<< /Type /Catalog /Pages 2 0 R >>"),
            self.object(2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
            self.object(3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] >>"),
        ]
    }
}

const OLD_INFO: &str = "<< /Title (Untitled draft) /Author (Unknown) >>";
const NEW_INFO: &str = "<< /Title (Pride and Prejudice) /Author (Jane Austen) >>";

/// The update: object stream 7 holds the new Info dictionary (object 4), and the
/// cross-reference stream 8 points object 4 to it.
fn update(pdf: &mut Pdf, previous_xref: u32) {
    let at7 = pdf.object_stream(7, 4, NEW_INFO);
    let at8 = pdf.bytes.len() as u32;
    pdf.xref_stream(
        8,
        &format!("/Size 9 /Index [4 1 7 2] /Root 1 0 R /Info 4 0 R /Prev {previous_xref}"),
        &[(2, 7, 0), (1, at7, 0), (1, at8, 0)],
    );
}

#[test]
fn an_updated_info_in_a_later_object_stream_wins() {
    // The original file: the Info dictionary (object 4) is in object stream 5.
    let mut pdf = Pdf::new();
    let [at1, at2, at3] = pdf.pages();
    let at5 = pdf.object_stream(5, 4, OLD_INFO);
    let at6 = pdf.bytes.len() as u32;
    pdf.xref_stream(
        6,
        "/Size 7 /Root 1 0 R /Info 4 0 R",
        &[
            (0, 0, 0xFFFF),
            (1, at1, 0),
            (1, at2, 0),
            (1, at3, 0),
            (2, 5, 0),
            (1, at5, 0),
            (1, at6, 0),
        ],
    );
    // An incremental update, as a PDF editor saves a change of the document properties.
    update(&mut pdf, at6);

    let meta = read_metadata_bytes(&pdf.bytes).unwrap();
    assert_eq!(
        meta.title.as_deref(),
        Some("Pride and Prejudice"),
        "the title must come from the incremental update, not from the first object \
         stream that defines the Info dictionary"
    );
    assert_eq!(meta.authors, ["Jane Austen"]);
}

#[test]
fn an_updated_info_in_an_object_stream_wins_over_the_old_direct_one() {
    // The original file: the Info dictionary (object 4) is a direct object.
    let mut pdf = Pdf::new();
    let [at1, at2, at3] = pdf.pages();
    let at4 = pdf.object(4, OLD_INFO);
    let at6 = pdf.bytes.len() as u32;
    pdf.xref_stream(
        6,
        "/Size 7 /Root 1 0 R /Info 4 0 R",
        &[
            (0, 0, 0xFFFF),
            (1, at1, 0),
            (1, at2, 0),
            (1, at3, 0),
            (1, at4, 0),
            (0, 0, 0),
            (1, at6, 0),
        ],
    );
    update(&mut pdf, at6);

    let meta = read_metadata_bytes(&pdf.bytes).unwrap();
    assert_eq!(
        meta.title.as_deref(),
        Some("Pride and Prejudice"),
        "the newer Info dictionary of the update must win over the old direct one"
    );
    assert_eq!(meta.authors, ["Jane Austen"]);
}
