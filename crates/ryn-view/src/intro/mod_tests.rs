use super::*;
use ryn_api::{Accessibility, LargerText};

#[test]
fn the_first_run_starts_with_the_choices_and_ends_after_the_last_slide() {
    let mut intro = Intro::first_run();
    assert_eq!(intro.step, IntroStep::Choices);
    assert_eq!(intro.place(), None);
    assert!(!intro.can_close());
    assert!(!intro.advance());
    assert_eq!(intro.step, IntroStep::Slide(0));
    assert_eq!(intro.place().as_deref(), Some("1 of 6"));
    assert!(!intro.can_go_back());
    for _ in 1..SLIDES.len() {
        assert_eq!(intro.next_label(false), "Next");
        assert!(!intro.advance());
    }
    assert_eq!(intro.step, IntroStep::Slide(5));
    assert_eq!(intro.next_label(false), "Start reading");
    assert!(intro.advance());
}

/// In an empty library, the last button says where it goes (`Introduction.dc.html`). With
/// books, it stays "Start reading" (`IntroductionStartReading.dc.html`).
#[test]
fn the_last_button_goes_to_the_library_when_the_library_has_no_books() {
    let mut intro = Intro::again();
    assert_eq!(intro.next_label(true), "Next");
    for _ in 1..SLIDES.len() {
        intro.advance();
    }
    assert!(intro.on_last_slide());
    assert_eq!(intro.next_label(true), "Go to my library");
    assert_eq!(intro.next_label(false), "Start reading");
}

/// Each slide but the last has "Skip", and Escape closes the slides at the first run too.
/// The sheet of the choices does not close.
#[test]
fn skip_and_escape_close_the_slides_of_the_first_run() {
    let mut intro = Intro::first_run();
    assert!(!intro.can_close(), "the choices stay");
    assert!(!intro.can_skip(), "the choices have no Skip");
    intro.advance();
    for _ in 1..SLIDES.len() {
        assert!(intro.can_close(), "{:?}", intro.step);
        assert!(intro.can_skip(), "{:?}", intro.step);
        intro.advance();
    }
    assert!(intro.on_last_slide());
    assert!(intro.can_close(), "Escape closes the last slide");
    assert!(!intro.can_skip(), "the last slide has no Skip");
    let again = Intro::again();
    assert!(again.can_close() && again.can_skip());
}

#[test]
fn back_stops_at_the_first_slide_and_never_goes_to_the_choices() {
    let mut intro = Intro::first_run();
    intro.advance();
    intro.advance();
    assert_eq!(intro.step, IntroStep::Slide(1));
    intro.back();
    assert_eq!(intro.step, IntroStep::Slide(0));
    intro.back();
    assert_eq!(intro.step, IntroStep::Slide(0));
}

#[test]
fn help_shows_the_slides_again_and_they_can_close() {
    let intro = Intro::again();
    assert_eq!(intro.step, IntroStep::Slide(0));
    assert!(intro.can_close());
    assert!(!intro.ends_first_run());
}

/// "Skip" shows on each slide but the last, at the first run and when Help shows the
/// slides again. The last slide has its last button, which does the same. The sheet of the
/// choices has "Skip introduction" in place of "Skip" ([`Intro::can_skip_choices`]).
#[test]
fn skip_shows_on_each_slide_but_the_last() {
    for mut intro in [Intro::first_run(), Intro::again()] {
        if intro.step == IntroStep::Choices {
            assert!(!intro.can_skip());
            intro.advance();
        }
        for index in 0..SLIDES.len() - 1 {
            assert_eq!(intro.step, IntroStep::Slide(index));
            assert!(intro.can_skip(), "slide {index}");
            intro.advance();
        }
        assert_eq!(intro.step, IntroStep::Slide(SLIDES.len() - 1));
        assert!(!intro.can_skip());
    }
}

/// Escape on a slide of the first run does what "Skip" does: the introduction ends, and
/// the first run does not show again. Escape on the sheet of the choices does nothing.
#[test]
fn escape_on_a_slide_of_the_first_run_ends_it_and_not_on_the_choices() {
    let mut intro = Intro::first_run();
    assert!(!intro.can_close());
    intro.advance();
    for index in 0..SLIDES.len() {
        assert_eq!(intro.step, IntroStep::Slide(index));
        assert!(intro.can_close(), "slide {index}");
        assert!(intro.ends_first_run());
        intro.advance();
    }
}

/// "Skip introduction" of the sheet of the choices ends the first run at once: the slides
/// do not show, the choices that the user made on the sheet stay, and the first run does
/// not show again (`FirstRunAccessibility.dc.html`).
#[test]
fn skip_introduction_on_the_choices_ends_the_first_run_without_the_slides() {
    let intro = Intro::first_run();
    assert_eq!(intro.step, IntroStep::Choices);
    assert!(intro.can_skip_choices());
    assert_eq!(intro.skip_choices_label(), "Skip introduction");
    let chosen = Accessibility {
        larger_text: LargerText::Percent150,
        stronger_contrast: Some(true),
        less_motion: Some(false),
        shapes: None,
        sound_cues: false,
        introduced: false,
    };
    let ended = intro.ended(chosen);
    assert_eq!(
        ended,
        Accessibility {
            introduced: true,
            ..chosen
        },
        "the choices stay, and the first run does not show again"
    );
    assert_eq!(intro.slide(), None, "no slide showed");
}

/// "Skip introduction" is only on the sheet of the choices: the slides have "Skip", and
/// the slides of Help do not change whether the first run ended.
#[test]
fn skip_introduction_is_only_on_the_choices() {
    let mut intro = Intro::first_run();
    intro.advance();
    for _ in 0..SLIDES.len() {
        assert!(!intro.can_skip_choices(), "{:?}", intro.step);
        intro.advance();
    }
    let again = Intro::again();
    assert!(!again.can_skip_choices());
    let chosen = Accessibility::default();
    assert_eq!(again.ended(chosen), chosen);
}

/// "Skip" says what it skips: its tooltip and its name for a screen reader.
#[test]
fn skip_names_what_it_skips() {
    let intro = Intro::again();
    assert_eq!(intro.skip_label(), "Skip");
    assert_eq!(intro.skip_tip(), "Skip the introduction");
}

#[test]
fn a_screen_reader_hears_the_sentence_and_the_place() {
    let mut intro = Intro::again();
    intro.advance();
    assert_eq!(
        intro.spoken().as_deref(),
        Some(
            "On a book’s page, “Read” opens it, and the “…” button sends it to your e-reader. 2 of 6"
        )
    );
    assert_eq!(intro.dialog_label(), "Readwyn introduction, 2 of 6");
    assert_eq!(
        Intro::first_run().dialog_label(),
        "Make Readwyn easy for you"
    );
}

#[test]
fn each_slide_has_one_sentence_and_there_are_six_at_most() {
    assert!(SLIDES.len() <= 6);
    for slide in SLIDES.map(Slide::of) {
        assert_eq!(
            slide.sentence.matches(". ").count(),
            0,
            "{}",
            slide.sentence
        );
        assert!(slide.sentence.ends_with('.'));
    }
}

/// The sentences name the buttons as the screens draw them: the page of a book draws
/// "More actions" as the icon button "…", and the reader always shows "Aa" (its label
/// "Text" shows only in a wide window).
#[test]
fn the_sentences_name_the_buttons_as_the_screens_draw_them() {
    let book = Slide::of(Picture::BookMenu).sentence;
    assert!(book.contains("“…”"), "{book}");
    assert!(!book.contains("More actions"), "{book}");
    let reader = Slide::of(Picture::ReaderText).sentence;
    let aa = format!("“{}”", text!("reader-aa"));
    assert!(reader.contains(&aa), "{reader}");
    assert!(!reader.contains("“Text”"), "{reader}");
}

/// Return presses "Next" on the sheet of the choices. On a slide it presses "Next" while the
/// focus is on "Next" or on no control; Return on "Back" presses "Back".
#[test]
fn return_presses_next_unless_another_control_of_a_slide_has_the_focus() {
    let mut intro = Intro::first_run();
    assert!(intro.return_presses_next(false));
    assert!(intro.return_presses_next(true));
    intro.advance();
    intro.advance();
    assert_eq!(intro.step, IntroStep::Slide(1));
    assert!(intro.return_presses_next(false));
    assert!(!intro.return_presses_next(true));
}

/// The tooltips of "Back" and "Next" name the arrow keys that do the same.
#[test]
fn back_and_next_name_their_arrow_keys() {
    assert_eq!(Intro::first_run().next_tip(false), None);
    let mut intro = Intro::again();
    assert_eq!(intro.back_tip(), "Back · ←");
    assert_eq!(intro.next_tip(false), Some("Next · →"));
    for _ in 1..SLIDES.len() {
        intro.advance();
    }
    assert_eq!(intro.next_tip(false), Some("Start reading · →"));
    assert_eq!(intro.next_tip(true), Some("Go to my library · →"));
}

/// The picture of the last slide gives the short form of the welcome page: the same files
/// that "Add books" takes, comics too, and no folder ("Add books" takes files).
#[test]
fn the_start_slide_and_the_welcome_page_name_the_same_files() {
    let picture = text!("intro-picture-add-books-line");
    let welcome = text!("library-welcome-add-line");
    for format in ["EPUB", "MOBI", "AZW3", "PDF", "OEB", "CBZ", "CB7", "CBT"] {
        assert!(picture.contains(format), "{picture}");
        assert!(welcome.contains(format), "{welcome}");
    }
    assert!(!picture.contains("folder"), "{picture}");
    assert!(
        welcome.starts_with(picture.trim_end_matches('.')),
        "{welcome}"
    );
}
