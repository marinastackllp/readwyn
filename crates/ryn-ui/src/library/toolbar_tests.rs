use super::*;

#[test]
fn the_label_of_add_books_settles_in_each_room() {
    let (label_room, least) = (141., 279.);
    for error in [-1., -0.4, 0., 0.4, 1.] {
        for tenth in 0..6000 {
            let without = tenth as f32 / 10.;
            let mut labelled = true;
            let mut forms = Vec::new();
            for _ in 0..4 {
                let room = if labelled {
                    (without - label_room + error).max(0.)
                } else {
                    without
                };
                labelled = SearchRoom { room, labelled }.fits_label(label_room, least);
                forms.push(labelled);
            }
            assert!(
                forms[1..].iter().all(|form| *form == forms[1]),
                "{without} px, an error of {error} px: {forms:?}"
            );
        }
    }
}

#[test]
fn the_label_of_add_books_goes_before_the_search_field_is_too_narrow() {
    let fits = |room| {
        SearchRoom {
            room,
            labelled: true,
        }
        .fits_label(163., 340.)
    };
    assert!(fits(340.), "the field holds its placeholder");
    assert!(!fits(339.), "the field holds it without the label");
    assert!(fits(170.), "the field holds it in neither form");
    assert!(!fits(159.));
}
