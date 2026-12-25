use super::*;

const REGULAR: u8 = 1;
const BOLD: u8 = 2;
const REFUSED: u8 = 9;

fn font(id: u64, family: &str, faces: &[u8]) -> AddedFont {
    AddedFont {
        id,
        family: family.into(),
        faces: faces.iter().map(|face| vec![id as u8, *face]).collect(),
    }
}

fn none_added() -> Added {
    Added {
        list: AddedFonts::new(),
        faces: Vec::new(),
    }
}

fn load(added: &mut Added, fonts: Vec<AddedFont>) -> Result<(), String> {
    load_faces(added, fonts, &[], |face| face[1] != REFUSED)
}

fn faces(added: &Added, id: u64) -> usize {
    let of = added.faces.iter().find(|(font, _)| *font == id);
    of.map_or(0, |(_, faces)| faces.len())
}

#[test]
fn a_refused_face_leaves_its_family_and_the_fonts_after_it_in_the_menus() {
    let mut added = none_added();
    let _ = load(
        &mut added,
        vec![
            font(1, "Cedar", &[REGULAR, REFUSED]),
            font(2, "Birch", &[REGULAR]),
            font(3, "Alder", &[REGULAR, BOLD]),
        ],
    );
    assert_eq!(
        added.list.shown(),
        [3, 2, 1].map(ReaderFont::Added),
        "each family shows, in the order of the names"
    );
    assert_eq!(faces(&added, 1), 1, "the refused face is not kept");
}

#[test]
fn a_new_face_that_loads_counts_also_beside_a_refused_face() {
    let mut added = none_added();
    load(&mut added, vec![font(1, "Cedar", &[REGULAR])]).expect("the regular face loads");
    assert_eq!(
        load(
            &mut added,
            vec![font(1, "Cedar", &[REGULAR, REFUSED, BOLD])]
        ),
        Ok(())
    );
    assert_eq!(faces(&added, 1), 2);
}

#[test]
fn a_removed_font_with_a_good_and_a_refused_face_shows_again_after_a_second_add() {
    let mut added = none_added();
    let file = || vec![font(1, "Cedar", &[REGULAR, REFUSED])];
    assert_eq!(load(&mut added, file()), Ok(()));
    added.list.hide(1);
    assert_eq!(load(&mut added, file()), Ok(()));
    assert_eq!(added.list.shown(), [ReaderFont::Added(1)]);
}

#[test]
fn a_font_whose_only_new_face_is_refused_gives_the_error() {
    let mut added = none_added();
    let refused = Err(ryn_text::text!("fonts-not-loaded").to_owned());
    assert_eq!(
        load(&mut added, vec![font(1, "Cedar", &[REFUSED])]),
        refused
    );
    assert!(added.list.shown().is_empty());

    load(&mut added, vec![font(1, "Cedar", &[REGULAR])]).expect("the regular face loads");
    added.list.hide(1);
    assert_eq!(
        load(&mut added, vec![font(1, "Cedar", &[REFUSED])]),
        refused
    );
    assert!(
        added.list.shown().is_empty(),
        "a font that the user removed stays away"
    );
}
