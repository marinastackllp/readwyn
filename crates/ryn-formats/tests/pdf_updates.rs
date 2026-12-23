use ryn_formats::pdf::read_metadata_bytes;

struct Pdf {
    bytes: Vec<u8>,
}

impl Pdf {
    fn new() -> Pdf {
        Pdf {
            bytes: b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n".to_vec(),
        }
    }

    fn object(&mut self, id: u32, body: &str) -> u32 {
        let at = self.bytes.len() as u32;
        self.bytes
            .extend_from_slice(format!("{id} 0 obj\n{body}\nendobj\n").as_bytes());
        at
    }

    fn stream(&mut self, id: u32, dict: &str, data: &[u8]) -> u32 {
        let at = self.bytes.len() as u32;
        self.bytes.extend_from_slice(
            format!("{id} 0 obj\n<< {dict} /Length {} >>\nstream\n", data.len()).as_bytes(),
        );
        self.bytes.extend_from_slice(data);
        self.bytes.extend_from_slice(b"\nendstream\nendobj\n");
        at
    }

    fn object_stream(&mut self, stream_id: u32, id: u32, object: &str) -> u32 {
        let header = format!("{id} 0 ");
        let data = format!("{header}{object}");
        self.stream(
            stream_id,
            &format!("/Type /ObjStm /N 1 /First {}", header.len()),
            data.as_bytes(),
        )
    }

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
