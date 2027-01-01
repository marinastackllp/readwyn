use crate::bookmark_and_word_not_stored::look_up_word;
use crate::common;
use crate::common::health::{checks_of, found_details, panel, small_cover};
use crate::common::health_run_of_each_library::found_covers;
use crate::common::library3d;
use crate::common::notebook::two_saved_words;
use crate::common::pairing::server_with_request;
use crate::common::quit_while_a_change_of_the_library_is_open::*;
use crate::common::quit_while_a_store_is_open::in_reader;
use crate::common::smart_shelves::short_reads;
use crate::common::updates::notice;
use crate::listen::apply_audiobook;
use crate::quit_while_a_store_is_open::{Opened, Stored, each_ends_with_its_store_one_time};
use crate::stats::season_card;

use std::sync::Arc;
use std::time::Duration;

use common::{Shared, *};
use gpui::accesskit::Role;
use gpui::{Context, TestAppContext};
use ryn_api::health::{Check, DetailField, FixChange, FixField, FixPreview, FixRequest};
use ryn_api::*;
use ryn_test_rules::waits::until_the_other_threads_wait;
use ryn_ui::LibraryWindow;
use ryn_view::health::HealthSheet;
use ryn_view::intro::Intro;
use ryn_view::smart::SmartForm;
use ryn_view::state::{BookTab, NotebookView, Screen};

type Act = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

fn list_of<T: Clone + Send + 'static>(list: &Shared<T>, name: fn(&T) -> String) -> Stored {
    let list = list.clone();
    Box::new(move || list.lock().unwrap().iter().map(name).collect())
}

fn changes(fake: &Fake) -> Stored {
    list_of(&fake.stored_changes, String::clone)
}

fn opened(
    cx: &mut TestAppContext,
    fake: Fake,
    stored: Stored,
    before: Act,
    change: Act,
) -> Opened<'_> {
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| before(v, cx));
    view.update(vcx, change);
    (view, vcx, stored)
}

#[test]
fn the_end_of_the_app_stores_a_change_of_a_highlight_on_the_page_of_the_book() {
    type Show = fn(&[Annotation]) -> Vec<String>;
    fn open_tab(cx: &mut TestAppContext, show: Show) -> Opened<'_> {
        let fake = annotated_middlemarch(vec![anchored("tea", 5, 19, HighlightColor::Yellow)]);
        let details = fake.details.clone();
        let stored = move || show(&details.lock().unwrap()[0].annotations);
        let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
        update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
        update(&view, vcx, |v, window, cx| {
            v.set_book_tab(BookTab::Highlights, window, cx);
        });
        (view, vcx, Box::new(stored))
    }
    each_ends_with_its_store_one_time(&[
        (
            "the colour",
            |cx| {
                let (view, vcx, stored) = open_tab(cx, |all| {
                    let new = all.iter().filter(|a| a.color != HighlightColor::Yellow);
                    new.map(|a| format!("{:?}", a.color)).collect()
                });
                view.update(vcx, |v, cx| {
                    v.set_highlight_colour(0, HighlightColor::Pink, cx);
                });
                (view, vcx, stored)
            },
            "Pink",
        ),
        (
            "the delete",
            |cx| {
                let (view, vcx, stored) = open_tab(cx, |all| match all.is_empty() {
                    true => vec!["deleted".into()],
                    false => Vec::new(),
                });
                click(vcx, Role::Button, "Delete");
                (view, vcx, stored)
            },
            "deleted",
        ),
        (
            "Undo",
            |cx| {
                let (view, vcx, stored) =
                    open_tab(cx, |all| all.iter().map(|a| a.id.clone()).collect());
                click(vcx, Role::Button, "Delete");
                settle(vcx);
                view.update(vcx, |v, cx| v.undo_delete(cx));
                (view, vcx, stored)
            },
            "tea",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_a_change_of_the_words() {
    each_ends_with_its_store_one_time(&[
        (
            "a removed group",
            |cx| {
                let fake = two_saved_words();
                let stored = list_of(&fake.removed_words, String::clone);
                let words: Act = |v, cx| {
                    v.go(Screen::Notebook, cx);
                    v.set_notebook_view(NotebookView::Words, cx);
                };
                let (view, vcx, stored) = opened(cx, fake, stored, words, |_, _| {});
                view.update_in(vcx, |v, window, cx| v.remove_word_group_in(0, window, cx));
                (view, vcx, stored)
            },
            "forlorn",
        ),
        (
            "a word of a book",
            |cx| {
                let fake = middlemarch();
                let stored = changes(&fake);
                let (view, vcx) = look_up_word(cx, fake, false);
                in_reader(&view, vcx, |r, cx| r.toggle_saved_word(cx));
                (view, vcx, stored)
            },
            "discouragement",
        ),
    ]);
}

pub fn library_with_shelves() -> Fake {
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.shelves = vec![value("Victorian", 18)];
    fake.facets.smart_shelves = vec![short_reads()];
    fake
}

#[test]
fn the_end_of_the_app_stores_a_change_of_a_shelf() {
    each_ends_with_its_store_one_time(&[
        (
            "a new smart shelf",
            |cx| {
                let fake = library_with_shelves();
                let stored = list_of(&fake.smart_saved, |saved| saved.1.clone());
                let form: Act = |v, cx| {
                    v.open_smart_form(SmartForm::with("Soon", short_reads().rules), cx);
                };
                opened(cx, fake, stored, form, |v, cx| v.save_smart_shelf(cx))
            },
            "Soon",
        ),
        (
            "a deleted smart shelf",
            |cx| {
                let fake = library_with_shelves();
                let stored = list_of(&fake.smart_removed, String::clone);
                let form: Act = |v, cx| v.edit_smart_shelf(&short_reads(), cx);
                opened(cx, fake, stored, form, |v, cx| v.delete_smart_shelf(cx))
            },
            "a",
        ),
        (
            "a renamed shelf",
            |cx| {
                let fake = library_with_shelves();
                let stored = list_of(&fake.shelves_renamed, |(_, name)| name.clone());
                let form: Act = |v, cx| {
                    let mut form = SmartForm::of_hand_shelf("Victorian");
                    form.name = "Old novels".into();
                    v.open_smart_form(form, cx);
                };
                opened(cx, fake, stored, form, |v, cx| v.save_smart_shelf(cx))
            },
            "Old novels",
        ),
        (
            "a deleted shelf",
            |cx| {
                let fake = library_with_shelves();
                let stored = list_of(&fake.shelves_removed, String::clone);
                let form: Act = |v, cx| v.edit_hand_shelf("Victorian", cx);
                opened(cx, fake, stored, form, |v, cx| v.delete_smart_shelf(cx))
            },
            "Victorian",
        ),
    ]);
}

const HEALTH: Act = |v, cx| v.go(Screen::Health, cx);

#[test]
fn the_end_of_the_app_stores_a_change_of_library_health() {
    each_ends_with_its_store_one_time(&[
        (
            "not duplicates",
            |cx| {
                let fake = panel();
                let stored = changes(&fake);
                opened(cx, fake, stored, HEALTH, |v, cx| {
                    v.mark_not_duplicates(0, cx)
                })
            },
            "not duplicates: 2",
        ),
        (
            "Undo of not duplicates",
            |cx| {
                let fake = panel();
                let stored = list_of(&fake.undone_not_duplicates, |books| format!("{books:?}"));
                let (view, vcx, stored) = opened(cx, fake, stored, HEALTH, |v, cx| {
                    v.mark_not_duplicates(0, cx)
                });
                settle(vcx);
                view.update(vcx, |v, cx| v.undo_not_duplicates(cx));
                (view, vcx, stored)
            },
            "[BookId(1), BookId(2)]",
        ),
        (
            "an ignored finding",
            |cx| {
                let fake = panel();
                let stored = list_of(&fake.ignored, |found| format!("{found:?}"));
                opened(cx, fake, stored, HEALTH, |v, cx| {
                    v.ignore_finding(BookId(3), Check::Case, cx)
                })
            },
            "(BookId(3), Case)",
        ),
        (
            "a finding that shows again",
            |cx| {
                let fake = panel();
                let stored = list_of(&fake.shown_again, |found| format!("{found:?}"));
                opened(cx, fake, stored, HEALTH, |v, cx| {
                    v.show_finding_again(BookId(3), Check::Case, cx)
                })
            },
            "(BookId(3), Case)",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_a_repair_of_library_health() {
    each_ends_with_its_store_one_time(&[
        (
            "combined copies",
            |cx| {
                let fake = panel();
                let stored = list_of(&fake.health_merges, |merge| format!("{:?}", merge.others));
                let (view, vcx, stored) = opened(cx, fake, stored, HEALTH, |v, cx| {
                    v.open_duplicate_merge(0, cx)
                });
                settle(vcx);
                view.update(vcx, |v, cx| v.apply_merge(cx));
                (view, vcx, stored)
            },
            "[BookId(2)]",
        ),
        (
            "a fix",
            |cx| {
                let fake = panel();
                let stored = list_of(&fake.health_fixes, |fixes| fixes[0].after.clone());
                let sheet: Act = |v, cx| {
                    v.go(Screen::Health, cx);
                    v.open_fix(FixRequest::Case { book: None }, cx);
                };
                opened(cx, fake, stored, sheet, |v, cx| {
                    let change = FixChange {
                        book: BookId(3),
                        title: "MIDDLEMARCH".into(),
                        field: FixField::Title,
                        before: "MIDDLEMARCH".into(),
                        after: "Middlemarch".into(),
                        authors: Vec::new(),
                        series: None,
                    };
                    if let Some(HealthSheet::Fix(sheet)) = &mut v.state.health.sheet {
                        sheet.preview = Some(FixPreview {
                            changes: vec![change],
                            ..FixPreview::default()
                        });
                    }
                    v.apply_fix(cx);
                })
            },
            "Middlemarch",
        ),
        (
            "found details",
            |cx| {
                let fake = panel();
                let stored = changes(&fake);
                let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
                checks_of(&view, vcx, Check::MissingDetails);
                view.update_in(vcx, |v, window, cx| {
                    let mut run = found_details();
                    run.reviewing = true;
                    v.set_fetch_details(run, window, cx);
                    v.apply_details(window, cx);
                });
                (view, vcx, stored)
            },
            "details: 2",
        ),
        (
            "found covers",
            |cx| {
                let fake = small_cover();
                let stored = changes(&fake);
                let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
                checks_of(&view, vcx, Check::SmallCover);
                update(&view, vcx, |v, window, cx| {
                    let mut run = found_covers();
                    run.reviewing = true;
                    v.set_find_covers(run, window, cx);
                });
                click(vcx, Role::Button, "Replace 1 cover");
                (view, vcx, stored)
            },
            "covers: 1",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_waits_for_a_merge() {
    each_ends_with_its_store_one_time(&[(
        "Merge into one book",
        |cx| {
            let fake = Fake::new(numbered_books(2));
            let stored = list_of(&fake.merges, |merge| merge.title.clone());
            let select: Act = |v, cx| {
                v.state.selection.select_all(&[BookId(1), BookId(2)]);
                v.open_merge(cx);
            };
            opened(cx, fake, stored, select, |v, cx| v.merge_now(cx))
        },
        "Book 1 & Book 2",
    )]);
}

#[test]
fn the_end_of_the_app_stores_each_click_on_the_fields_that_count() {
    ryn_test_rules::own_process!();
    const FIELDS: Act = |v, cx| {
        v.toggle_health_field(DetailField::Publisher, cx);
        v.toggle_health_field(DetailField::Isbn, cx);
        v.toggle_health_field(DetailField::Published, cx);
    };
    for quit in [true, false] {
        let mut cx = TestAppContext::single();
        let mut fake = panel();
        fake.health.as_mut().unwrap().fields = vec![DetailField::Cover];
        *fake.on_health_fields.lock().unwrap() = Some(Arc::new(|fields: &[DetailField]| {
            let is_older = !fields.contains(&DetailField::Published);
            if is_older {
                until_the_other_threads_wait();
            }
        }));
        let stored = list_of(&fake.health_fields, |fields| format!("{fields:?}"));
        let (view, vcx, stored) = opened(
            &mut cx,
            fake,
            stored,
            |v, cx| v.go(Screen::Health, cx),
            FIELDS,
        );
        crate::reader_note_end_of_app::end(quit, view, vcx);
        assert_eq!(
            stored(),
            ["[Cover, Publisher]", "[Cover, Isbn, Publisher, Published]"],
            "quit: {quit}"
        );
    }
}

#[test]
fn the_end_of_the_app_runs_a_removal_one_time_whose_toast_ended() {
    each_ends_with_its_store_one_time(&[(
        "Dismiss",
        |cx| {
            let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
            let stored = list_of(&fake.removals, |(call, _)| (*call).to_owned());
            let (view, vcx) = open_with(cx, fake);
            update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
            update(&view, vcx, |v, _, cx| {
                v.state.book.ask_removal();
                cx.notify();
            });
            assert!(tab_to_named(vcx, "Remove book", 6));
            press(vcx, "enter");
            click(vcx, Role::Button, "Dismiss");
            (view, vcx, stored)
        },
        "remove_book",
    )]);
}

#[test]
fn the_end_of_the_app_stores_a_change_of_a_device_or_a_service() {
    const SYNC: Act = |v, cx| v.go(Screen::Sync, cx);
    each_ends_with_its_store_one_time(&[
        (
            "the name of a device",
            |cx| {
                let backend = Devices::new(vec![kobo_with_id()]);
                let stored = list_of(&backend.renamed, |(key, _)| key.clone());
                let (view, vcx) = open_devices(cx, backend);
                update(&view, vcx, |v, window, cx| {
                    v.open_place(Screen::Sync, window, cx);
                });
                update(&view, vcx, |v, window, cx| {
                    v.start_device_rename(window, cx)
                });
                vcx.simulate_input("Bo");
                view.update_in(vcx, |v, window, cx| v.save_device_name(window, cx));
                (view, vcx, stored)
            },
            "kobo:1",
        ),
        (
            "an option of the devices",
            |cx| {
                let mut fake = Fake::new(vec![]);
                fake.libraries = vec![library("home", "Home library")];
                let stored = changes(&fake);
                opened(cx, fake, stored, SYNC, |v, cx| v.toggle_skip_finished(cx))
            },
            "keep finished: false",
        ),
        (
            "a service without its account",
            |cx| {
                let mut fake = Fake::new(vec![]);
                fake.libraries = vec![library("home", "Home library")];
                fake.services = vec![ServiceInfo {
                    id: "goodreads".into(),
                    name: "Goodreads".into(),
                    connected: true,
                    unreadable: false,
                    last_synced: None,
                    developer_key: DeveloperKeyState::Configured,
                }];
                let stored = changes(&fake);
                let (view, vcx, stored) = opened(cx, fake, stored, SYNC, |_, _| {});
                click(vcx, Role::Button, "Disconnect");
                settle(vcx);
                click(vcx, Role::Button, "Disconnect");
                (view, vcx, stored)
            },
            "no goodreads",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_a_change_of_a_setting() {
    fn sizes(fake: &Fake) -> Stored {
        let stored = fake.stored_reader.clone();
        Box::new(move || {
            let stored = stored.lock().unwrap();
            stored
                .iter()
                .map(|all| format!("{:?}", all.font_size))
                .collect()
        })
    }
    each_ends_with_its_store_one_time(&[
        (
            "the appearance",
            |cx| {
                let fake = Fake::new(vec![]);
                let stored = changes(&fake);
                let dark: Act = |v, cx| {
                    let scheme = Scheme::Dark;
                    v.set_appearance(
                        Appearance {
                            scheme,
                            ..Appearance::default()
                        },
                        cx,
                    );
                };
                opened(cx, fake, stored, |_, _| {}, dark)
            },
            "Dark Off",
        ),
        (
            "the text size of the app",
            |cx| {
                let fake = Fake::new(vec![]);
                let stored = changes(&fake);
                let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
                vcx.update(|_, cx| {
                    ryn_ui::a11y::change(cx, |a| a.larger_text = LargerText::Percent150);
                });
                (view, vcx, stored)
            },
            "Light Percent150",
        ),
        (
            "the text size of the reader",
            |cx| {
                let fake = middlemarch();
                let stored = sizes(&fake);
                let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
                in_reader(&view, vcx, |r, cx| {
                    let larger = ReaderSettings {
                        font_size: Some(24.),
                        ..r.model.doc.settings
                    };
                    r.set_settings(larger, cx);
                });
                (view, vcx, stored)
            },
            "Some(24.0)",
        ),
        (
            "easy-to-read books of the first run",
            |cx| {
                let mut fake = Fake::new(vec![]);
                fake.libraries = vec![library("home", "Home library")];
                let stored = fake.stored_reader.clone();
                let stored: Stored = Box::new(move || {
                    let stored = stored.lock().unwrap();
                    stored
                        .iter()
                        .map(|all| format!("{}", all.easy_to_read()))
                        .collect()
                });
                let (view, vcx, stored) = opened(
                    cx,
                    fake,
                    stored,
                    |v, cx| v.open_intro(Intro::first_run(), cx),
                    |_, _| {},
                );
                click(vcx, Role::Switch, "Easy-to-read books");
                (view, vcx, stored)
            },
            "true",
        ),
        (
            "the controls of the 3D library",
            |cx| {
                let fake = library3d::fake();
                let settings = fake.settings_3d.clone();
                let stored = move || {
                    let shown = settings.lock().unwrap().controls_shown;
                    shown.then(|| "shown".to_owned()).into_iter().collect()
                };
                let (view, l3d, vcx) = library3d::enter_in(cx, fake);
                l3d.update(vcx, |l, cx| l.close_card(cx));
                (view, vcx, Box::new(stored))
            },
            "shown",
        ),
        (
            "a font",
            |cx| {
                let fake = middlemarch();
                let stored = changes(&fake);
                let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
                in_reader(&view, vcx, |r, cx| {
                    r.add_font_files(vec!["/fonts/booker.ttf".into()], cx);
                });
                (view, vcx, stored)
            },
            "font /fonts/booker.ttf",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_the_voice_of_a_book() {
    fn choose<'a>(cx: &'a mut TestAppContext, choice: &str) -> Opened<'a> {
        let mut fake = middlemarch();
        let voices = vec![
            natural_voice("natural-heart", "Heart", "American"),
            natural_voice("natural-emma", "Emma", "British"),
        ];
        let english = SpeakLanguage {
            language: "en".into(),
            voice: voices.first().cloned(),
            chosen: false,
            voices,
            offer: None,
        };
        fake.speak_languages = [("en".to_owned(), english)].into();
        *fake.listening.lock().unwrap() = Some(ListenState {
            status: ListenStatus::Playing,
            end: 10,
            narration: true,
            narrated: true,
            ..ListenState::default()
        });
        let stored = list_of(&fake.edits, |(_, edit)| format!("{:?}", edit.voice));
        let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
        in_reader(&view, vcx, |r, cx| r.toggle_listen(cx));
        settle(vcx);
        click_on(vcx, "listen-voice");
        settle(vcx);
        click(vcx, Role::MenuItemRadio, choice);
        (view, vcx, stored)
    }
    each_ends_with_its_store_one_time(&[
        (
            "a voice",
            |cx| choose(cx, "Emma, British, Natural"),
            "Some(Some(\"natural-emma\"))",
        ),
        ("the narration", |cx| choose(cx, "Narration"), "Some(None)"),
    ]);
}

#[test]
fn the_end_of_the_app_stores_the_speed_of_the_listening() {
    each_ends_with_its_store_one_time(&[(
        "the speed",
        |cx| {
            let fake = middlemarch();
            *fake.listening.lock().unwrap() = Some(ListenState {
                status: ListenStatus::Playing,
                end: 10,
                ..ListenState::default()
            });
            let controls = fake.listen_controls.clone();
            let stored = move || {
                let controls = controls.lock().unwrap();
                let speeds = controls.iter().filter_map(|control| match control {
                    ListenControl::Speed(speed) => Some(speed.to_string()),
                    _ => None,
                });
                speeds.collect()
            };
            let (view, vcx) = open_short_with_highlights(cx, fake, Vec::new());
            in_reader(&view, vcx, |r, cx| r.toggle_listen(cx));
            settle(vcx);
            click_on(vcx, "listen-speed");
            settle(vcx);
            click(vcx, Role::MenuItemRadio, "1.5");
            (view, vcx, Box::new(stored))
        },
        "1.5",
    )]);
}

#[test]
fn the_end_of_the_app_stores_a_change_of_an_audiobook() {
    each_ends_with_its_store_one_time(&[
        (
            "the voice of a new audiobook",
            |cx| {
                let mut book = detail(row(1, "Middlemarch", &["George Eliot"]));
                book.narrated = true;
                let fake = Fake::new(vec![book]);
                let stored = list_of(&fake.edits, |(_, edit)| format!("{:?}", edit.voice));
                let (view, vcx) = open_with(cx, fake);
                update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
                let heart = natural_voice("natural-heart", "Heart", "American");
                let none = AudiobookState::None {
                    voice: Some(heart.clone()),
                    voices: vec![heart],
                    automatic: true,
                    kept: Some(12),
                };
                apply_audiobook(&view, vcx, none);
                click(vcx, Role::Button, "Continue");
                (view, vcx, stored)
            },
            "Some(Some(\"natural-heart\"))",
        ),
        (
            "a removed audiobook",
            |cx| {
                let fake = two_books();
                let stored = changes(&fake);
                let (view, vcx) = open_with(cx, fake);
                update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
                let ready = AudiobookState::Ready {
                    bytes: 290_000_000,
                    voice: "Heart".into(),
                    voice_id: "natural-heart".into(),
                    book_voice: None,
                    automatic: false,
                };
                apply_audiobook(&view, vcx, ready);
                click(vcx, Role::Button, "Remove…");
                settle(vcx);
                click(vcx, Role::Button, "Remove audiobook");
                (view, vcx, stored)
            },
            "no audiobook 2",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_an_answer_to_a_question() {
    ryn_test_rules::own_process!();
    // The reader offers no font for a script that the system can show, and macOS has a Japanese font.
    ryn_ui::languages::system_fonts::assume(Script::ALL.map(|script| (script, None)).into());
    each_ends_with_its_store_one_time(&[
        (
            "the script of a book",
            |cx| {
                let fake = middlemarch();
                let chapter = chapter(PROSE, 1, Vec::new());
                let mut book = reader_book("Middlemarch", &chapter, 3);
                book.language = Some("ja".into());
                *fake.script_fonts.lock().unwrap() = vec![ScriptFont {
                    script: Script::Japanese,
                    size: 800_000,
                    ready: false,
                    download: DictionaryState::NotDownloaded,
                    families: Vec::new(),
                    serif_families: Vec::new(),
                    used: None,
                }];
                let stored = changes(&fake);
                let (view, vcx) = open_reader(cx, fake, book, chapter, 1280., 800.);
                click(vcx, Role::Button, "Not now");
                (view, vcx, stored)
            },
            "no offer of ja",
        ),
        (
            "the review of a year",
            |cx| {
                let mut fake = Fake::new(vec![]);
                fake.libraries = vec![library("home", "Home library")];
                *fake.card.lock().unwrap() = Some(season_card(2026, false));
                let stored = list_of(&fake.closed_cards, |(_, year)| year.to_string());
                opened(cx, fake, stored, |_, _| {}, |v, cx| v.close_review_card(cx))
            },
            "2026",
        ),
        (
            "a new version",
            |cx| {
                let fake = middlemarch();
                *fake.updates.lock().unwrap() = vec![notice(UpdateKind::App)];
                let stored = list_of(&fake.dismissed, |(_, version)| version.clone());
                opened(cx, fake, stored, |_, _| {}, |v, cx| v.later_update(cx))
            },
            "0.2.0",
        ),
        (
            "a crash report",
            |cx| {
                let fake = middlemarch();
                let stored = changes(&fake);
                let report: Act = |v, _| {
                    let path = "/crashes/one.txt".into();
                    v.state.crash.apply_report(Some(CrashReport { path }));
                };
                opened(cx, fake, stored, report, |v, cx| v.dismiss_crash_report(cx))
            },
            "no /crashes/one.txt",
        ),
        (
            "the materials of the 3D library",
            |cx| {
                let fake = library3d::fake_without_materials();
                let stored = changes(&fake);
                let (view, _, vcx) = library3d::enter_in(cx, fake);
                click(vcx, Role::Button, "Download");
                (view, vcx, stored)
            },
            "materials nook",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_an_answer_to_another_computer() {
    fn asked(cx: &mut TestAppContext, ask: fn(&mut ConnectedMacs)) -> Opened<'_> {
        let mut fake = middlemarch();
        server_with_request(&mut fake);
        ask(&mut fake.macs.lock().unwrap());
        let (changes, answered) = (fake.stored_changes.clone(), fake.requests_answered.clone());
        let stored = move || {
            let answered = answered.lock().unwrap();
            let pairs = answered
                .iter()
                .map(|(id, allow, _)| format!("{id}: {allow}"));
            pairs.chain(changes.lock().unwrap().clone()).collect()
        };
        let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 1200.);
        vcx.executor().advance_clock(Duration::from_secs(3));
        click(vcx, Role::Button, "Allow");
        (view, vcx, Box::new(stored))
    }
    each_ends_with_its_store_one_time(&[
        (
            "a new computer",
            |cx| asked(cx, |_| {}),
            "macbook-air: true",
        ),
        (
            "more access",
            |cx| {
                asked(cx, |macs| {
                    macs.requests.clear();
                    macs.access_requests = vec![AccessRequest {
                        id: "macbook-air".into(),
                        name: "MacBook Air".into(),
                        current: Level::Reading,
                        level: Level::Admin,
                        at: Timestamp(0),
                    }];
                })
            },
            "access macbook-air: true Admin",
        ),
    ]);
}

#[test]
fn the_end_of_the_app_stores_a_book_that_is_not_available_offline() {
    each_ends_with_its_store_one_time(&[(
        "Available offline",
        |cx| {
            let fake = middlemarch();
            let stored = changes(&fake);
            opened(
                cx,
                fake,
                stored,
                |v, cx| v.select_book(BookId(1), cx),
                |v, cx| v.set_available_offline(false, cx),
            )
        },
        "offline 1: false",
    )]);
}

#[test]
fn the_end_of_the_app_stores_the_new_account_of_a_service() {
    each_ends_with_its_store_one_time(&[(
        "a connected service",
        |cx| {
            let fake = Fake::new(vec![]);
            let stored = changes(&fake);
            let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
            view.update_in(vcx, |v, window, cx| {
                v.state.apply_connect_begun("goodreads".into());
                v.service_action("goodreads".into(), window, cx);
            });
            (view, vcx, stored)
        },
        "connected goodreads",
    )]);
}

#[test]
fn the_end_of_the_app_stores_the_access_to_a_folder() {
    each_ends_with_its_store_one_time(&[(
        "a device",
        |cx| {
            let mut fake = Fake::new(vec![]);
            fake.libraries = vec![library("home", "Home library")];
            fake.devices = vec![DeviceInfo {
                name: "Reader".into(),
                mount_point: "/reader".into(),
                needs_access: true,
                ..Default::default()
            }];
            let stored = changes(&fake);
            let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 800.);
            click(vcx, Role::Button, "Give access…");
            settle(vcx);
            vcx.simulate_paths_answer(Ok(Some(vec!["/reader".into()])));
            vcx.executor().tick();
            (view, vcx, stored)
        },
        "folder /reader: ReadWrite",
    )]);
}
