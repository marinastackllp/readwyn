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
        Some(Destination {
            page: 0,
            left: None,
            top: None,
            lower_right: None
        })
    );
    assert_eq!(
        outline[0].children[0].destination,
        Some(Destination {
            page: 1,
            left: None,
            top: Some(150.0),
            lower_right: None
        })
    );
    assert_eq!(outline[1].title, "Two");
    assert_eq!(
        outline[1].destination,
        Some(Destination {
            page: 1,
            left: Some(0.0),
            top: Some(300.0),
            lower_right: None
        })
    );
    let links = nav.links(&pages[0]);
    assert_eq!(links.len(), 2);
    let area = links[0].areas[0];
    assert_eq!((area.y0, area.y1), (80.0, 100.0));
    assert_eq!(
        links[0].target,
        LinkTarget::Internal(Destination {
            page: 1,
            left: Some(0.0),
            top: Some(300.0),
            lower_right: None
        })
    );
    assert_eq!(links[1].target, LinkTarget::Uri("https://x.org".into()));
}

#[test]
fn reads_a_name_tree_whose_nodes_share_arrays_once() {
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
        Some(Destination {
            page: 0,
            left: None,
            top: None,
            lower_right: None
        })
    );
    assert_eq!(
        nav.destination(&Object::String(b"b".to_vec())),
        Some(Destination {
            page: 1,
            left: Some(0.0),
            top: Some(300.0),
            lower_right: None
        })
    );
    let links = nav.links(&pages[0]);
    assert_eq!(
        links[0].target,
        LinkTarget::Internal(Destination {
            page: 1,
            left: None,
            top: None,
            lower_right: None
        })
    );
}

#[test]
fn reads_an_array_that_two_chains_of_references_share_once() {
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
        Some(Destination {
            page: 0,
            left: None,
            top: None,
            lower_right: None
        })
    );
}

#[test]
fn the_top_of_a_destination_on_a_sideways_page_comes_from_its_left_value() {
    let doc = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
            2 0 obj << /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /MediaBox [0 0 612 792] >> endobj\n\
            3 0 obj << /Type /Page /Rotate 90 >> endobj\n\
            4 0 obj << /Type /Page /Rotate 180 >> endobj\n\
            5 0 obj << /Type /Page /Rotate 270 >> endobj\n";
    let doc = Document::load(doc.as_bytes()).unwrap();
    let pages = doc.pages();
    let nav = Navigator::new(&doc, &pages);
    let place = |page: i64, kind: &[u8], numbers: &[Option<i64>]| {
        let mut items = vec![Object::Int(page), Object::Name(kind.to_vec())];
        items.extend(numbers.iter().map(|n| n.map_or(Object::Null, Object::Int)));
        let destination = nav.destination(&Object::Array(items)).unwrap();
        (destination.left, destination.top)
    };
    let top = |page, kind, numbers| place(page, kind, numbers).1;
    for page in [0, 2] {
        assert_eq!(top(page, b"FitH", &[Some(720)]), None);
        assert_eq!(top(page, b"FitBH", &[Some(720)]), None);
        assert_eq!(top(page, b"XYZ", &[None, Some(700), None]), None);
    }
    assert_eq!(top(0, b"XYZ", &[Some(100), None, None]), Some(100.0));
    assert_eq!(top(2, b"XYZ", &[Some(100), None, None]), Some(512.0));
    let both = [Some(100), Some(700), None];
    assert_eq!(place(0, b"XYZ", &both), (Some(700.0), Some(100.0)));
    assert_eq!(place(2, b"XYZ", &both), (Some(92.0), Some(512.0)));
    assert_eq!(top(0, b"FitV", &[Some(100)]), Some(100.0));
    let rectangle = [Some(100), Some(200), Some(300), Some(500)];
    assert_eq!(top(0, b"FitR", &rectangle), Some(100.0));
    assert_eq!(top(2, b"FitR", &rectangle), Some(312.0));
    assert_eq!(top(1, b"FitR", &rectangle), Some(200.0));
    assert_eq!(top(1, b"FitH", &[Some(720)]), Some(720.0));
}

#[test]
fn a_link_has_one_area_for_each_quadrilateral_inside_its_rectangle() {
    let doc = "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
            2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
            3 0 obj << /Type /Page /Annots [5 0 R 6 0 R 7 0 R] >> endobj\n\
            5 0 obj << /Subtype /Link /Rect [10 700 100 724] /Dest [0 /Fit] /QuadPoints \
            [60 725 100 725 60 712 100 712 10 712 40 712 10 700 40 700] >> endobj\n\
            6 0 obj << /Subtype /Link /Rect [10 700 100 724] /Dest [0 /Fit] /QuadPoints \
            [60 624 100 624 60 612 100 612] >> endobj\n\
            7 0 obj << /Subtype /Link /Rect [10 700 100 724] /Dest [0 /Fit] /QuadPoints \
            [60 724 100 724 60 712] >> endobj\n";
    let doc = Document::load(doc.as_bytes()).unwrap();
    let pages = doc.pages();
    let areas: Vec<Vec<[f64; 4]>> = Navigator::new(&doc, &pages)
        .links(&pages[0])
        .iter()
        .map(|link| {
            link.areas
                .iter()
                .map(|a| [a.x0, a.y0, a.x1, a.y1])
                .collect()
        })
        .collect();
    let rect = [10.0, 76.0, 100.0, 100.0];
    assert_eq!(
        areas,
        [
            vec![[60.0, 75.0, 100.0, 88.0], [10.0, 88.0, 40.0, 100.0]],
            vec![rect],
            vec![rect],
        ]
    );
}

#[test]
fn many_links_that_share_one_quadrilateral_array_keep_their_rectangle() {
    let doc = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
            2 0 obj << /Type /Pages /Kids [3 0 R] /MediaBox [0 0 600 800] >> endobj\n\
            3 0 obj << /Type /Page /Annots [{}] >> endobj\n\
            5 0 obj << /Subtype /Link /Rect [0 0 9 9] /Dest [0 /Fit] /QuadPoints 6 0 R >> endobj\n\
            6 0 obj [{}] endobj\n",
        "5 0 R ".repeat(1_000),
        "1 1 1 1 1 1 1 1 ".repeat(1_000)
    );
    let doc = Document::load(doc.as_bytes()).unwrap();
    let pages = doc.pages();
    let links = Navigator::new(&doc, &pages).links(&pages[0]);
    assert_eq!(links.len(), 1_000);
    assert_eq!(links.last().unwrap().areas.len(), 1);
    let areas: usize = links.iter().map(|link| link.areas.len()).sum();
    assert!(areas <= MAX_QUADRILATERALS + links.len(), "{areas}");
}
