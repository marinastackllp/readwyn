use super::*;

fn ids(list: &[u64]) -> Vec<BookId> {
    list.iter().map(|&i| BookId(i)).collect()
}

#[test]
fn cmd_click_adds_a_book_and_takes_it_out_again() {
    let mut selection = Selection::default();
    selection.toggle(BookId(3));
    selection.toggle(BookId(5));
    assert_eq!(selection.len(), 2);
    selection.toggle(BookId(3));
    assert!(!selection.contains(BookId(3)));
    assert_eq!(selection.len(), 1);
}

#[test]
fn shift_click_selects_from_the_last_selected_book_in_the_order_of_the_list() {
    let order = ids(&[9, 4, 7, 1, 8, 2]);
    let rows: Vec<Vec<BookId>> = order.iter().map(|&book| vec![book]).collect();
    let mut selection = Selection::default();
    selection.toggle(BookId(4));
    selection.extend_to(BookId(8), &rows);
    assert_eq!(selection.in_order(&order), ids(&[4, 7, 1, 8]));
    selection.clear();
    selection.toggle(BookId(2));
    selection.extend_to(BookId(1), &rows);
    assert_eq!(selection.in_order(&order), ids(&[1, 8, 2]));
    selection.clear();
    selection.extend_to(BookId(7), &rows);
    assert_eq!(selection.in_order(&order), ids(&[7]));
    selection.extend_to(BookId(8), &rows);
    assert_eq!(selection.in_order(&order), ids(&[7, 1, 8]));
    selection.retain(|book| *book != BookId(7));
    selection.extend_to(BookId(9), &rows);
    assert_eq!(
        selection.in_order(&order),
        ids(&[9, 1, 8]),
        "the start of the last click left the list"
    );
}

#[test]
fn select_all_and_retain_follow_the_books_that_show() {
    let mut selection = Selection::default();
    selection.select_all(&ids(&[1, 2, 3]));
    assert_eq!(selection.len(), 3);
    selection.retain(|b| *b != BookId(2));
    assert_eq!(selection.in_order(&ids(&[3, 2, 1])), ids(&[3, 1]));
}

#[test]
fn the_toast_of_a_removal_says_how_many_books_went() {
    assert_eq!(removed(3), "Removed 3 books.");
    assert_eq!(removed(1), "Removed 1 book.");
}

#[test]
fn the_bar_and_the_remove_alert_count_the_books() {
    assert_eq!(bar_label(12), "12 books selected");
    let titles: Vec<String> = ["Persuasion", "Piranesi", "Klara and the Sun", "Walden"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let (title, text, button) = remove_alert(&titles, "Home library", 9, 0, Some("Kobo"));
    assert_eq!(title, "Remove 4 books from Home library?");
    assert_eq!(
        text,
        "“Persuasion”, “Piranesi”, “Klara and the Sun” and 1 other book go, with their files and 9 highlights. The copies on your Kobo stay. The toast after the removal offers Undo for a few seconds. Then you can’t bring them back. Their data leaves the disk when you free the space of the library."
    );
    assert_eq!(button, "Remove 4 books");
    let (_, text, _) = remove_alert(&titles[..2], "Home library", 0, 0, None);
    assert_eq!(
        text,
        "“Persuasion” and “Piranesi” go, with their files. The toast after the removal offers Undo for a few seconds. Then you can’t bring them back. Their data leaves the disk when you free the space of the library."
    );
}

fn shared() -> BooksDetails {
    BooksDetails {
        books: 12,
        authors: Shared::Mixed,
        series: Shared::Mixed,
        publisher: Shared::Same(Some("Penguin".into())),
        pubdate: Shared::Mixed,
        language: Shared::Same(Some("eng".into())),
        genres: Shared::Mixed,
        tags: Shared::Same(vec!["book club".into()]),
        section: Shared::Same(None),
    }
}

pub(crate) fn form() -> ManyForm {
    ManyForm::new(
        ryn_api::LibraryId("home".into()),
        (1..=12).map(BookId).collect(),
        vec![
            "Persuasion".into(),
            "Piranesi".into(),
            "Klara".into(),
            "Emma".into(),
        ],
        vec![None; 4],
        &[
            "Jane Austen".into(),
            "Susanna Clarke".into(),
            "Kazuo Ishiguro".into(),
            "A".into(),
            "B".into(),
            "C".into(),
        ],
        shared(),
        "Title, A to Z".into(),
    )
}

#[test]
fn a_field_with_different_values_shows_mixed_values_and_is_unchanged() {
    let form = form();
    assert_eq!(
        form.heading,
        "12 books · Jane Austen, Susanna Clarke and 4 other authors"
    );
    assert_eq!(form.title(), "Edit details of 12 books");
    assert_eq!(form.more_line().as_deref(), Some("and 9 more"));
    assert_eq!(form.placeholder(ManyField::Authors), "Mixed values");
    assert_eq!(form.placeholder(ManyField::Series), "Mixed values");
    assert_eq!(form.placeholder(ManyField::Tags), "Add tag");
    assert_eq!(form.tags.names, ["book club"]);
    assert_eq!(form.publisher, "Penguin");
    assert_eq!(form.changes(), 0);
    assert_eq!(form.edit().unwrap(), BooksEdit::default());
    assert_eq!(form.save_label(), "Save 12 books");

    let two = ManyForm::new(
        ryn_api::LibraryId("home".into()),
        vec![BookId(1), BookId(2)],
        vec!["Persuasion".into(), "Emma".into()],
        vec![None; 2],
        &["Jane Austen".into()],
        shared(),
        "Title, A to Z".into(),
    );
    assert_eq!(two.more_line(), None, "the sheet names each book");
}

#[test]
fn adding_a_tag_keeps_the_other_tags_and_counts_one_change() {
    let mut form = form();
    form.set_mode(ManyField::Tags, Mode::Add);
    assert!(form.tags.names.is_empty());
    form.tags.names.push("To sort".into());
    form.published = "1871".into();
    assert_eq!(form.changes(), 2);
    assert_eq!(
        form.was(ManyField::Tags),
        Some(Was::Note("Each book keeps its other tags.".into()))
    );
    assert_eq!(
        form.was(ManyField::Published),
        Some(Was::Was("Mixed values".into()))
    );
    let edit = form.edit().unwrap();
    assert_eq!(edit.tags, Some(NamesChange::Add(vec!["To sort".into()])));
    assert_eq!(edit.pubdate, Some(Some("1871".into())));
    assert_eq!(edit.authors, None);
    assert_eq!(form.discard_title(), "Discard 2 changes?");
    assert_eq!(
        form.discard_text(),
        "The published date and the tags go back to what they were."
    );
    form.undo(ManyField::Tags);
    assert_eq!(form.changes(), 1);
    assert_eq!(
        form.discard_text(),
        "The published date goes back to what it was."
    );
}

#[test]
fn number_in_order_names_the_numbers_and_the_order() {
    let mut form = form();
    let note = "1 to 12, in the order of the library: Title, A to Z";
    assert_eq!(form.was(ManyField::Number), None);
    assert_eq!(form.number_note(), note, "before the box has its tick");
    form.series = "Austen’s novels".into();
    form.number_in_order = true;
    assert_eq!(
        form.was(ManyField::Number),
        Some(Was::Note(note.to_owned()))
    );
    let edit = form.edit().unwrap();
    assert_eq!(edit.series, Some(Some("Austen’s novels".into())));
    assert_eq!(edit.number_from, Some(1.));
    form.number_from = "two".into();
    assert!(form.edit().is_err());
}

#[test]
fn a_typed_name_joins_the_list_once() {
    let mut form = form();
    form.set_mode(ManyField::Tags, Mode::Add);
    form.add_name(ManyField::Tags, "  To sort ");
    form.add_name(ManyField::Tags, "to SORT");
    form.add_name(ManyField::Tags, "   ");
    assert_eq!(form.tags.names, ["To sort"]);
    form.remove_name(ManyField::Tags, 1);
    assert_eq!(form.tags.names, ["To sort"]);
    form.remove_name(ManyField::Tags, 0);
    assert!(form.tags.names.is_empty());
}

#[test]
fn a_text_field_reads_and_takes_its_text_and_from_turns_on_number_in_order() {
    let mut form = form();
    assert_eq!(form.text(ManyText::Publisher), "Penguin");
    assert_eq!(form.text(ManyText::From), "1");
    form.set_text(ManyText::Series, "Gaslight".into());
    assert_eq!(form.series, "Gaslight");
    assert!(!form.number_in_order);
    form.set_text(ManyText::From, "3".into());
    assert_eq!(form.number_from, "3");
    assert!(form.number_in_order);
    form.set_text(ManyText::Published, "2001".into());
    assert_eq!(form.text(ManyText::Published), "2001");
    assert_eq!(ManyText::From.field(), ManyField::Number);
}

#[test]
fn a_text_field_has_the_placeholder_of_its_field_and_from_shows_1() {
    let form = form();
    assert_eq!(form.text_placeholder(ManyText::From), "1");
    assert_eq!(form.text_placeholder(ManyText::Series), "Mixed values");
    assert_eq!(form.text_placeholder(ManyText::Publisher), "Not set");
}

#[test]
fn cancel_of_many_books_asks_first_only_with_changes() {
    let mut form = form();
    assert!(!form.needs_discard_confirm());
    form.series = "Gaslight".into();
    assert!(form.needs_discard_confirm());
}

#[test]
fn the_section_menu_checks_the_section_that_the_books_share() {
    let mut form = form();
    let chosen = |form: &ManyForm| -> Vec<SectionItem> {
        form.section_menu()
            .into_iter()
            .filter(|item| {
                matches!(
                    item,
                    SectionItem::Automatic { chosen: true, .. }
                        | SectionItem::Genre { chosen: true, .. }
                )
            })
            .collect()
    };
    let menu = form.section_menu();
    assert_eq!(
        menu[0],
        SectionItem::Automatic {
            label: "Automatic".into(),
            chosen: true
        }
    );
    assert_eq!(menu[1], SectionItem::Rule);
    assert_eq!(chosen(&form).len(), 1);
    assert_eq!(form.section_text(), "Automatic");
    let genre = ryn_api::Family::ALL[0].genres().next().unwrap();
    form.section = Some(Some(genre));
    assert_eq!(
        chosen(&form),
        [SectionItem::Genre {
            genre,
            chosen: true
        }]
    );
    form.section = None;
    form.shared.section = Shared::Mixed;
    assert!(chosen(&form).is_empty());
    assert_eq!(form.section_text(), "Mixed values");
}

#[test]
fn a_save_sends_only_the_changes_and_makes_no_call_without_one() {
    let mut form = form();
    assert_eq!(form.save(), Ok(None));
    form.publisher = "Faber".into();
    let one_change = form.save().unwrap().expect("one change is enough");
    assert_eq!(one_change.edit.publisher, Some(Some("Faber".into())));
    form.language = Some(Some("fra".into()));
    form.section = Some(Some(Genre::Fantasy));
    assert_eq!(
        form.save(),
        Ok(Some(SaveManyRequest {
            library: LibraryId("home".into()),
            books: (1..=12).map(BookId).collect(),
            edit: BooksEdit {
                publisher: Some(Some("Faber".into())),
                language: Some(Some("fra".into())),
                section: Some(Some(Genre::Fantasy)),
                ..BooksEdit::default()
            },
        }))
    );
    form.number_in_order = true;
    form.number_from = "two".into();
    assert!(form.save().is_err());
}

#[test]
fn the_language_choice_says_mixed_values_the_language_or_not_set() {
    let mut form = form();
    assert_eq!(form.language_text(), ("English".to_owned(), true));
    form.shared.language = Shared::Mixed;
    assert_eq!(form.language_text(), ("Mixed values".to_owned(), false));
    form.language = Some(None);
    assert_eq!(form.language_text(), ("Not set".to_owned(), false));
    form.language = Some(Some("fra".into()));
    assert_eq!(form.language_text(), ("French".to_owned(), true));
}

#[test]
fn the_bar_names_the_selection_and_a_new_shelf_is_said() {
    assert_eq!(bar_spoken(2), "Actions for the 2 books selected");
    assert_eq!(shelf_added(2, "Saga"), "Added 2 books to Saga");
}

#[test]
fn a_status_of_the_selection_says_the_books_and_the_status() {
    assert_eq!(
        status_set(2, Some(ryn_api::ReadingStatus::NextUp)),
        "Status of 2 books set to Next up"
    );
    assert_eq!(status_set(3, None), "Status of 3 books set to No status");
}

#[test]
fn the_menu_of_the_authors_to_remove_holds_only_the_authors_of_the_books() {
    let library: Vec<FacetValue> = [("Franz Kafka", 4), ("Jane Austen", 9)]
        .map(|(name, count)| FacetValue {
            value: name.into(),
            count,
        })
        .into();
    let mut form = form();
    form.book_authors = vec!["Jane Austen".into()];
    let names = |form: &ManyForm, typed: &str| -> Vec<String> {
        let choices = form.author_choices(&library, typed);
        choices.iter().map(|c| c.name().to_owned()).collect()
    };
    assert_eq!(names(&form, "a"), ["Jane Austen", "a"]);
    assert_eq!(names(&form, "kafka"), ["Franz Kafka", "kafka"]);
    form.set_mode(ManyField::Authors, Mode::Remove);
    assert_eq!(names(&form, "a"), ["Jane Austen"]);
    assert_eq!(names(&form, "kafka"), Vec::<String>::new());
}
