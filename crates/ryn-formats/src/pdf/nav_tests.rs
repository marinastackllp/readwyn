use super::*;

const DOC: &str = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R /Outlines 10 0 R \
        /Names << /Dests << /Names [(ch2) [4 0 R /XYZ 0 500 0]] >> >> >> endobj\n\
        2 0 obj << /Type /Pages /Kids [3 0 R 4 0 R] /MediaBox [0 0 600 800] >> endobj\n\
        3 0 obj << /Type /Page /Annots [5 0 R 6 0 R] >> endobj\n\
        4 0 obj << /Type /Page >> endobj\n\
        5 0 obj << /Subtype /Link /Rect [10 700 100 720] /Dest (ch2) >> endobj\n\
        6 0 obj << /Subtype /Link /Rect [10 600 100 620] /A << /S /URI /URI (https://x.org) >> >> endobj\n\
        10 0 obj << /First 11 0 R >> endobj\n\
        11 0 obj << /Title (One) /Dest [3 0 R /Fit] /Next 12 0 R /First 13 0 R >> endobj\n\
        12 0 obj << /Title <FEFF00540077006F> /A << /S /GoTo /D (ch2) >> /Next 11 0 R >> endobj\n\
        13 0 obj << /Title (One.1) /Dest [4 0 R /FitH 650] >> endobj\n";

#[test]
fn reads_the_outline_and_links() {
    let doc = Document::load(DOC.as_bytes()).unwrap();
    let pages = doc.pages();
    let nav = Navigator::new(&doc, &pages);
    let outline = nav.outline();
    assert_eq!(outline.len(), 2, "the cycle back to 11 stops");
    assert_eq!(outline[0].title, "One");
    assert_eq!(
        outline[0].destination,
        Some(Destination { page: 0, top: None })
    );
    assert_eq!(
        outline[0].children[0].destination,
        Some(Destination {
            page: 1,
            top: Some(150.0)
        })
    );
    assert_eq!(outline[1].title, "Two");
    assert_eq!(
        outline[1].destination,
        Some(Destination {
            page: 1,
            top: Some(300.0)
        })
    );
    let links = nav.links(&pages[0]);
    assert_eq!(links.len(), 2);
    assert_eq!((links[0].y0, links[0].y1), (80.0, 100.0));
    assert_eq!(
        links[0].target,
        LinkTarget::Internal(Destination {
            page: 1,
            top: Some(300.0)
        })
    );
    assert_eq!(links[1].target, LinkTarget::Uri("https://x.org".into()));
}

#[test]
fn reads_a_name_tree_whose_nodes_share_arrays_once() {
    // Two kids of the root share one `Names` array (object 6), and the root names
    // its `Kids` array by reference (object 5) twice through an inline kid. Each
    // name still resolves, and a link to page 1 by number resolves too.
    let doc = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R \
            /Names << /Dests << /Kids 5 0 R >> >> >> endobj\n\
            2 0 obj << /Type /Pages /Kids [3 0 R 4 0 R] /MediaBox [0 0 600 800] >> endobj\n\
            3 0 obj << /Type /Page /Annots [7 0 R] >> endobj\n\
            4 0 obj << /Type /Page >> endobj\n\
            5 0 obj [<< /Names 6 0 R >> << /Names 6 0 R >> << /Kids 5 0 R >>] endobj\n\
            6 0 obj [(a) [3 0 R /Fit] (b) [4 0 R /XYZ 0 500 0]] endobj\n\
            7 0 obj << /Subtype /Link /Rect [0 0 1 1] /Dest [1 /Fit] >> endobj\n";
    let doc = Document::load(doc.as_bytes()).unwrap();
    let pages = doc.pages();
    let nav = Navigator::new(&doc, &pages);
    assert_eq!(
        nav.destination(&Object::String(b"a".to_vec())),
        Some(Destination { page: 0, top: None })
    );
    assert_eq!(
        nav.destination(&Object::String(b"b".to_vec())),
        Some(Destination {
            page: 1,
            top: Some(300.0)
        })
    );
    let links = nav.links(&pages[0]);
    assert_eq!(
        links[0].target,
        LinkTarget::Internal(Destination { page: 1, top: None })
    );
}

#[test]
fn reads_an_array_that_two_chains_of_references_share_once() {
    // Objects 10 and 11 both refer to object 12, the `Kids` array of two kids. The
    // walk reads object 12 once: two root kids, one kid of object 12, and its one
    // name pair are four steps.
    let doc = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
            2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
            3 0 obj << /Type /Page >> endobj\n\
            10 0 obj 12 0 R endobj\n\
            11 0 obj 12 0 R endobj\n\
            12 0 obj [<< /Names [(a) [3 0 R /Fit]] >>] endobj\n";
    let doc = Document::load(doc.as_bytes()).unwrap();
    let tree = Object::Dict(Dict(vec![(
        b"Kids".to_vec(),
        Object::Array(vec![
            Object::Dict(Dict(vec![(b"Kids".to_vec(), Object::Ref(10, 0))])),
            Object::Dict(Dict(vec![(b"Kids".to_vec(), Object::Ref(11, 0))])),
        ]),
    )]));
    let mut names = HashMap::new();
    let mut walk = NameWalk {
        seen: HashSet::new(),
        steps: 0,
    };
    collect_names(&doc, &tree, &mut names, &mut walk, 0);
    assert_eq!(walk.steps, 4);
    assert_eq!(names.len(), 1);
    assert!(names.contains_key(b"a".as_slice()));
}

#[test]
fn skips_a_link_whose_rectangle_is_not_four_numbers() {
    let doc = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
            2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
            3 0 obj << /Type /Page /Annots [5 0 R 6 0 R] >> endobj\n\
            5 0 obj << /Subtype /Link /Rect 9 0 R /A << /S /URI /URI (https://a.org) >> >> endobj\n\
            6 0 obj << /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (https://b.org) >> >> endobj\n\
            9 0 obj [0 0 1 1 2 3] endobj\n";
    let doc = Document::load(doc.as_bytes()).unwrap();
    let pages = doc.pages();
    let nav = Navigator::new(&doc, &pages);
    let links = nav.links(&pages[0]);
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].target, LinkTarget::Uri("https://b.org".into()));
}

#[test]
fn a_name_over_the_limit_has_no_destination() {
    let long = "x".repeat(MAX_NAME_BYTES + 1);
    let doc = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R \
             /Names << /Dests << /Names [({long}) [3 0 R /Fit] (b) [3 0 R /Fit]] >> >> >> endobj\n\
             2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
             3 0 obj << /Type /Page >> endobj\n"
    );
    let doc = Document::load(doc.as_bytes()).unwrap();
    let pages = doc.pages();
    let nav = Navigator::new(&doc, &pages);
    assert_eq!(nav.destination(&Object::String(long.into_bytes())), None);
    assert_eq!(
        nav.destination(&Object::String(b"b".to_vec())),
        Some(Destination { page: 0, top: None })
    );
}
