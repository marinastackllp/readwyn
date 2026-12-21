use super::*;
use Genre::*;

fn run(genre: Genre, first: &str, last: &str) -> Run {
    Run {
        genre,
        first: first.into(),
        last: last.into(),
    }
}

fn place(floor: usize, runs: Vec<Run>) -> Place {
    Place { floor, runs }
}

#[test]
fn a_genre_that_spans_rooms_shows_the_author_range() {
    let places = vec![
        place(
            0,
            vec![
                run(Horror, "Abel", "Zorn"),
                run(ScienceFiction, "Adams", "Herbert"),
            ],
        ),
        place(0, vec![run(ScienceFiction, "Huxley", "Khan")]),
        place(
            0,
            vec![
                run(ScienceFiction, "Kim", "Zelazny"),
                run(Fantasy, "Abercrombie", "Gaiman"),
            ],
        ),
    ];
    let labels = run_labels(&places);
    let text: Vec<Vec<String>> = labels
        .iter()
        .map(|l| l.iter().map(|r| r.text(false)).collect())
        .collect();
    assert_eq!(
        text,
        [
            vec!["Horror".to_owned(), "Science fiction A–He".to_owned()],
            vec!["Science fiction Hu–Kh".to_owned()],
            vec!["Science fiction Ki–Z".to_owned(), "Fantasy".to_owned()],
        ]
    );
    // One letter where it tells the rooms apart; accents do not count.
    let places = vec![
        place(0, vec![run(History, "Åberg", "Lind")]),
        place(0, vec![run(History, "Moberg", "Öberg")]),
    ];
    let labels = run_labels(&places);
    assert_eq!(labels[0][0].range.as_deref(), Some("A–L"));
    assert_eq!(labels[1][0].range.as_deref(), Some("M–O"));
}

#[test]
fn a_sign_has_at_most_three_lines() {
    let label = |genre, range: Option<&str>| RunLabel {
        genre,
        range: range.map(str::to_owned),
    };
    assert_eq!(
        sign_lines(&[label(ScienceFiction, Some("A–Kh"))]),
        ["Science fiction A–Kh"]
    );
    assert_eq!(
        sign_lines(&[label(Poetry, None), label(Drama, None), label(Comics, None)]),
        ["Poetry · Drama · Comics & graphic novels"]
    );
    let many = [
        label(ScienceTechnology, Some("Pa–Z")),
        label(MindHealth, None),
        label(PhilosophyReligion, None),
        label(SocietyPolitics, None),
        label(BusinessMoney, None),
        label(ArtsCulture, None),
        label(TravelPlaces, None),
        label(HomeFoodHobbies, None),
    ];
    let lines = sign_lines(&many);
    assert!(lines.len() <= SIGN_LINES, "{lines:?}");
    assert!(
        lines.iter().all(|l| l.chars().count() <= LINE_CHARS),
        "{lines:?}"
    );
    assert_eq!(lines[0], "Science Pa–Z · Mind & health");
    let more = [many.as_slice(), &[label(ReferenceLearning, Some("A–Ka"))]].concat();
    let lines = sign_lines(&[more.clone(), more.clone()].concat());
    assert_eq!(
        lines,
        ["Science & technology Pa–Z", "→ Reference & learning A–Ka"]
    );
    assert_eq!(sign_lines(&[]), ["Reading room"]);
}

#[test]
fn a_directory_line_uses_short_names_or_the_first_and_the_last_genre() {
    assert_eq!(
        genres_text(&[YoungAdult, Childrens]),
        "Young adult · Children’s"
    );
    assert_eq!(
        genres_text(&[Poetry, Drama, Comics, Manga]),
        "Poetry · Drama · Comics · Manga"
    );
    assert_eq!(
        genres_text(&[
            ArtsCulture,
            TravelPlaces,
            HomeFoodHobbies,
            ReferenceLearning
        ]),
        "Arts & culture → Reference & learning"
    );
    let rest = [
        ScienceTechnology,
        MindHealth,
        PhilosophyReligion,
        SocietyPolitics,
        BusinessMoney,
        ArtsCulture,
        TravelPlaces,
        HomeFoodHobbies,
        ReferenceLearning,
    ];
    assert_eq!(genres_text(&rest), "Science & technology → Reference");
}

/// The first floor of the board of the directories: rooms 31 to 44, reading rooms 45
/// to 60.
fn two_floors() -> Vec<Place> {
    let mut places: Vec<Place> = (0..30)
        .map(|_| place(0, vec![run(LiteraryFiction, "A", "Z")]))
        .collect();
    places.extend([
        place(1, vec![run(YoungAdult, "Adams", "Morris")]),
        place(
            1,
            vec![
                run(YoungAdult, "Moss", "Zane"),
                run(Childrens, "Ahlberg", "Hargreaves"),
            ],
        ),
        place(1, vec![run(Childrens, "Hawkins", "Zion")]),
        place(
            1,
            vec![run(Poetry, "Auden", "Yeats"), run(Drama, "Albee", "Wilde")],
        ),
        place(1, vec![run(Comics, "Moore", "Ware")]),
        place(1, vec![run(Manga, "Araki", "Kondo")]),
        place(1, vec![run(Manga, "Kotoyama", "Yoshida")]),
        place(1, vec![run(BiographyMemoir, "Angelou", "Woolf")]),
        place(1, vec![run(History, "Beard", "Lepore")]),
        place(1, vec![run(History, "Levi", "Zinn")]),
        place(1, vec![run(ScienceTechnology, "Darwin", "Sagan")]),
        place(
            1,
            vec![
                run(MindHealth, "Frankl", "Sacks"),
                run(PhilosophyReligion, "Camus", "Weil"),
            ],
        ),
        place(
            1,
            vec![
                run(SocietyPolitics, "Arendt", "Orwell"),
                run(BusinessMoney, "Drucker", "Keynes"),
            ],
        ),
        place(
            1,
            vec![
                run(ArtsCulture, "Berger", "Sontag"),
                run(TravelPlaces, "Chatwin", "Theroux"),
                run(HomeFoodHobbies, "Child", "Waters"),
                run(ReferenceLearning, "Fowler", "Strunk"),
            ],
        ),
    ]);
    places.extend((0..16).map(|_| place(1, vec![])));
    places
}

#[test]
fn the_directory_at_the_stair_has_one_line_for_each_room() {
    let dir = directory(&two_floors(), 60_214);
    assert_eq!(dir.subtitle, "60,214 books · two floors");
    let first = &dir.floors[1];
    assert_eq!(first.name, "First floor");
    assert_eq!(first.rooms, "Rooms 31–44");
    assert_eq!(first.subtitle, "Rooms 31–44 · reading rooms 45–60");
    let lines: Vec<(&str, &str, Option<&str>)> = first
        .room_lines
        .iter()
        .map(|l| (l.rooms.as_str(), l.text.as_str(), l.range.as_deref()))
        .collect();
    assert_eq!(
        lines,
        [
            ("31", "Young adult", Some("A–Mo")),
            ("32", "Young adult · Children’s", Some("Mo–Z · A–Ha")),
            ("33", "Children’s", Some("Ha–Z")),
            ("34", "Poetry · Drama", None),
            ("35", "Comics & graphic novels", None),
            ("36", "Manga", Some("A–Ko")),
            ("37", "Manga", Some("Ko–Y")),
            ("38", "Biography & memoir", None),
            ("39", "History", Some("B–Le")),
            ("40", "History", Some("Le–Z")),
            ("41", "Science & technology", None),
            ("42", "Mind & health · Philosophy & religion", None),
            ("43", "Society & politics · Business & money", None),
            ("44", "Arts & culture → Reference & learning", None),
        ]
    );
    assert_eq!(first.room_lines[5].target, 35);
}

#[test]
fn the_directory_at_the_entrance_lists_each_floor_in_runs_of_rooms() {
    let dir = directory(&two_floors(), 60_214);
    let lines = |f: usize| -> Vec<(String, String)> {
        dir.floors[f]
            .entrance_lines
            .iter()
            .map(|l| (l.rooms.clone(), l.text.clone()))
            .collect()
    };
    assert_eq!(dir.floors[0].rooms, "Rooms 1–30");
    assert_eq!(
        lines(0),
        [("1–30".to_owned(), "Literary fiction".to_owned())]
    );
    let expected = [
        ("31–33", "Young adult · Children’s"),
        ("34–37", "Poetry · Drama · Comics · Manga"),
        ("38–41", "Biography · History · Science"),
        ("42–44", "Mind & health → Reference & learning"),
        ("45–60", "Reading rooms"),
    ];
    let got = lines(1);
    assert_eq!(got.len(), expected.len(), "{got:?}");
    for ((rooms, text), (er, et)) in got.iter().zip(expected) {
        assert_eq!((rooms.as_str(), text.as_str()), (er, et));
    }
    // A line glides to its first room.
    assert_eq!(dir.floors[1].entrance_lines[1].target, 33);
    assert_eq!(dir.floors[1].entrance_lines[4].target, 44);
}

#[test]
fn a_large_genre_has_its_own_line_and_a_small_one_joins_it() {
    let mut places = Vec::new();
    for _ in 0..5 {
        places.push(place(0, vec![run(Fantasy, "A", "Z")]));
    }
    places.push(place(
        0,
        vec![run(Fantasy, "A", "Z"), run(Horror, "A", "K")],
    ));
    places.push(place(0, vec![run(Horror, "L", "Z")]));
    places.push(place(0, vec![run(YoungAdult, "A", "Z")]));
    let dir = directory(&places, 10_000);
    assert_eq!(dir.subtitle, "10,000 books");
    let lines: Vec<(&str, &str)> = dir.floors[0]
        .entrance_lines
        .iter()
        .map(|l| (l.rooms.as_str(), l.text.as_str()))
        .collect();
    // Horror spans 2 rooms; the line would span 7 rooms, so Horror has its own line.
    assert_eq!(
        lines,
        [("1–6", "Fantasy"), ("6–7", "Horror"), ("8", "Young adult")]
    );
    // A genre that stands only in the last room of the line joins it.
    places[5].runs[1].last = "Z".into();
    places[6].runs = vec![run(YoungAdult, "A", "B")];
    let dir = directory(&places, 10_000);
    let lines: Vec<(&str, &str)> = dir.floors[0]
        .entrance_lines
        .iter()
        .map(|l| (l.rooms.as_str(), l.text.as_str()))
        .collect();
    assert_eq!(lines, [("1–6", "Fantasy · Horror"), ("7–8", "Young adult")]);
}

#[test]
fn counts_have_a_thousands_separator() {
    assert_eq!(count_text(7), "7");
    assert_eq!(count_text(1_206), "1,206");
    assert_eq!(count_text(60_214), "60,214");
    assert_eq!(count_text(1_000_000), "1,000,000");
}
