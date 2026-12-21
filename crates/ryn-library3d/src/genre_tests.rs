use super::*;

fn tags(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn genre(genres: &[&str], calibre: &[&str]) -> Genre {
    automatic_genre(&tags(genres), &tags(calibre))
}

fn one(tag: &str) -> Genre {
    genre(&[], &[tag])
}

#[test]
fn the_table_has_no_term_in_two_sections_and_every_genre_has_terms() {
    let (table, problems) = Table::parse(TERMS);
    assert_eq!(problems, Vec::<TableProblem>::new());
    assert!(table.len() > 900, "{} terms", table.len());
    for genre in Genre::ALL {
        if genre == Genre::Other {
            continue;
        }
        assert!(
            table.terms.values().any(|e| e.class == Class::Genre(genre)),
            "{genre:?} has no term"
        );
    }
}

#[test]
fn a_term_in_two_sections_is_a_problem() {
    let (_, problems) = Table::parse("[fantasy]\nMagic\n[horror]\nmagic | Ghosts\n[poems]\n");
    assert_eq!(problems.len(), 2, "{problems:?}");
}

#[test]
fn matching_ignores_case_accents_punctuation_and_plural() {
    assert_eq!(normalize("Ciencia Ficción"), "ciencia ficcion");
    assert_eq!(normalize("Children’s Books"), "children book");
    assert_eq!(normalize("Mysteries"), "mystery");
    assert_eq!(normalize("  Sci-Fi!! "), "sci fi");
    assert_eq!(normalize("Kärleksroman"), "karleksroman");
    assert_eq!(normalize("Børnebøger"), "borneboger");
    assert_eq!(normalize("Business"), "business");
    assert_eq!(normalize("ＳＦ"), "sf");
    assert_eq!(one("CIENCIA FICCIÓN"), Genre::ScienceFiction);
    assert_eq!(one("ciencia ficcion"), Genre::ScienceFiction);
    assert_eq!(one("Thrillers"), Genre::MysteryThriller);
    assert_eq!(one("thriller"), Genre::MysteryThriller);
}

#[test]
fn tags_in_other_languages_map() {
    let cases = [
        ("Ciencia ficción", Genre::ScienceFiction),
        ("Novela negra", Genre::MysteryThriller),
        ("Fantasía épica", Genre::Fantasy),
        ("Novela histórica", Genre::HistoricalFiction),
        ("Autoayuda", Genre::MindHealth),
        ("Policier", Genre::MysteryThriller),
        ("Science-fiction", Genre::ScienceFiction),
        ("Bande dessinée", Genre::Comics),
        ("Littérature jeunesse", Genre::Childrens),
        ("Récits de voyage", Genre::TravelPlaces),
        ("Fantasy", Genre::Fantasy),
        ("Krimi", Genre::MysteryThriller),
        ("Historischer Roman", Genre::HistoricalFiction),
        ("Kinderbücher", Genre::Childrens),
        ("Kochbuch", Genre::HomeFoodHobbies),
        ("Gialli", Genre::MysteryThriller),
        ("Fantascienza", Genre::ScienceFiction),
        ("Fumetti", Genre::Comics),
        ("Saggi", Genre::ArtsCulture),
        ("Ficção científica", Genre::ScienceFiction),
        ("Histórias em quadrinhos", Genre::Comics),
        ("Autoajuda", Genre::MindHealth),
        ("Thrillers", Genre::MysteryThriller),
        ("Kinderboeken", Genre::Childrens),
        ("Poëzie", Genre::Poetry),
        ("Deckare", Genre::MysteryThriller),
        ("Skräck", Genre::Horror),
        ("Barnböcker", Genre::Childrens),
        ("Krimier", Genre::MysteryThriller),
        ("Børnebøger", Genre::Childrens),
        ("Kærlighedsroman", Genre::Romance),
        ("Krim", Genre::MysteryThriller),
        ("Ungdomsbøker", Genre::YoungAdult),
        ("Skjønnlitteratur", Genre::LiteraryFiction),
        ("ミステリー", Genre::MysteryThriller),
        ("推理小説", Genre::MysteryThriller),
        ("歴史小説", Genre::HistoricalFiction),
        ("漫画", Genre::Manga),
        ("マンガ", Genre::Manga),
        ("ライトノベル・ファンタジー", Genre::Fantasy),
        ("絵本", Genre::Childrens),
        ("SF", Genre::ScienceFiction),
    ];
    for (tag, expected) in cases {
        assert_eq!(one(tag), expected, "{tag}");
    }
}

#[test]
fn manga_holds_manhwa_and_manhua() {
    assert_eq!(one("Manga"), Genre::Manga);
    assert_eq!(one("Manhwa"), Genre::Manga);
    assert_eq!(one("Manhua"), Genre::Manga);
    assert_eq!(one("Webtoon"), Genre::Manga);
    assert_eq!(one("Graphic Novels"), Genre::Comics);
    assert_eq!(
        one("Comics & Graphic Novels / Manga / General"),
        Genre::Manga
    );
    assert_eq!(
        genre(&["Graphic Novels", "Manga", "Comics", "Fantasy"], &[]),
        Genre::Manga
    );
    assert_eq!(
        genre(&[], &["Comics", "Graphic novels", "Manga"]),
        Genre::Manga
    );
}

#[test]
fn compound_tags_and_paths_map() {
    assert_eq!(one("Science Fiction & Fantasy"), Genre::ScienceFiction);
    assert_eq!(one("Fantasy & Science Fiction"), Genre::Fantasy);
    assert_eq!(one("Sci-fi and fantasy"), Genre::ScienceFiction);
    assert_eq!(
        one("Fiction / Science Fiction / General"),
        Genre::ScienceFiction
    );
    assert_eq!(
        one("Fiction / Historical / General"),
        Genre::HistoricalFiction
    );
    assert_eq!(
        one("Fiction / Romance / Historical / Regency"),
        Genre::Romance
    );
    assert_eq!(one("History / Europe / France"), Genre::History);
    assert_eq!(one("Biography: General"), Genre::BiographyMemoir);
    assert_eq!(one("Mythology, Greek"), Genre::MythLegend);
    assert_eq!(one("Mystery, Thriller & Suspense"), Genre::MysteryThriller);
    assert_eq!(
        one("Literature -- History and criticism"),
        Genre::ArtsCulture
    );
    assert_eq!(one("Body, Mind & Spirit"), Genre::PhilosophyReligion);
    assert_eq!(one("sci-fi"), Genre::ScienceFiction);
    assert_eq!(one("SF"), Genre::ScienceFiction);
    assert_eq!(one("Science-Fiction"), Genre::ScienceFiction);
    assert_eq!(one("Science Fiction"), Genre::ScienceFiction);
}

#[test]
fn a_longer_tag_maps_by_the_genre_inside_it() {
    // The last genre word of the tag names the genre.
    assert_eq!(one("Regency Historical Romance"), Genre::Romance);
    assert_eq!(one("Napoleonic Military History"), Genre::History);
    assert_eq!(one("Cozy Animal Mystery"), Genre::MysteryThriller);
    assert_eq!(one("Space Opera Adventure"), Genre::ScienceFiction);
    assert_eq!(one("Victorian Gothic Horror"), Genre::Horror);
    assert_eq!(one("Science Fiction Classics"), Genre::ScienceFiction);
    assert_eq!(one("Celtic mythology"), Genre::MythLegend);
    assert_eq!(one("Scandinavian crime novels"), Genre::MysteryThriller);
    // A longer term wins over a shorter one that ends at the same word.
    assert_eq!(one("American True Crime"), Genre::SocietyPolitics);
    assert_eq!(one("Applied Political Science"), Genre::SocietyPolitics);
    assert_eq!(one("British Natural History"), Genre::ScienceTechnology);
    // A short word with another meaning matches only a whole tag.
    assert_eq!(one("Children"), Genre::Childrens);
    assert_eq!(
        one("Family & Relationships / Children with Special Needs"),
        Genre::MindHealth
    );
}

#[test]
fn the_audience_comes_before_the_subject() {
    assert_eq!(
        genre(
            &[],
            &["Young Adult Fiction", "Science Fiction", "Dystopian"]
        ),
        Genre::YoungAdult
    );
    assert_eq!(
        genre(&[], &["Dystopian", "Young Adult Fiction"]),
        Genre::YoungAdult
    );
    assert_eq!(
        genre(&["Juvenile Fiction", "Fantasy & Magic"], &[]),
        Genre::Childrens
    );
    assert_eq!(
        genre(&["Young Adult", "Fiction", "Dystopia"], &[]),
        Genre::YoungAdult
    );
    assert_eq!(
        genre(&["Fantasy", "Middle Grade", "Young Adult"], &[]),
        Genre::Childrens
    );
    for tag in [
        "Teen & Young Adult",
        "Literatura juvenil",
        "Jugendbuch",
        "Jeunes adultes",
        "Ungdomsbok",
        "ヤングアダルト",
    ] {
        assert_eq!(genre(&["Fantasy"], &[tag]), Genre::YoungAdult, "{tag}");
    }
    for tag in [
        "Picture Books",
        "Literatura infantil",
        "Kinderbuch",
        "Jeunesse",
        "Libri per bambini",
        "Prentenboeken",
        "Barnbok",
        "児童書",
    ] {
        assert_eq!(genre(&["Fantasy"], &[tag]), Genre::Childrens, "{tag}");
    }
    // A genre with few votes does not give the audience.
    assert_eq!(
        genre(
            &[
                "Fantasy",
                "Fiction",
                "Romance",
                "Magic",
                "Historical Fiction",
                "Young Adult"
            ],
            &[]
        ),
        Genre::Fantasy
    );
}

#[test]
fn the_genres_of_the_metadata_source_count_in_their_order() {
    // Goodreads: "Fiction" says only that the book is fiction.
    assert_eq!(
        genre(&["Fiction", "Mystery", "Thriller", "Suspense"], &[]),
        Genre::MysteryThriller
    );
    assert_eq!(
        genre(&["Science Fiction", "Fiction", "Fantasy", "Classics"], &[]),
        Genre::ScienceFiction
    );
    assert_eq!(
        genre(
            &[
                "Fiction",
                "Contemporary",
                "Literary Fiction",
                "LGBT",
                "Queer",
                "Book Club",
                "Mental Health",
                "Audiobook"
            ],
            &[]
        ),
        Genre::LiteraryFiction
    );
    assert_eq!(
        genre(
            &[
                "Classics",
                "Fiction",
                "Japanese Literature",
                "Japan",
                "Literature",
                "Literary Fiction",
                "Philosophy"
            ],
            &[]
        ),
        Genre::LiteraryFiction
    );
    assert_eq!(
        genre(&["Nonfiction", "History", "Science"], &[]),
        Genre::History
    );
    // The metadata source comes before the calibre tags.
    assert_eq!(genre(&["Horror"], &["Science Fiction"]), Genre::Horror);
    // A metadata genre that says only "fiction" lets a specific tag decide.
    assert_eq!(
        genre(&["Fiction", "Classics"], &["Science Fiction"]),
        Genre::ScienceFiction
    );
}

#[test]
fn myth_and_legend_holds_the_retellings() {
    // Madeline Miller and Stephen Fry, with genres as Goodreads gives them.
    assert_eq!(
        genre(
            &[
                "Fantasy",
                "Mythology",
                "Fiction",
                "Retellings",
                "Historical Fiction"
            ],
            &[]
        ),
        Genre::MythLegend
    );
    assert_eq!(
        genre(
            &[
                "Historical Fiction",
                "Fantasy",
                "Mythology",
                "Romance",
                "LGBT"
            ],
            &[]
        ),
        Genre::MythLegend
    );
    assert_eq!(
        genre(
            &[
                "Mythology",
                "Greek Mythology",
                "History",
                "Audiobook",
                "Nonfiction"
            ],
            &[]
        ),
        Genre::MythLegend
    );
    assert_eq!(
        genre(&[], &["Fiction", "kindle", "mythology"]),
        Genre::MythLegend
    );
    // Myth & legend far down the list does not win.
    assert_eq!(
        genre(
            &["Classics", "Poetry", "Fiction", "Fantasy", "Mythology"],
            &[]
        ),
        Genre::Poetry
    );
}

#[test]
fn the_calibre_tags_count_by_the_most_tags() {
    // Tags of a memoir: one says "Historical fiction", five say biography.
    let memoir = [
        "General",
        "Friendship",
        "Psychological aspects",
        "Large type books",
        "Historical fiction",
        "United States",
        "Family & Relationships",
        "Religion",
        "Inspirational",
        "Social Science",
        "Medical",
        "Autobiography",
        "Biography & Autobiography",
        "Personal Memoirs",
        "Biography",
        "Education",
        "Love stories",
        "Grief",
        "Biography: General",
        "Teaching Methods & Materials",
        "Death & Dying",
        "Personal Christian testimony & popular inspirational works",
        "Neurology",
    ];
    assert_eq!(genre(&[], &memoir), Genre::BiographyMemoir);
    // A tag that says "Fiction" leaves out the nonfiction genres: a novel of priests.
    let novel = [
        "General",
        "Fiction",
        "Sagas",
        "Catholics",
        "Australia",
        "Christian",
        "Historical",
        "Romance",
        "Clergy",
    ];
    assert_eq!(genre(&[], &novel), Genre::HistoricalFiction);
    // Spanish tags of a science-fiction novel.
    assert_eq!(
        genre(&[], &["Novela", "Ciencia ficción"]),
        Genre::ScienceFiction
    );
    assert_eq!(genre(&[], &["Science-Fiction"]), Genre::ScienceFiction);
    assert_eq!(
        genre(&[], &["Fiction", "Literary", "Coming of Age", "Sagas"]),
        Genre::LiteraryFiction
    );
    // A tie goes to the earlier tag.
    assert_eq!(genre(&[], &["Horror", "Fantasy"]), Genre::Horror);
    assert_eq!(genre(&[], &["Fantasy", "Horror"]), Genre::Fantasy);
}

#[test]
fn a_book_that_only_says_fiction_is_literary_fiction_and_else_other() {
    assert_eq!(genre(&["Fiction", "Novels"], &[]), Genre::LiteraryFiction);
    assert_eq!(genre(&[], &["Novela"]), Genre::LiteraryFiction);
    assert_eq!(genre(&[], &["Roman"]), Genre::LiteraryFiction);
    assert_eq!(genre(&[], &["小説"]), Genre::LiteraryFiction);
    assert_eq!(genre(&[], &[]), Genre::Other);
    assert_eq!(
        genre(&["Audiobook", "Adult"], &["kindle", "owned"]),
        Genre::Other
    );
    assert_eq!(genre(&["Nonfiction"], &[]), Genre::Other);
}

#[test]
fn the_owners_choice_comes_first() {
    let sf = tags(&["Science Fiction"]);
    assert_eq!(primary_genre(None, &sf, &[]), Genre::ScienceFiction);
    assert_eq!(
        primary_genre(Some(Genre::Fantasy), &sf, &[]),
        Genre::Fantasy
    );
    let mut classifier = Classifier::new();
    assert_eq!(
        classifier.primary(Some(Genre::Poetry), &[], &[]),
        Genre::Poetry
    );
    assert_eq!(classifier.primary(None, &sf, &[]), Genre::ScienceFiction);
}

#[test]
fn a_novel_takes_no_nonfiction_genre() {
    // The subject headings of a library for a family saga of priests: each names the
    // topic of the novel. The calibre tags give the genre.
    let thorn_birds = [
        "Catholic Church",
        "Catholics",
        "Clergy in fiction",
        "Catholics in fiction",
        "Catholic Church in fiction",
    ];
    let thorn_birds_tags = [
        "Catholics",
        "Australia",
        "Christian",
        "Historical",
        "General",
        "Romance",
        "Sagas",
        "Clergy",
        "Fiction",
    ];
    assert_eq!(
        genre(&thorn_birds, &thorn_birds_tags),
        Genre::HistoricalFiction
    );
    // Without the tags, the headings "X in fiction" still say that the book is fiction.
    assert_eq!(genre(&thorn_birds, &[]), Genre::LiteraryFiction);
    assert_eq!(one("Clergy in fiction"), Genre::LiteraryFiction);
    // A dystopia: the first genre is its topic.
    assert_eq!(
        genre(&["Resistance to Government", "Dystopias", "Fiction"], &[]),
        Genre::ScienceFiction
    );
    // In a novel, History is Historical fiction.
    assert_eq!(
        genre(&["History", "Fiction"], &[]),
        Genre::HistoricalFiction
    );
    assert_eq!(
        genre(&[], &["Fiction", "Philosophy"]),
        Genre::LiteraryFiction
    );
    // A book that says both kinds keeps the order of the genres.
    assert_eq!(
        genre(&["Philosophy", "Classics", "Nonfiction", "Fiction"], &[]),
        Genre::PhilosophyReligion
    );
    assert_eq!(
        genre(&["Nonfiction", "History", "Science"], &[]),
        Genre::History
    );
}
