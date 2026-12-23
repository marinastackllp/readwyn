use super::*;

#[test]
fn splits_author_fields() {
    assert_eq!(
        split_authors("A, B & C; D and E"),
        ["A", "B", "C", "D", "E"]
    );
    assert_eq!(split_authors("Ann AND Bob"), ["Ann", "Bob"]);
    assert_eq!(split_authors("Alexander Andersen"), ["Alexander Andersen"]);
    assert_eq!(split_authors("ஜெயமோகன்"), ["ஜெயமோகன்"]);
    assert_eq!(split_authors(" , "), Vec::<String>::new());
    assert_eq!(
        split_authors("Ann and Bob, Ann AND Cy and and Dee"),
        ["Ann", "Bob", "Cy", "and Dee"]
    );
}

#[test]
fn a_title_loses_the_tex_code_that_a_tool_left_in_it() {
    let title = |t: &str| title_without_tex(t.to_owned());
    let plays = "American Dramatists: 1856 {protect edef U00{U00 }let enc@update";
    assert_eq!(title(plays).as_deref(), Some("American Dramatists: 1856"));
    assert_eq!(
        title(r"The Elements \texorpdfstring{x}{y}").as_deref(),
        Some("The Elements")
    );
    assert_eq!(title(r"\relax"), None);
    assert_eq!(
        title("Sets {and} Logic").as_deref(),
        Some("Sets {and} Logic")
    );
    assert_eq!(
        title("Mail me@example.com").as_deref(),
        Some("Mail me@example.com")
    );
    assert_eq!(title("C:\\ 2 Ways").as_deref(), Some("C:\\ 2 Ways"));
}

#[test]
fn a_title_keeps_the_windows_path_that_a_tool_left_in_it() {
    let title = |t: &str| title_without_tex(t.to_owned());
    for path in [
        r"Microsoft Word - C:\Books\Emma.doc",
        r"c:\Books\Emma.doc",
        r"\\server\Books\Emma.doc",
        r"Microsoft Word - \\server\Books\Emma.doc",
    ] {
        assert_eq!(title(path).as_deref(), Some(path));
    }
    assert_eq!(
        title(r"The Elements:\texorpdfstring{x}{y}").as_deref(),
        Some("The Elements")
    );
}

#[test]
fn the_metadata_of_a_pdf_has_no_tex_code_in_the_title() {
    let pdf = b"%PDF-1.4\n1 0 obj << /Type /Catalog >> endobj\n\
        2 0 obj << /Title (Plays: 1856 {protect edef U00{U00 }let enc@update) >> endobj\n\
        trailer << /Root 1 0 R /Info 2 0 R >>\n%%EOF\n";
    let meta = read_metadata_bytes(pdf).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Plays: 1856"));
}

#[test]
fn an_author_in_the_form_last_first_is_one_author() {
    assert_eq!(split_authors("Austen, Jane"), ["Jane Austen"]);
    assert_eq!(split_authors("Austen, Jane, 1775-1817"), ["Jane Austen"]);
    assert_eq!(split_authors("Jane Austen, 1775-"), ["Jane Austen"]);
    assert_eq!(
        split_authors("Ursula K. Le Guin, Second Author"),
        ["Ursula K. Le Guin", "Second Author"]
    );
    assert_eq!(
        split_authors("Austen, Jane & Bob"),
        ["Austen", "Jane", "Bob"]
    );
    assert_eq!(split_authors("Ann, Bob, Cy"), ["Ann", "Bob", "Cy"]);
}

#[test]
fn the_end_of_a_name_after_a_comma_is_no_author() {
    for name in [
        "Merriam-Webster, Inc.",
        "Jane Doe, MBA",
        "Jane Doe, PhD, MBA",
        "Martin Luther King, Jr.",
    ] {
        assert_eq!(split_authors(name), [name]);
    }
    assert_eq!(
        split_authors("Ann Lee, Jane Doe, MBA & Merriam-Webster, Inc."),
        ["Ann Lee", "Jane Doe, MBA", "Merriam-Webster, Inc."]
    );
    assert_eq!(
        split_authors("Jane Doe, PhD and John Smith, MD"),
        ["Jane Doe, PhD", "John Smith, MD"]
    );
    assert_eq!(
        split_authors("Jane Doe, MBA, and Bob Stone"),
        ["Jane Doe, MBA", "Bob Stone"]
    );
    assert_eq!(split_authors("Salinger, J.D."), ["J.D. Salinger"]);
}

#[test]
fn a_last_first_name_keeps_its_suffix_at_the_end() {
    for (field, author) in [
        ("Vonnegut, Kurt, Jr.", "Kurt Vonnegut, Jr."),
        ("Vonnegut, Kurt, Jr., 1922-2007", "Kurt Vonnegut, Jr."),
        ("Doe, Jane, MBA, PhD", "Jane Doe, MBA, PhD"),
        ("King, Martin Luther Jr.", "Martin Luther King, Jr."),
        ("Doe, Jane II, PhD", "Jane Doe, II, PhD"),
        ("Vonnegut Jr., Kurt", "Kurt Vonnegut Jr."),
        ("King, Jr.", "King, Jr."),
    ] {
        assert_eq!(split_authors(field), [author]);
    }
    assert_eq!(
        split_authors("Ann Lee, Jane Doe, Jr."),
        ["Ann Lee", "Jane Doe, Jr."]
    );
    assert_eq!(split_authors("Chen, Li, Ma"), ["Chen", "Li", "Ma"]);
}

#[test]
fn a_last_name_that_starts_with_a_particle_can_have_more_words() {
    for (field, author) in [
        ("Le Guin, Ursula K.", "Ursula K. Le Guin"),
        ("de la Mare, Walter John", "Walter John de la Mare"),
        ("van Vogt, Alfred, Jr.", "Alfred van Vogt, Jr."),
    ] {
        assert_eq!(split_authors(field), [author]);
    }
    for (field, authors) in [
        (
            "Stephen King, Peter Straub",
            ["Stephen King", "Peter Straub"],
        ),
        ("Van Morrison, Bob Dylan", ["Van Morrison", "Bob Dylan"]),
        ("al gore, bill clinton", ["al gore", "bill clinton"]),
        ("van Dijk J, Smith K", ["van Dijk J", "Smith K"]),
        ("de Souza A.B., Silva C.D.", ["de Souza A.B.", "Silva C.D."]),
        (
            "Les Presses de la Cité, Paris",
            ["Les Presses de la Cité", "Paris"],
        ),
    ] {
        assert_eq!(split_authors(field), authors);
    }
}

#[test]
fn a_comma_between_two_semicolons_belongs_to_the_name() {
    for (field, authors) in [
        (
            "Thoreau, Henry David; Emerson, Ralph Waldo",
            ["Henry David Thoreau", "Ralph Waldo Emerson"],
        ),
        (
            "Strunk, William, 1869-1946; White, Elwyn",
            ["William Strunk", "Elwyn White"],
        ),
        (
            "Le Guin, Ursula K.; Vonnegut, Kurt, Jr.",
            ["Ursula K. Le Guin", "Kurt Vonnegut, Jr."],
        ),
        (
            "García Márquez, Gabriel; Vargas Llosa, Mario",
            ["Gabriel García Márquez", "Mario Vargas Llosa"],
        ),
    ] {
        assert_eq!(split_authors(field), authors);
    }
    assert_eq!(
        split_authors("Stephen King, Peter Straub; Ann Lee"),
        ["Stephen King", "Peter Straub", "Ann Lee"]
    );
    assert_eq!(
        split_authors("Smith J, Jones K; Lee A"),
        ["Smith J", "Jones K", "Lee A"]
    );
}

fn inline_image(resources: &str, space: &str) -> Result<PdfImage, FormatError> {
    let content = format!("q 20 0 0 10 50 50 cm BI /W 2 /H 1 /BPC 8 /CS {space} ID abcdef EI Q");
    let pdf = format!(
        "%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
         2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 600 800] >> endobj\n\
         3 0 obj << /Type /Page /Parent 2 0 R /Resources << /ColorSpace << {resources} >> >> \
         /Contents 4 0 R >> endobj\n\
         4 0 obj << /Length {} >>\nstream\n{content}\nendstream endobj\n\
         5 0 obj << /N 3 /Length 1 >>\nstream\nx\nendstream endobj\n\
         6 0 obj [/ICCBased 5 0 R] endobj\n\
         trailer << /Root 1 0 R >>\n%%EOF\n",
        content.len()
    );
    let document = PdfDocument::load(pdf.as_bytes()).unwrap();
    let pages = document.pages(1);
    document.image(&pages[0], &pages[0].content.images[0].source)
}

#[test]
fn an_inline_image_finds_its_colour_space_in_the_resources_of_the_page() {
    let rgb = PdfImage::Pixels {
        width: 2,
        height: 1,
        channels: 3,
        data: b"abcdef".to_vec(),
    };
    for resources in ["/Cs1 [/ICCBased 5 0 R]", "/Cs1 6 0 R", "/Cs1 /DeviceRGB"] {
        assert_eq!(inline_image(resources, "/Cs1").unwrap(), rgb, "{resources}");
    }
    assert_eq!(inline_image("/RGB /DeviceGray", "/RGB").unwrap(), rgb);
}

#[test]
fn an_inline_image_of_an_unknown_colour_space_does_not_show_wrong_pixels() {
    assert!(inline_image("/Cs1 6 0 R", "/Cs2").is_err());
}
