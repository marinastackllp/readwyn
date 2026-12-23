use super::*;
use ryn_api::{
    BookRow, BookSection, BookVoice, DeviceFileFormat, FileInfo, Format, Genre, MetadataFetch,
    ServiceReview, VoiceSource,
};
use std::collections::BTreeMap;

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{text}T12:00:00Z")).unwrap()
}

fn file(format: Format, size: u64, hash: &str, from: Option<&str>) -> FileInfo {
    FileInfo {
        format,
        path: PathBuf::from(format!("/books/{hash}.{}", format.extension())),
        content_hash: hash.into(),
        size,
        original_name: Some(format!("Middlemarch - George Eliot.{}", format.extension())),
        converted_from: from.map(str::to_owned),
        added: Some(at("2026-10-03")),
    }
}

fn lantern_keeper() -> BookDetail {
    let mut detail = middlemarch();
    detail.row.title = "The Lantern Keeper".into();
    detail.row.formats = vec![Format::Cbz];
    detail.row.percent_read = Some(45.0);
    detail.files = vec![file(Format::Cbz, 18_200_000, "c", None)];
    detail.comic = Some(ryn_api::ComicFacts {
        pages: 24,
        page: 12,
        direction: ryn_api::ReadingDirection::LeftToRight,
    });
    detail.page_count = Some(24);
    detail.page_count_estimated = false;
    detail.word_count = None;
    detail.pubdate = Some("2024-03-15".into());
    detail
}

#[test]
fn a_comic_counts_its_pages_exactly() {
    let mut comic = lantern_keeper();
    assert_eq!(facts_line(&comic), "2024 · 24 pages · English · CBZ, 18 MB");
    // The page is the page where the reader opens, not a page made from the percent.
    assert_eq!(reading_page(&comic).as_deref(), Some("p. 12"));
    let stats = stats(&lantern_keeper());
    assert_eq!(
        (stats[1].value.as_str(), stats[1].label.as_str()),
        ("p. 12", "of 24")
    );
    comic.comic.as_mut().unwrap().page = 1;
    assert_eq!(reading_page(&comic).as_deref(), Some("p. 1"));
    assert_eq!(
        pages_line(&comic),
        Some(("24".into(), Some("from the archive".into())))
    );
    assert_eq!(reading_page(&middlemarch()).as_deref(), Some("~p. 196"));
}

#[test]
fn the_page_of_a_comic_counts_the_pages_of_its_archive_and_not_a_typed_number() {
    for typed in [None, Some(10)] {
        let mut comic = lantern_keeper();
        comic.page_count = typed;
        let stats = stats(&comic);
        assert_eq!(
            (stats[1].value.as_str(), stats[1].label.as_str()),
            ("p. 12", "of 24"),
            "the field Pages holds {typed:?}"
        );
        assert_eq!(page_of_line(&comic).as_deref(), Some("p. 12 of 24"));
        assert_eq!(
            ryn_api::reading_time::comic_time_left(&comic, 2.0),
            Some(390),
            "13 of the 24 pages are left, at 2 pages a minute"
        );
        assert_eq!(
            pages_line(&comic),
            typed.map(|pages| (pages.to_string(), None)),
            "a typed number does not come from the archive"
        );
    }
}

#[test]
fn the_details_name_the_reading_direction_of_a_comic() {
    let mut comic = lantern_keeper();
    assert_eq!(direction_line(&comic), Some(("Left to right".into(), None)));
    comic.comic.as_mut().unwrap().direction = ryn_api::ReadingDirection::RightToLeft;
    assert_eq!(
        direction_line(&comic),
        Some(("Right to left".into(), Some("from ComicInfo.xml".into())))
    );
    assert_eq!(direction_line(&middlemarch()), None);
}

pub(crate) fn middlemarch() -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        row: BookRow {
            id: BookId(1),
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            series: None,
            status: Some(ReadingStatus::CurrentlyReading),
            shelves: vec![],
            rating: Some(8),
            percent_read: Some(22.3),
            last_read: None,
            date_added: at("2019-03-12"),
            languages: vec!["eng".into()],
            formats: vec![Format::Mobi, Format::Epub],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 14,
            notes: 3,
            reviewed: false,
            series_group: None,
        },
        description: None,
        publisher: Some("W. W. Norton".into()),
        pubdate: Some("1871".into()),
        identifiers: BTreeMap::from([
            ("goodreads".into(), "19089".into()),
            ("isbn".into(), "9780393974591".into()),
            ("uuid".into(), "0000".into()),
        ]),
        genres: vec![],
        tags: vec![],
        page_count: Some(880),
        page_count_estimated: true,
        word_count: Some(316_059),
        time_spent_seconds: Some(27_600),
        rest_of_book_estimate_seconds: Some(50_000),
        review: Some("Eliot writes about ordinary people.".into()),
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![
            file(Format::Mobi, 2_100_000, "m", None),
            file(Format::Epub, 1_800_000, "e", Some("m")),
        ],
        extra: BTreeMap::new(),
        voice: BookVoice {
            automatic: Some("en-GB".into()),
            source: Some(VoiceSource::Spelling),
            chosen: None,
        },
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: Some(at("2026-10-03")),
        metadata_fetched: None,
        origin: BookOrigin::Calibre { book: 1207 },
        time_left_seconds: Some(97_200),
        comic: None,
        section: Default::default(),
    }
}

#[test]
fn the_facts_line_names_the_year_the_pages_the_language_and_the_file_of_the_reader() {
    // The file of the reader, and the converted copy that the app reads.
    assert_eq!(
        facts_line(&middlemarch()),
        "1871 · ~880 pages · English · MOBI, 2.1 MB · read as EPUB\u{a0}3"
    );
    let mut epub = middlemarch();
    epub.files = vec![file(Format::Epub, 1_800_000, "e", None)];
    assert_eq!(
        facts_line(&epub),
        "1871 · ~880 pages · English · EPUB, 1.8 MB"
    );
    // A KF8 file keeps the name of its extension.
    let mut azw3 = middlemarch();
    azw3.files[0].original_name = Some("Dracula.azw3".into());
    assert_eq!(
        facts_line(&azw3),
        "1871 · ~880 pages · English · AZW3, 2.1 MB · read as EPUB\u{a0}3"
    );
    let lines = file_lines(&azw3);
    assert_eq!(lines[0].format, "AZW3");
    assert_eq!(lines[1].name, "Converted from the AZW3");
    assert_eq!(size_text(1_800_000), "1.8 MB");
    assert_eq!(size_text(2_100_000), "2.1 MB");
    assert_eq!(size_text(52_000), "52 KB");
}

#[test]
fn the_facts_line_and_the_files_name_the_file_that_the_reader_opens() {
    let mut detail = middlemarch();
    detail.files = vec![
        file(Format::Epub, 1_800_000, "e", None),
        file(Format::Mobi, 2_100_000, "m", None),
        file(Format::Epub, 1_700_000, "cm", Some("m")),
    ];
    let labels = |detail: &BookDetail| {
        let lines = file_lines(detail);
        lines.iter().map(|line| line.label).collect::<Vec<_>>()
    };

    // The EPUB joined first: the reader opens it, and not the copy made from the MOBI.
    detail.files[1].added = Some(at("2026-10-04"));
    assert_eq!(
        facts_line(&detail),
        "1871 · ~880 pages · English · EPUB, 1.8 MB"
    );
    assert_eq!(labels(&detail), ["Original", "Original", "File"]);

    // The MOBI joined first: the reader opens the copy made from it.
    detail.files[1].added = Some(at("2026-10-02"));
    assert_eq!(
        facts_line(&detail),
        "1871 · ~880 pages · English · MOBI, 2.1 MB · read as EPUB\u{a0}3"
    );
    assert_eq!(labels(&detail), ["Original", "Original", "For reading"]);

    // A comic archive opens as a comic, also beside a converted book.
    detail.row.formats = vec![Format::Cbz, Format::Mobi];
    detail.files[0] = file(Format::Cbz, 18_200_000, "c", None);
    assert_eq!(
        facts_line(&detail),
        "1871 · ~880 pages · English · CBZ, 18 MB"
    );
    assert_eq!(labels(&detail), ["Original", "Original", "File"]);
}

#[test]
fn the_well_shows_the_percent_the_page_the_time_read_and_the_time_left() {
    let stats = stats(&middlemarch());
    let pairs: Vec<(&str, &str)> = stats
        .iter()
        .map(|s| (s.value.as_str(), s.label.as_str()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("22%", "read"),
            ("~p. 196", "of 880"),
            ("7 h 40 min", "time read"),
            ("about 27 h", "left"),
        ]
    );
    // The page of the well is an estimate of a printed book, not a page of the reader.
    let tips: Vec<Option<&str>> = stats.iter().map(|s| s.tip).collect();
    assert_eq!(
        tips,
        [None, Some("Pages of a printed book, estimated"), None, None]
    );
    let comic = super::stats(&lantern_keeper());
    assert_eq!(comic[1].tip, None, "the page of a comic is its page");
    let mut done = middlemarch();
    done.row.status = Some(ReadingStatus::Read);
    done.page_count = None;
    done.time_spent_seconds = None;
    let pairs: Vec<String> = super::stats(&done).into_iter().map(|s| s.value).collect();
    assert_eq!(pairs, ["22%", "–", "–"]);
}

#[test]
fn the_page_of_a_percent_is_an_estimate_from_one_to_the_last_page() {
    assert_eq!(page_at(Some(0.0), Some(880)).as_deref(), Some("~p. 1"));
    assert_eq!(page_at(Some(100.0), Some(880)).as_deref(), Some("~p. 880"));
    assert_eq!(page_at(Some(50.0), None), None);
}

#[test]
fn the_status_menu_says_what_read_and_no_status_do() {
    let today = at("2026-10-17");
    let choices = status_choices(Some(ReadingStatus::CurrentlyReading), today);
    let labels: Vec<&str> = choices.iter().map(|c| c.label).collect();
    assert_eq!(
        labels,
        [
            "To read",
            "Next up",
            "Reading",
            "Read",
            "Did not finish",
            "No status"
        ]
    );
    assert!(choices[2].chosen);
    assert_eq!(
        choices[3].sub.as_deref(),
        Some("Finished today, 17\u{a0}Oct · progress to 100%")
    );
    assert_eq!(
        choices[5].sub.as_deref(),
        Some("The book leaves every status tab. Progress stays.")
    );
    let read = status_choices(Some(ReadingStatus::Read), today);
    assert_eq!(read[3].sub, None);
    assert!(status_choices(None, today)[5].chosen);
    assert_eq!(
        status_button(Some(ReadingStatus::CurrentlyReading)),
        "Status: Reading"
    );
    assert_eq!(status_button(None), "Set status");
}

/// "Reading" on a book read to its end starts a new read at 0 %, and its line says so
/// (`BookStatusFinished.dc.html`). A book that is not at 100 %, and a book that is already
/// Reading, keep their progress: no line.
#[test]
fn reading_on_a_book_read_to_its_end_says_that_the_new_read_starts_at_zero() {
    let today = at("2026-10-17");
    let mut row = middlemarch().row;
    row.status = Some(ReadingStatus::Read);
    row.percent_read = Some(100.0);
    let choices = book_status_choices(&row, today);
    assert_eq!(choices[2].label, "Reading");
    assert_eq!(
        choices[2].sub.as_deref(),
        Some("Starts a new read · progress to 0%")
    );
    assert!(choices[3].chosen);
    assert_eq!(choices[3].sub, None);
    row.percent_read = Some(40.0);
    assert_eq!(book_status_choices(&row, today)[2].sub, None);
    row.percent_read = Some(100.0);
    row.status = Some(ReadingStatus::CurrentlyReading);
    assert_eq!(book_status_choices(&row, today)[2].sub, None);
}

#[test]
fn a_part_of_a_star_sets_its_quarter() {
    assert_eq!(rating_for_part(4, 4), 16);
    assert_eq!(rating_for_part(4, 3), 15);
    assert_eq!(rating_for_part(4, 1), 13);
    assert_eq!(rating_for_part(1, 1), 1);
    assert_eq!(rating_for_part(5, 9), 20);
    assert_eq!(rating_text(Some(16)), "4 of 5");
    assert_eq!(rating_text(Some(15)), "3¾ of 5");
    assert_eq!(rating_text(Some(14)), "3½ of 5");
    assert_eq!(rating_text(Some(13)), "3¼ of 5");
    assert_eq!(rating_text(None), "Not rated");
}

#[test]
fn the_review_counts_its_words() {
    assert_eq!(
        word_count("Eliot writes  about\nordinary people."),
        "5 words"
    );
    assert_eq!(word_count("Yes."), "1 word");
    assert_eq!(word_count(""), "0 words");
}

#[test]
fn the_history_lists_the_latest_read_first_with_its_dates_and_rating() {
    let reads = vec![
        ReadRecord {
            number: 1,
            started: Some(at("2019-03-12")),
            finished: Some(at("2019-05-30")),
            outcome: ReadOutcome::Finished,
            rating: Some(8),
        },
        ReadRecord {
            number: 2,
            started: Some(at("2026-10-02")),
            finished: None,
            outcome: ReadOutcome::InProgress,
            rating: None,
        },
    ];
    let lines = history(&reads);
    assert_eq!(lines[0].label, "Reading now");
    assert_eq!(lines[0].dates, "Since 2\u{a0}Oct\u{a0}2026");
    assert_eq!(lines[1].label, "Finished");
    assert_eq!(lines[1].dates, "12\u{a0}Mar – 30\u{a0}May\u{a0}2019");
    assert_eq!(lines[1].rating, Some(8));
    let across = ReadRecord {
        started: Some(at("2018-12-03")),
        ..reads[0].clone()
    };
    assert_eq!(
        read_dates(&across),
        "3\u{a0}Dec\u{a0}2018 – 30\u{a0}May\u{a0}2019"
    );
}

/// `BookReread.dc.html`: "2 – 12 Oct 2026". The month shows once, and a read of one day
/// has one date.
#[test]
fn a_read_in_one_month_names_the_month_once() {
    let read = |started, finished| ReadRecord {
        number: 1,
        started: Some(at(started)),
        finished: Some(at(finished)),
        outcome: ReadOutcome::Finished,
        rating: None,
    };
    assert_eq!(
        read_dates(&read("2026-10-02", "2026-10-12")),
        "2 – 12\u{a0}Oct\u{a0}2026"
    );
    assert_eq!(
        read_dates(&read("2026-10-02", "2026-10-02")),
        "2\u{a0}Oct\u{a0}2026"
    );
    assert_eq!(
        read_dates(&read("2025-10-02", "2026-10-12")),
        "2\u{a0}Oct\u{a0}2025 – 12\u{a0}Oct\u{a0}2026"
    );
}

#[test]
fn the_rating_says_which_read_it_rates() {
    let finished = ReadRecord {
        number: 1,
        started: Some(at("2019-03-12")),
        finished: Some(at("2019-05-30")),
        outcome: ReadOutcome::Finished,
        rating: Some(8),
    };
    let read = Some(ReadingStatus::Read);
    // While the book stays finished, the rating is also the rating of its last read.
    assert_eq!(
        rating_read_line(read, std::slice::from_ref(&finished)).as_deref(),
        Some("Also the rating of your read finished 30\u{a0}May\u{a0}2019.")
    );
    // A finished book that the user put back: its finished read keeps its rating.
    for status in [
        Some(ReadingStatus::NextUp),
        Some(ReadingStatus::ToRead),
        None,
    ] {
        assert_eq!(
            rating_read_line(status, std::slice::from_ref(&finished)).as_deref(),
            Some("The read that you finish next gets this rating too."),
            "{status:?}"
        );
    }
    // During a new read, the rating waits for the end of that read.
    let reading = ReadRecord {
        number: 2,
        started: Some(at("2026-10-02")),
        finished: None,
        outcome: ReadOutcome::InProgress,
        rating: None,
    };
    let status = Some(ReadingStatus::CurrentlyReading);
    assert_eq!(
        rating_read_line(status, &[finished.clone(), reading]).as_deref(),
        Some("The read that you finish next gets this rating too.")
    );
    let abandoned = ReadRecord {
        outcome: ReadOutcome::Abandoned,
        number: 2,
        ..finished
    };
    let status = Some(ReadingStatus::DidNotFinish);
    assert_eq!(rating_read_line(status, &[abandoned]), None);
    assert_eq!(rating_read_line(read, &[]), None);
}

#[test]
fn the_review_notice_names_the_service_and_the_date_of_its_review() {
    let mut detail = middlemarch();
    let goodreads = ServiceInfo {
        id: "goodreads".into(),
        name: "Goodreads".into(),
        connected: true,
        last_synced: None,
        developer_key: ryn_api::DeveloperKeyState::NotNeeded,
    };
    assert_eq!(review_notice(&detail, &[]), None);
    detail.service_reviews = vec![ServiceReview {
        service: "goodreads".into(),
        name: "Goodreads".into(),
        updated: at("2019-05-30"),
    }];
    let notice = review_notice(&detail, std::slice::from_ref(&goodreads)).unwrap();
    assert_eq!(notice.service, "goodreads");
    assert_eq!(
        notice.title,
        "Goes to Goodreads with the next Readwyn ⇄ Goodreads sync."
    );
    assert_eq!(
        notice.text,
        "The Goodreads review was last updated 30\u{a0}May\u{a0}2019. The sync shows both before it changes anything."
    );
    detail.service_reviews.clear();
    let notice = review_notice(&detail, &[goodreads]).unwrap();
    assert_eq!(
        notice.text,
        "The sync shows both before it changes anything."
    );
}

#[test]
fn the_files_show_the_original_then_the_converted_epub() {
    let lines = file_lines(&middlemarch());
    assert_eq!(lines.len(), 2);
    assert_eq!(
        (
            lines[0].label,
            lines[0].format.as_str(),
            lines[0].name.as_str()
        ),
        ("Original", "MOBI", "Middlemarch - George Eliot.mobi")
    );
    assert_eq!(lines[0].note, "· 2.1 MB");
    assert_eq!(
        (
            lines[1].label,
            lines[1].format.as_str(),
            lines[1].name.as_str()
        ),
        ("For reading", "EPUB 3", "Converted from the MOBI")
    );
    assert_eq!(lines[1].note, "· 1.8 MB · 3\u{a0}Oct\u{a0}2026");
    let mut one = middlemarch();
    one.files.remove(0);
    one.files[0].converted_from = None;
    assert_eq!(file_lines(&one)[0].label, "File");
}

/// The controls of the page say the title before " / " or ": ", not the whole title with
/// its subtitle again.
#[test]
fn the_short_title_drops_the_subtitle() {
    assert_eq!(
        short_title(
            "The Odyssey / Rendered into English prose for the use of those who cannot read the original"
        ),
        "The Odyssey"
    );
    assert_eq!(short_title("Dune: Messiah"), "Dune");
    assert_eq!(short_title("Great Expectations"), "Great Expectations");
    assert_eq!(short_title(": Only a subtitle"), ": Only a subtitle");
}

/// A book with two originals has two converted copies. Each of the two buttons "Show in
/// folder" names its copy: the one that the reader opens is "For reading". Two copies with
/// the same label also name their originals; a file without a twin keeps the short name.
#[test]
fn two_converted_copies_name_their_originals_in_show_in_folder() {
    let mut detail = middlemarch();
    detail.files = vec![
        file(Format::Epub, 1_000_000, "e", None),
        file(Format::Pdf, 9_000_000, "p", None),
        file(Format::Mobi, 2_000_000, "m", None),
        file(Format::Epub, 900_000, "ce", Some("e")),
        file(Format::Epub, 800_000, "cp", Some("p")),
        file(Format::Epub, 700_000, "cm", Some("m")),
    ];
    let lines = file_lines(&detail);
    let spoken: Vec<String> = lines
        .iter()
        .map(|line| file_show_spoken(line, &lines))
        .collect();
    let show = text!("book-file-show-in-finder");
    assert_eq!(
        spoken,
        [
            format!("{show}: Original, EPUB"),
            format!("{show}: Original, PDF"),
            format!("{show}: Original, MOBI"),
            format!("{show}: File, EPUB 3, Converted from the PDF"),
            format!("{show}: File, EPUB 3, Converted from the MOBI"),
            format!("{show}: For reading, EPUB 3"),
        ]
    );
    let one = file_lines(&middlemarch());
    assert_eq!(
        file_show_spoken(&one[1], &one),
        format!("{show}: For reading, EPUB 3")
    );
}

#[test]
fn the_edition_lines_have_their_notes() {
    let detail = middlemarch();
    assert_eq!(
        language_line(&detail),
        Some((
            "English".to_owned(),
            Some("voice: English (UK), from the spelling".to_owned())
        ))
    );
    assert_eq!(
        pages_line(&detail),
        Some(("~880".to_owned(), Some("from the word count".to_owned())))
    );
    assert_eq!(
        words_line(&detail),
        Some((
            "316,059".to_owned(),
            Some("counted 3\u{a0}Oct\u{a0}2026".to_owned())
        ))
    );
}

#[test]
fn the_section_line_names_the_family_and_the_genre_and_says_automatic() {
    let mut detail = middlemarch();
    detail.section = BookSection {
        automatic: Genre::LiteraryFiction,
        chosen: None,
    };
    assert_eq!(
        section_line(&detail),
        (
            "Fiction › Literary fiction".to_owned(),
            Some("automatic".to_owned())
        )
    );
    detail.section.chosen = Some(Genre::HistoricalFiction);
    assert_eq!(
        section_line(&detail),
        ("Fiction › Historical fiction".to_owned(), None)
    );
    detail.section = BookSection::default();
    assert_eq!(
        section_line(&detail),
        ("Other".to_owned(), Some("automatic".to_owned()))
    );
}

#[test]
fn identifiers_open_their_site_or_copy() {
    let lines = identifier_lines(&middlemarch());
    let shown: Vec<(&str, &str, &str)> = lines
        .iter()
        .map(|l| (l.label.as_str(), l.value.as_str(), l.action.as_str()))
        .collect();
    assert_eq!(
        shown,
        [
            ("ISBN", "9780393974591", "Copy"),
            ("Goodreads", "19089", "Open in Goodreads"),
        ]
    );
    assert_eq!(
        lines[1].link.as_deref(),
        Some("https://www.goodreads.com/book/show/19089")
    );
}

#[test]
fn the_sources_and_the_origin_of_the_details() {
    let mut detail = middlemarch();
    assert_eq!(fetched_line(&detail), ("Not fetched yet".to_owned(), None));
    detail.metadata_fetched = Some(MetadataFetch {
        sources: vec!["Goodreads".into()],
        at: at("2026-10-03"),
    });
    assert_eq!(
        fetched_line(&detail),
        (
            "Goodreads".to_owned(),
            Some("fetched 3\u{a0}Oct\u{a0}2026".to_owned())
        )
    );
    assert_eq!(
        origin_line(&detail),
        (
            "Since 12\u{a0}Mar\u{a0}2019".to_owned(),
            Some("imported from calibre, book 1207".to_owned())
        )
    );
    detail.origin = BookOrigin::Added;
    assert_eq!(origin_line(&detail).1.as_deref(), Some("added"));
}

#[test]
fn the_remove_alert_says_what_goes_and_what_stays() {
    let mut detail = middlemarch();
    assert_eq!(
        remove_alert(&detail, "Home library", Some("Kobo")),
        (
            "Remove “Middlemarch” from Home library?".to_owned(),
            "Its files, 14 highlights and your review go too. The copy on your Kobo stays. The toast after the removal offers Undo for a few seconds. Then you can’t bring it back. Its data leaves the disk when you free the space of the library.".to_owned()
        )
    );
    detail.row.highlights = 0;
    detail.review = None;
    assert_eq!(
        remove_alert(&detail, "Home library", None).1,
        "Its files go too. The toast after the removal offers Undo for a few seconds. Then you can’t bring it back. Its data leaves the disk when you free the space of the library."
    );
}

#[test]
fn the_menu_labels_follow_the_device_the_copy_and_the_default_app() {
    assert_eq!(send_label(true), "Send to device again");
    assert_eq!(send_label(false), "Send to device");
    let detail = middlemarch();
    assert_eq!(
        offline_line(true, &detail),
        ryn_api::system::words("Kept on this Mac · 1.8 MB")
    );
    assert_eq!(open_in_label(Some("Books")), "Open in Books");
    assert_eq!(open_in_label(None), "Open in the default app");
    assert_eq!(
        join_and(&["a".into(), "b".into(), "c".into()]),
        "a, b and c"
    );
}

fn kobo_file(name: &str) -> DeviceFile {
    DeviceFile {
        key: "kobo:1".into(),
        device_name: name.into(),
        mount: PathBuf::from("/Volumes/KOBOeReader"),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: Some(at("2026-10-02")),
    }
}

#[test]
fn the_device_row_shows_the_format_the_device_and_the_date_sent() {
    let line = device_line(&kobo_file("Kobo Clara 2E"));
    assert_eq!(
        (
            line.label,
            line.format.as_str(),
            line.name.as_str(),
            line.note.as_str()
        ),
        (
            "On the device",
            "KEPUB",
            "Kobo Clara 2E",
            "· sent 2\u{a0}Oct\u{a0}2026"
        )
    );
    let mut unknown = kobo_file("Kobo Clara 2E");
    unknown.sent = None;
    assert_eq!(device_line(&unknown).note, "");
    assert_eq!(on_device_line(&[]), None);
    assert_eq!(
        on_device_line(&[kobo_file("Kobo Clara 2E")]).as_deref(),
        Some("On Kobo Clara 2E")
    );
    assert_eq!(
        on_device_line(&[kobo_file("Kobo Clara 2E"), kobo_file("Kobo Libra 2")]).as_deref(),
        Some("On Kobo Clara 2E and Kobo Libra 2")
    );
}

#[test]
fn the_progress_field_shows_the_whole_percent() {
    assert_eq!(progress_text(Some(22.3)), "22");
    assert_eq!(progress_text(Some(100.0)), "100");
    assert_eq!(progress_text(Some(0.0)), "0");
    assert_eq!(progress_text(None), "");
}

fn library() -> LibraryId {
    LibraryId("main".into())
}

#[test]
fn the_review_draft_saves_only_a_changed_text_and_keeps_a_waiting_edit() {
    let mut draft = ReviewDraft::default();
    assert_eq!(
        draft.load(Some(library()), BookId(1), "Old.").as_deref(),
        Some("Old.")
    );
    assert!(!draft.edited("Old."));
    assert_eq!(draft.to_save("Old."), None);
    assert!(draft.edited("New."));
    // A reload of the same book while the save waits keeps the typed text.
    assert_eq!(draft.load(Some(library()), BookId(1), "Old."), None);
    assert_eq!(draft.to_save("New.").as_deref(), Some("New."));
    draft.saved(
        &BookTarget {
            library: library(),
            book: BookId(1),
        },
        "New.",
        "New.",
    );
    assert!(!draft.dirty);
    assert_eq!(draft.to_save("New."), None);
    // The reload after the save brings the text that the field shows: the
    // field keeps its text, and its caret.
    assert_eq!(draft.load(Some(library()), BookId(1), "New."), None);
    // Another Mac changed the review: the field takes it.
    assert_eq!(
        draft.load(Some(library()), BookId(1), "Newer.").as_deref(),
        Some("Newer.")
    );
    assert_eq!(
        draft.load(Some(library()), BookId(2), "Other.").as_deref(),
        Some("Other.")
    );
    assert_eq!(
        draft.load(Some(library()), BookId(1), "Newer.").as_deref(),
        Some("Newer.")
    );
}

#[test]
fn a_guest_sees_three_tabs_and_a_comic_has_no_highlights_tab() {
    let detail = middlemarch();
    assert_eq!(
        tabs(&detail, true),
        vec![
            (BookTab::Overview, "Overview", None),
            (BookTab::Highlights, "Highlights", Some(14)),
            (BookTab::Review, "Review", None),
            (BookTab::Details, "Details", None),
            (BookTab::Accessibility, "Accessibility", None),
        ]
    );
    assert_eq!(
        tabs(&detail, false),
        vec![
            (BookTab::Overview, "Overview", None),
            (BookTab::Details, "Details", None),
            (BookTab::Accessibility, "Accessibility", None),
        ]
    );
    let comic: Vec<BookTab> = tabs(&lantern_keeper(), true)
        .into_iter()
        .map(|(tab, _, _)| tab)
        .collect();
    assert_eq!(
        comic,
        vec![
            BookTab::Overview,
            BookTab::Review,
            BookTab::Details,
            BookTab::Accessibility
        ]
    );
}

#[test]
fn the_highlight_count_is_the_row_count_or_the_loaded_highlights() {
    let mut detail = middlemarch();
    assert_eq!(highlight_count(&detail), 14);
    detail.row.highlights = 0;
    assert_eq!(highlight_count(&detail), 0);
}

#[test]
fn the_more_menu_follows_the_level_the_other_mac_the_device_and_a_comic() {
    use MoreAction::*;
    let book = middlemarch();
    let admin = MoreFacts {
        admin: true,
        device: true,
        ..MoreFacts::default()
    };
    assert_eq!(
        more_actions(&book, admin),
        vec![
            ReadPrivately,
            Listen,
            Rule,
            EditDetails,
            FetchMetadata,
            CountWords,
            Split,
            MergeWithOthers,
            CreateAudiobook,
            Rule,
            SendToDevice,
            ShowInFinder,
            OpenFile,
            Rule,
            Remove,
        ]
    );
    // At the Read level on another Mac (`BookMenuRemote.dc.html`).
    let remote = MoreFacts {
        remote: true,
        ..MoreFacts::default()
    };
    assert_eq!(
        more_actions(&book, remote),
        vec![
            ReadPrivately,
            Listen,
            Rule,
            AvailableOffline,
            CreateAudiobook,
            Rule,
            OpenFile,
            ShowInFinder,
        ]
    );
    // A comic has no copy for offline reading, no word count, no split, no listening, and
    // no audiobook.
    let comic = lantern_keeper();
    let comic_facts = MoreFacts {
        admin: true,
        remote: true,
        ..MoreFacts::default()
    };
    assert_eq!(
        more_actions(&comic, comic_facts),
        vec![
            ReadPrivately,
            Rule,
            EditDetails,
            FetchMetadata,
            Rule,
            OpenFile,
            ShowInFinder,
            Rule,
            Remove,
        ]
    );
    let mut unreadable = middlemarch();
    unreadable.row.readable = false;
    let local = MoreFacts {
        admin: true,
        ..MoreFacts::default()
    };
    assert_eq!(
        more_actions(&unreadable, local),
        vec![
            EditDetails,
            FetchMetadata,
            CountWords,
            Rule,
            ShowInFinder,
            OpenFile,
            Rule,
            Remove,
        ]
    );
}

#[test]
fn the_device_short_name_is_the_model_else_the_label() {
    let mut device = ryn_api::DeviceInfo {
        model: Some("Kobo Clara 2E".into()),
        ..Default::default()
    };
    assert_eq!(device_short_name(Some(&device)), "Kobo Clara 2E");
    device.model = None;
    assert_eq!(device_short_name(Some(&device)), "Device");
    assert_eq!(device_short_name(None), "Device");
}

#[test]
fn the_history_stars_show_full_stars_and_a_part_of_a_star() {
    assert_eq!(rating_stars(14), "★★★½");
    assert_eq!(rating_stars(15), "★★★¾");
    assert_eq!(rating_stars(13), "★★★¼");
    assert_eq!(rating_stars(16), "★★★★");
    assert_eq!(rating_stars(1), "¼");
    assert_eq!(rating_stars(0), "");
}

#[test]
fn a_shelf_name_has_no_spaces_at_its_ends_and_is_not_blank() {
    assert_eq!(shelf_name("  Holiday  ").as_deref(), Some("Holiday"));
    assert_eq!(shelf_name("   "), None);
    assert_eq!(shelf_name(""), None);
}

#[test]
fn the_details_lines_say_the_page_the_progress_note_the_series_and_the_fetch() {
    let mut detail = middlemarch();
    assert_eq!(page_of_line(&detail).as_deref(), Some("~p. 196 of 880"));
    assert_eq!(
        page_of_line(&lantern_keeper()).as_deref(),
        Some("p. 12 of 24")
    );
    assert_eq!(
        progress_note(false, None),
        "Moves your place without opening the book. The reader opens at the start of that page."
    );
    assert_eq!(
        progress_note(true, Some("Kobo")),
        "Moves your place without opening the comic. The reader opens at that page. Your Kobo gets it at the next Readwyn → Device sync."
    );
    assert_eq!(or_not_set(Some("Penguin".into())), "Penguin");
    assert_eq!(or_not_set(Some(String::new())), "Not set");
    assert_eq!(or_not_set(None), "Not set");
    assert_eq!(noted_or_not_set(None), ("Not set".into(), None));
    assert_eq!(series_line(&detail), None);
    detail.row.series = Some(ryn_api::SeriesRef {
        name: "Discworld".into(),
        index: 2.5,
    });
    assert_eq!(series_line(&detail).as_deref(), Some("Discworld #2.5"));
    assert_eq!(fetch_label(&detail), "Fetch details");
    detail.metadata_fetched = Some(MetadataFetch {
        sources: vec![],
        at: at("2026-10-03"),
    });
    assert_eq!(fetch_label(&detail), "Fetch again");
}

#[test]
fn a_load_of_another_book_first_saves_a_waiting_review() {
    let mut draft = ReviewDraft::default();
    assert!(!draft.flushes_before(Some(&library()), BookId(1)));
    draft.load(Some(library()), BookId(1), "Old.");
    assert!(
        !draft.flushes_before(Some(&library()), BookId(2)),
        "nothing waits"
    );
    draft.edited("New.");
    assert!(draft.flushes_before(Some(&library()), BookId(2)));
    assert!(
        !draft.flushes_before(Some(&library()), BookId(1)),
        "the same book keeps its edit"
    );
    assert!(
        draft.flushes_before(Some(&LibraryId("other".into())), BookId(1)),
        "the book with the same ID in another library is another book"
    );
}

#[test]
fn the_shown_file_is_the_epub_else_a_file_of_another_format() {
    let detail = middlemarch();
    let shown = shown_file(&detail).map(|f| f.format);
    assert_eq!(shown, Some(Format::Epub));
    assert_eq!(
        default_app_line(shown_file(&detail)),
        "The default app for EPUB files"
    );

    let mut mobi = middlemarch();
    mobi.files.truncate(1);
    assert_eq!(shown_file(&mobi).map(|f| f.format), Some(Format::Mobi));

    let mut none = middlemarch();
    none.files.clear();
    assert_eq!(shown_file(&none), None);
    assert_eq!(default_app_line(None), "The default app for book files");
}

/// A screen reader hears a new status and a new shelf once they are stored.
#[test]
fn a_new_status_and_a_new_shelf_are_said() {
    assert_eq!(status_said(Some(ReadingStatus::NextUp)), "Status: Next up");
    assert_eq!(status_said(None), "No status");
    assert_eq!(shelf_said("Book club", true), "Added to Book club");
    assert_eq!(shelf_said("Book club", false), "Removed from Book club");
}

/// "Set" of the progress said nothing: a stored progress is said with its value.
#[test]
fn a_stored_progress_is_said_with_its_value() {
    assert_eq!(progress_said(40.0), "Progress: 40 %");
    assert_eq!(progress_said(42.5), "Progress: 42.5 %");
}

/// The choice Read said "Finished today, 17\u{a0}Oct" as if it were a fact of the book: it
/// says what it does.
#[test]
fn the_choice_read_says_what_it_does() {
    let today = at("2026-10-17");
    let choices = status_choices(Some(ReadingStatus::CurrentlyReading), today);
    assert_eq!(
        status_choice_description(&choices[3], today).as_deref(),
        Some("Marks the book read, finished today, 17\u{a0}Oct")
    );
    assert_eq!(
        status_choice_description(&choices[5], today).as_deref(),
        Some("The book leaves every status tab. Progress stays.")
    );
    let read = status_choices(Some(ReadingStatus::Read), today);
    assert_eq!(
        status_choice_description(&read[3], today).as_deref(),
        Some("For a book that you finished.")
    );
}

/// Each status (To read, Next up, Reading, Did not finish) says what it means, so that a
/// reader can tell To read from Next up.
#[test]
fn each_status_of_the_menu_says_what_it_means() {
    let today = at("2026-10-17");
    let choices = status_choices(Some(ReadingStatus::Read), today);
    let said: Vec<Option<String>> = choices
        .iter()
        .map(|c| status_choice_description(c, today))
        .collect();
    assert_eq!(
        said,
        [
            Some("For a book that you mean to read some day.".to_owned()),
            Some("For a book that you read next.".to_owned()),
            Some("For a book that you are reading now.".to_owned()),
            Some("For a book that you finished.".to_owned()),
            Some("For a book that you stopped and do not mean to finish.".to_owned()),
            Some("The book leaves every status tab. Progress stays.".to_owned()),
        ]
    );
}

/// A figure of the well says its value and its label in one: otherwise flat review reads
/// all the labels on one line and all the values on another.
#[test]
fn each_figure_of_the_well_says_its_value_and_its_label_in_one() {
    let spoken: Vec<String> = stats(&middlemarch()).iter().map(Stat::spoken).collect();
    assert_eq!(
        spoken,
        [
            "22% read",
            "~p. 196 of 880",
            "7 h 40 min time read",
            "about 27 h left",
        ]
    );
}

/// Without a status, the button says that the book has no status, not only "Set status".
#[test]
fn the_status_button_says_no_status_when_the_book_has_none() {
    assert_eq!(status_button_spoken(None), "Set status, No status");
    assert_eq!(
        status_button_spoken(Some(ReadingStatus::CurrentlyReading)),
        "Status: Reading"
    );
}

/// The start of "Available offline" is said, and its end says that the book is kept.
#[test]
fn the_end_of_available_offline_says_that_the_book_is_kept() {
    assert_eq!(
        offline_said(true),
        Some(&*ryn_api::system::words("Kept on this Mac"))
    );
    assert_eq!(offline_said(false), None);
}

/// "Send to device" says whether the book goes as KEPUB or EPUB, and where that is chosen,
/// not only the device.
#[test]
fn send_to_device_says_the_format_of_the_copy_and_where_it_changes() {
    let kobo = ryn_api::DeviceInfo {
        model: Some("Kobo Libra Colour".into()),
        kind: ryn_api::DeviceKind::Kobo,
        ..Default::default()
    };
    let detail = middlemarch();
    let kepub = DeviceOptions {
        convert_to_kepub: true,
        ..Default::default()
    };
    let epub = DeviceOptions {
        convert_to_kepub: false,
        ..Default::default()
    };
    assert_eq!(
        send_description(Some(&kobo), Some(kepub), &detail),
        "Kobo Libra Colour. The book goes as KEPUB, the format of Kobo. \
         “Options for this device” on the Sync page changes it."
    );
    assert_eq!(
        send_description(Some(&kobo), Some(epub), &detail),
        "Kobo Libra Colour. The book goes as EPUB. \
         “Options for this device” on the Sync page changes it."
    );
    assert_eq!(
        send_description(Some(&kobo), None, &detail),
        "Kobo Libra Colour. The book goes as KEPUB or EPUB, as \
         “Options for this device” on the Sync page sets."
    );
    let kindle = ryn_api::DeviceInfo {
        model: Some("Kindle Paperwhite".into()),
        kind: ryn_api::DeviceKind::Kindle,
        ..Default::default()
    };
    assert_eq!(
        send_description(Some(&kindle), Some(kepub), &detail),
        "Kindle Paperwhite"
    );
    let mut pdf = middlemarch();
    pdf.row.formats = vec![Format::Pdf];
    assert_eq!(
        send_description(Some(&kobo), Some(kepub), &pdf),
        "Kobo Libra Colour"
    );
}

/// The page of a book says its status with the word "status", as the book of the library
/// does, not as bare words after the authors ("The page of Walden, by Thoreau, Henry David,
/// Next up").
#[test]
fn the_page_says_the_status_with_its_word() {
    let mut row = middlemarch().row;
    row.status = Some(ReadingStatus::NextUp);
    row.percent_read = None;
    assert_eq!(
        page_spoken(&row),
        "The page of Middlemarch, by George Eliot, status Next up"
    );
    row.status = Some(ReadingStatus::CurrentlyReading);
    row.percent_read = Some(22.3);
    assert_eq!(
        page_spoken(&row),
        "The page of Middlemarch, by George Eliot, status Reading, 22 %"
    );
    row.status = None;
    row.percent_read = None;
    assert_eq!(
        page_spoken(&row),
        "The page of Middlemarch, by George Eliot"
    );
}

/// "Remove from device" and the status after it name the book first; the format is a detail
/// after it.
#[test]
fn remove_from_device_names_the_book_and_then_the_format() {
    assert_eq!(
        device_remove_spoken("Meditations", &kobo_file("Kobo Libra Colour")),
        "Remove Meditations from Kobo Libra Colour (KEPUB)"
    );
}

#[test]
fn the_genres_row_names_the_genre_that_the_tags_give() {
    let mut detail = middlemarch();
    detail.genres = vec![];
    detail.tags = vec!["Novela".into(), "Ciencia ficción".into()];
    detail.section = BookSection {
        automatic: Genre::ScienceFiction,
        chosen: None,
    };
    assert_eq!(
        genres_note(&detail).as_deref(),
        Some("from the tags: Science fiction")
    );
    // A stored genre, a chosen section, or no genre at all: no note.
    detail.section.chosen = Some(Genre::Fantasy);
    assert_eq!(genres_note(&detail), None);
    detail.section = BookSection::default();
    assert_eq!(genres_note(&detail), None);
    detail.section.automatic = Genre::ScienceFiction;
    detail.genres = vec!["Science Fiction".into()];
    assert_eq!(genres_note(&detail), None);
}
