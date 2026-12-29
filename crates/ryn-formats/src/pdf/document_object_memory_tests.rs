use super::*;

const LIMIT: usize = 100_000;

fn object_stream(id: u32, objects: &[(u32, String)]) -> String {
    let (mut header, mut data) = (String::new(), String::new());
    for (number, object) in objects {
        header.push_str(&format!("{number} {} ", data.len()));
        data.push_str(object);
        data.push(' ');
    }
    format!(
        "{id} 0 obj << /Type /ObjStm /N {} /First {} /Length {} >>\nstream\n{header}{data}\nendstream endobj\n",
        objects.len(),
        header.len(),
        header.len() + data.len()
    )
}

fn load(objects: &str) -> Document {
    let file = format!(
        "%PDF-1.5\n1 0 obj << /Type /Catalog >> endobj\n{objects}\
        trailer << /Root 1 0 R >>\n%%EOF"
    );
    let limits = LoadLimits {
        object_memory: LIMIT,
        ..LoadLimits::of_file(file.len())
    };
    Document::load_within(file.as_bytes(), limits).unwrap()
}

fn memory(object: &Object) -> usize {
    size_of::<Object>()
        + match object {
            Object::Name(bytes) | Object::String(bytes) => bytes.len(),
            Object::Array(items) => items.iter().map(memory).sum(),
            Object::Dict(dict) => dict
                .0
                .iter()
                .map(|(key, value)| size_of::<Vec<u8>>() + key.len() + memory(value))
                .sum(),
            _ => 0,
        }
}

#[test]
fn sec_all_objects_of_a_document_share_one_limit_of_memory() {
    let small = "2 0 obj << /Title (Kept) >> endobj\n";
    let names = |count: usize| format!("[{}]", "/".repeat(count));
    let entries = |count: usize| format!("<<{}>>", "/A 1 ".repeat(count));
    let nested = |count: usize| format!("[{}]", "[1]".repeat(count));
    let cases = [
        (
            "one array of an object stream",
            object_stream(10, &[(20, names(5_000))]),
        ),
        (
            "one dictionary of an object stream",
            object_stream(10, &[(20, entries(5_000))]),
        ),
        (
            "long strings",
            object_stream(
                10,
                &[(
                    20,
                    format!("[{}]", format!("({})", "a".repeat(300)).repeat(500)),
                )],
            ),
        ),
        (
            "long keys",
            object_stream(
                10,
                &[(
                    20,
                    format!("<<{}>>", format!("/{} 1 ", "a".repeat(300)).repeat(500)),
                )],
            ),
        ),
        (
            "arrays in an array",
            object_stream(10, &[(20, nested(2_500))]),
        ),
        (
            "many arrays of one object stream",
            object_stream(10, &(20..40).map(|id| (id, names(300))).collect::<Vec<_>>()),
        ),
        (
            "many object streams",
            (10..30)
                .map(|id| object_stream(id, &[(id + 100, names(300))]))
                .collect(),
        ),
        (
            "many small objects of an object stream",
            object_stream(
                10,
                &(20..5_020).map(|id| (id, "1".into())).collect::<Vec<_>>(),
            ),
        ),
        (
            "an array of the file",
            format!("10 0 obj {} endobj\n", names(5_000)),
        ),
        (
            "many small objects of the file",
            (10..5_010)
                .map(|id| format!("{id} 0 obj 1 endobj\n"))
                .collect(),
        ),
    ];
    let mut over = Vec::new();
    for (what, objects) in cases {
        let document = load(&format!("{small}{objects}"));
        let held: usize = document.objects.values().map(memory).sum();
        if held > LIMIT {
            over.push(format!("{what}: {held} bytes"));
        }
        let title = document
            .object(2)
            .as_dict()
            .and_then(|info| info.get(b"Title"));
        assert_eq!(title, Some(&Object::String(b"Kept".to_vec())), "{what}");
    }
    assert!(over.is_empty(), "{over:#?}");
}

#[test]
fn sec_an_object_over_the_limit_does_not_take_the_objects_after_it() {
    let large = format!("10 0 obj [{}] endobj\n", "/".repeat(5_000));
    let document = load(&format!("{large}2 0 obj << /Title (Kept) >> endobj\n"));
    assert_eq!(document.object(10), &Object::Null);
    let title = document
        .object(2)
        .as_dict()
        .and_then(|info| info.get(b"Title"));
    assert_eq!(title, Some(&Object::String(b"Kept".to_vec())));
}

#[test]
fn sec_the_decoded_object_stream_counts_while_its_objects_are_read() {
    let array = |blanks: usize| format!("[{}{}]", " ".repeat(blanks), "/".repeat(700));
    let document = load(&object_stream(10, &[(20, array(50_000))]));
    assert_eq!(document.object(20), &Object::Null);

    let small: String = (10..15)
        .map(|id| object_stream(id, &[(id + 100, format!("{}7", " ".repeat(50_000)))]))
        .collect();
    let document = load(&small);
    for id in 110..115 {
        assert_eq!(document.object(id), &Object::Int(7), "object {id}");
    }
}

#[test]
fn the_limit_leaves_room_for_the_largest_manuals() {
    for (pages, file_len, need) in [
        (5_364, 26_664_929, 347_767_356),
        (12_940, 76_581_404, 476_888_010),
        (17_597, 132_230_850, 1_002_351_441),
    ] {
        let limit = object_memory_limit(file_len);
        assert!(need < limit, "{pages} pages need {need} bytes of {limit}");
    }
    assert_eq!(object_memory_limit(260_000), MIN_OBJECT_MEMORY);
    assert_eq!(object_memory_limit(usize::MAX), MAX_OBJECT_MEMORY);
}
