use ryn_api::health::{BookMerge, FieldPick, FixChange};
use ryn_api::*;

use crate::book::state::{BookTarget, UndoDelete};
use crate::failure::{Failures, Place, Step, Try};
use crate::many::SelectionTarget;
use crate::open_stores::{OpenStore, OpenStores};
use crate::settings::notices::SettingsNotices;

struct Refuses(ApiError);

impl Refuses {
    fn refuse<T>(&self) -> ApiResult<T> {
        Err(self.0.clone())
    }
}

impl PartialBackend for Refuses {
    fn add_speak_language(&self, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn remove_voice_pack(&self, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn remove_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.refuse()
    }
    fn audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<AudiobookState> {
        self.refuse()
    }
    fn highlight_to_delete(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &Annotation,
    ) -> ApiResult<Option<Annotation>> {
        self.refuse()
    }
    fn restore_highlight(&self, _: &LibraryId, _: BookId, _: &Annotation) -> ApiResult<()> {
        self.refuse()
    }
    fn remove_words(&self, _: &[String]) -> ApiResult<()> {
        self.refuse()
    }
    fn save_smart_shelf(
        &self,
        _: &LibraryId,
        _: Option<&str>,
        _: &str,
        _: &SmartRules,
    ) -> ApiResult<SmartShelf> {
        self.refuse()
    }
    fn remove_smart_shelf(&self, _: &LibraryId, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn rename_shelf(&self, _: &LibraryId, _: &str, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn remove_shelf(&self, _: &LibraryId, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn set_books_status(
        &self,
        _: &LibraryId,
        _: &[BookId],
        _: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.refuse()
    }
    fn set_books_shelf(&self, _: &LibraryId, _: &[BookId], _: &str, _: bool) -> ApiResult<()> {
        self.refuse()
    }
    fn rename_device(&self, _: &str, _: Option<&str>) -> ApiResult<()> {
        self.refuse()
    }
    fn set_device_options(&self, _: DeviceOptions) -> ApiResult<()> {
        self.refuse()
    }
    fn edit_details(&self, _: &LibraryId, _: BookId, _: &BookEdit) -> ApiResult<EditReport> {
        self.refuse()
    }
    fn edit_books(&self, _: &LibraryId, _: &[BookId], _: &BooksEdit) -> ApiResult<BooksEditReport> {
        self.refuse()
    }
    fn apply_fix(&self, _: &LibraryId, _: &[FixChange]) -> ApiResult<()> {
        self.refuse()
    }
    fn apply_found_details(&self, _: JobId, _: &[FieldPick]) -> ApiResult<AppliedFound> {
        self.refuse()
    }
    fn apply_found_covers(&self, _: JobId, _: &[BookId]) -> ApiResult<AppliedFound> {
        self.refuse()
    }
    fn merge_duplicates(&self, _: &LibraryId, _: &BookMerge) -> ApiResult<()> {
        self.refuse()
    }
    fn undo_not_duplicates(&self, _: &LibraryId, _: &[BookId]) -> ApiResult<()> {
        self.refuse()
    }
    fn remove_book(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.refuse()
    }
    fn remove_books(&self, _: &LibraryId, _: &[BookId]) -> ApiResult<()> {
        self.refuse()
    }
    fn set_available_offline(&self, _: &LibraryId, _: BookId, _: bool) -> ApiResult<()> {
        self.refuse()
    }
    fn create_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.refuse()
    }
    fn stop_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.refuse()
    }
    fn download_voice_pack(&self, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn stop_voice_pack_download(&self, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn disconnect_service(&self, _: &str) -> ApiResult<()> {
        self.refuse()
    }
    fn eject_device(&self, _: &std::path::Path) -> ApiResult<()> {
        self.refuse()
    }
    fn set_language(&self, _: Option<&str>) -> ApiResult<()> {
        Ok(())
    }
    fn download_script_font(&self, _: Script) -> ApiResult<()> {
        self.refuse()
    }
}

fn full() -> Refuses {
    Refuses(ApiError::other(FULL))
}

fn complete() -> Refuses {
    Refuses(ApiError::other(COMPLETE).marked(ErrorMark::SaysWhatFailed))
}

fn said<T: Send + 'static>(
    library: Refuses,
    begin: impl FnOnce(&OpenStores, LibraryId) -> OpenStore<ApiResult<T>>,
) -> String {
    let store = begin(&OpenStores::default(), LibraryId("home".into()));
    let reply = store.run(&library).expect("the store runs");
    reply.err().expect("the library refuses").message
}

const BOOK: BookId = BookId(1);

fn target(library: LibraryId) -> BookTarget {
    BookTarget {
        library,
        book: BOOK,
    }
}

fn undo(library: LibraryId) -> UndoDelete {
    UndoDelete {
        target: target(library),
        annotation: crate::notebook::tests::highlight("h1", HighlightColor::Yellow),
    }
}

fn books(library: LibraryId) -> SelectionTarget {
    SelectionTarget {
        library,
        books: vec![BOOK],
    }
}

const FULL: &str = "The disk is full.";
const COMPLETE: &str = "The voices were not removed. Try again.";

fn assert_says(message: &str, not_done: &str) {
    assert_eq!(message, format!("{not_done} {FULL}"));
}

#[test]
fn a_refused_language_of_speak_says_that_it_was_not_added() {
    let message = said(full(), |s, _| {
        crate::listen::actions::begin_add_language(s, "ja".into())
    });
    assert_says(&message, "The language was not added.");
}

#[test]
fn a_refused_undo_of_a_deleted_highlight_says_that_it_was_not_restored() {
    use crate::book::actions::begin_undo_delete;
    let message = said(full(), |s, l| begin_undo_delete(s, undo(l)));
    assert_says(&message, "The highlight was not restored.");
}

#[test]
fn a_refused_change_of_a_highlight_a_word_or_an_audiobook_says_what_was_not_done() {
    use crate::listen::actions::{begin_remove_audiobook, begin_voice_of_audiobook};
    let deleted = said(full(), |s, l| {
        crate::book::actions::begin_delete_shown(s, undo(l))
    });
    assert_says(&deleted, "The highlight was not deleted.");
    let word = said(full(), |s, _| {
        crate::notebook::actions::begin_remove_words(s, vec!["ship".into()])
    });
    assert_says(&word, "The word was not removed.");
    let voice = said(full(), |s, l| {
        begin_voice_of_audiobook(s, l, BOOK, "natural-heart".into())
    });
    assert_says(&voice, "The setting was not saved.");
    let audiobook = said(full(), |s, l| begin_remove_audiobook(s, l, BOOK));
    assert_says(&audiobook, "The audiobook was not removed.");
}

#[test]
fn a_refused_change_of_a_shelf_or_of_the_ticked_books_says_what_was_not_done() {
    use crate::many::actions::{begin_selection_shelf, begin_selection_status};
    use crate::smart::{self, actions as shelves};
    let (shelf, sheet) = ("Boats".to_owned(), 1);
    let saved = said(full(), |s, library| {
        let request = smart::SmartSaveRequest {
            library,
            id: None,
            name: shelf.clone(),
            rules: SmartRules::default(),
            sheet,
        };
        shelves::begin_save_smart_shelf(s, request)
    });
    assert_says(&saved, "The shelf was not saved.");
    let renamed = said(full(), |s, library| {
        let request = smart::ShelfRenameRequest {
            library,
            shelf: shelf.clone(),
            name: "Ships".into(),
            sheet,
        };
        shelves::begin_rename_shelf(s, request)
    });
    assert_says(&renamed, "The shelf was not saved.");
    let smart_deleted = said(full(), |s, library| {
        let id = "s1".into();
        shelves::begin_delete_smart_shelf(s, smart::SmartDeleteRequest { library, id, sheet })
    });
    assert_says(&smart_deleted, "The shelf was not deleted.");
    let deleted = said(full(), |s, library| {
        let shelf = shelf.clone();
        shelves::begin_delete_shelf(
            s,
            smart::ShelfDeleteRequest {
                library,
                shelf,
                sheet,
            },
        )
    });
    assert_says(&deleted, "The shelf was not deleted.");
    let status = said(full(), |s, l| begin_selection_status(s, books(l), None));
    assert_says(&status, "The status of the books was not saved.");
    for (on, not_done) in [
        (true, "The books were not added to Boats."),
        (false, "The books were not removed from Boats."),
    ] {
        let message = said(full(), |s, l| {
            begin_selection_shelf(s, books(l), shelf.clone(), on)
        });
        assert_says(&message, not_done);
    }
}

#[test]
fn a_refused_change_of_a_device_says_what_was_not_done() {
    use crate::sync::actions::{begin_device_option, begin_rename_device};
    use crate::sync::state::{DeviceOptionsRequest, DeviceRename};
    let name = said(full(), |s, _| {
        let request = DeviceRename {
            key: "kobo".into(),
            name: "Clara".into(),
            old_name: "Kobo".into(),
            old_custom_name: None,
        };
        begin_rename_device(s, request)
    });
    assert_says(&name, "The name of the device was not saved.");
    let option = said(full(), |s, _| {
        let options = DeviceOptions::default();
        let orders = crate::sync::option_orders::DeviceOptionOrders::default();
        begin_device_option(s, &orders, DeviceOptionsRequest { key: None, options })
    });
    assert_says(&option, "The setting was not saved.");
}

#[test]
fn a_refused_change_of_details_or_covers_says_what_was_not_done() {
    use crate::health::{actions as health, fetch::SaveDetailsRequest};
    let request = crate::edit::SaveRequest {
        library: LibraryId("home".into()),
        book: BOOK,
        changes: BookEdit::default(),
        fields: Vec::new(),
        default_number: None,
    };
    let edited = crate::edit::actions::save_edit_now(&full(), &request);
    assert_says(&edited.unwrap_err().message, "The details were not saved.");
    let request = crate::many::SaveManyRequest {
        library: LibraryId("home".into()),
        books: vec![BOOK],
        edit: BooksEdit::default(),
    };
    let many = crate::many::actions::save_many_now(&full(), &request);
    assert_says(&many.unwrap_err().message, "The details were not saved.");
    let fixed = said(full(), |s, library| {
        let changes = Vec::new();
        let target = ryn_api::health::FixRequest::Case { book: None };
        let request = crate::health::ApplyFixRequest {
            library,
            target,
            changes,
        };
        health::begin_fix(s, request)
    });
    assert_says(&fixed, "The details were not saved.");
    let job = JobId(1);
    let found = said(full(), |s, l| {
        let picks = Vec::new();
        health::begin_save_details(s, &l, SaveDetailsRequest { job, picks })
    });
    assert_says(&found, "The details were not saved.");
    let covers = said(full(), |s, l| {
        let request = crate::covers::ApplyCoversRequest {
            job,
            books: vec![BOOK],
        };
        crate::covers::actions::begin_replace_covers(s, &l, request)
    });
    assert_says(&covers, "The covers were not replaced.");
    let merged = said(full(), |s, library| {
        let merge = BookMerge {
            keep: BOOK,
            others: vec![BookId(2)],
            files: Vec::new(),
            progress: None,
        };
        let title = "Middlemarch".into();
        health::begin_merge(
            s,
            crate::health::DuplicateMergeRequest {
                library,
                merge,
                title,
            },
        )
    });
    assert_says(&merged, "The books were not combined.");
}

#[test]
fn a_message_that_says_what_was_not_done_shows_alone() {
    use crate::listen::actions::{begin_remove_audiobook, begin_remove_pack};
    let messages = [
        said(complete(), |s, _| begin_remove_pack(s, "natural".into())),
        said(complete(), |s, l| begin_remove_audiobook(s, l, BOOK)),
        said(complete(), |s, l| {
            crate::book::actions::begin_undo_delete(s, undo(l))
        }),
    ];
    assert_eq!(messages, [COMPLETE; 3]);
}

#[test]
fn a_step_of_a_book_or_a_device_that_fails_says_what_was_not_done() {
    use crate::{book, health, languages, listen, many, sync};
    let library = LibraryId("home".into());
    let of_book = target(library.clone());
    let offline = |on| book::actions::set_available_offline(&full(), &of_book, on).unwrap_err();
    let marks = said(full(), |s, library| {
        let books = vec![BOOK];
        health::actions::begin_undo_not_duplicates(
            s,
            health::NotDuplicatesRequest { library, books },
        )
    });
    assert_says(
        &marks,
        "Readwyn could not save whether these books are duplicates.",
    );
    let language = languages::ChooseRequest {
        language: Some("ta".into()),
        download: Some(Script::Tamil),
    };
    let not_made = listen::actions::create_audiobook_in(&full(), &library, BOOK, None);
    let not_stopped = listen::actions::stop_audiobook(&full(), &library, BOOK);
    let pack = listen::actions::begin_download_pack(&OpenStores::default(), "natural".into());
    let not_downloaded = pack.store(&full());
    for (error, not_done) in [
        (
            book::actions::remove_book(&full(), &of_book).unwrap_err(),
            "The book was not removed.",
        ),
        (
            many::actions::remove_selection(&full(), &books(library)).unwrap_err(),
            "The books were not removed.",
        ),
        (offline(true), "The book was not made available offline."),
        (
            offline(false),
            "The offline copy of the book was not removed.",
        ),
        (not_made.unwrap_err(), "The audiobook was not made."),
        (not_stopped.unwrap_err(), "The audiobook was not stopped."),
        (not_downloaded.unwrap_err(), "The download did not start."),
        (
            listen::actions::stop_pack(&full(), "natural", None).unwrap_err(),
            "The download was not stopped.",
        ),
        (
            sync::actions::disconnect_service(&full(), "goodreads").unwrap_err(),
            "The service was not disconnected.",
        ),
        (
            sync::actions::eject_now(&full(), "/device".as_ref()).unwrap_err(),
            "The device was not ejected.",
        ),
        (
            languages::actions::choose(&full(), &language)
                .expect("the language is stored")
                .unwrap_err(),
            "The font of the language was not downloaded.",
        ),
    ] {
        assert_says(&error.message, not_done);
        let mut state = crate::state::ViewState::default();
        state.finish_call::<()>(
            None::<&str>,
            |why| format!("The list did not load. {why}"),
            Err(error),
        );
        assert_says(&state.notices.message.unwrap_or_default(), not_done);
    }
}

#[test]
fn a_call_that_fails_shows_the_sentence_of_its_caller_before_the_reason() {
    let mut state = crate::state::ViewState::default();
    let not_merged = |why: &str| ryn_text::text!("omnibus-not-merged", reason = why);
    state.finish_call::<()>(None::<&str>, not_merged, Err(ApiError::other(FULL)));
    let shown = state.notices.message.take().unwrap_or_default();
    assert_says(&shown, "The books were not merged.");

    let complete = ApiError::other(COMPLETE).marked(ErrorMark::SaysWhatFailed);
    state.finish_call::<()>(None::<&str>, not_merged, Err(complete));
    assert_eq!(state.notices.message.as_deref(), Some(COMPLETE));
}

/// The backend whose steps succeed until the call `fails`: the calls after it do not come.
struct FailsAt(&'static str);

impl FailsAt {
    fn step<T: Default>(&self, call: &str) -> ApiResult<T> {
        if call == self.0 {
            return Err(ApiError::other(FULL));
        }
        Ok(T::default())
    }
}

impl PartialBackend for FailsAt {
    fn create_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.step("create")
    }
    fn stop_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.step("stop")
    }
    fn remove_audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.step("remove")
    }
    fn audiobook(&self, _: &LibraryId, _: BookId) -> ApiResult<AudiobookState> {
        Err(ApiError::other(FULL))
    }
    fn listen_control(&self, _: ryn_api::ListenTurn, control: &ListenControl) -> ApiResult<()> {
        self.step(match control {
            ListenControl::Resume => "resume",
            _ => "control",
        })
    }
    fn listen_state(&self) -> ApiResult<ListenState> {
        Err(ApiError::other(FULL))
    }
    fn remember_folder(&self, _: &std::path::Path, _: FolderUse) -> ApiResult<()> {
        self.step("remember")
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Err(ApiError::other(FULL))
    }
    fn control_book_queue(&self, _: &BookQueueControl) -> ApiResult<()> {
        self.step("queue")
    }
    fn book_queue(&self) -> ApiResult<BookQueue> {
        Err(ApiError::other(FULL))
    }
}

/// What the window shows if the caller has the sentence of the whole step.
fn shown<T>(result: ApiResult<T>) -> String {
    let mut state = crate::state::ViewState::default();
    let of_the_caller = |why: &str| format!("The step was not done. {why}");
    state.finish_call(None::<&str>, of_the_caller, result);
    state.notices.message.expect("the step fails")
}

#[test]
fn a_step_on_an_audiobook_that_is_done_does_not_say_that_it_was_not_done() {
    use crate::listen::actions::{begin_remove_audiobook, create_audiobook_in, stop_audiobook};
    let library = LibraryId("home".into());
    let read = "Readwyn could not check the audiobook.";
    let remove = |backend: FailsAt| {
        let store = begin_remove_audiobook(&OpenStores::default(), library.clone(), BOOK);
        shown(store.run(&backend).expect("the store runs"))
    };
    let create = |backend| shown(create_audiobook_in(&backend, &library, BOOK, None));
    let stop = |backend| shown(stop_audiobook(&backend, &library, BOOK));
    assert_says(&create(FailsAt("read")), read);
    assert_says(&stop(FailsAt("read")), read);
    assert_says(&remove(FailsAt("read")), read);
    assert_says(&create(FailsAt("create")), "The audiobook was not made.");
    assert_says(&stop(FailsAt("stop")), "The audiobook was not stopped.");
    assert_says(&remove(FailsAt("remove")), "The audiobook was not removed.");
}

#[test]
fn a_step_of_listen_says_only_what_was_not_done() {
    use crate::listen::actions::{control, listen_from};
    let turn = ryn_api::ListenTurn::begin();
    let not_followed = "The page did not follow the voice.";
    let seek = |fails, paused| {
        let place = ReadingPosition::default();
        shown(listen_from(&FailsAt(fails), turn, place, paused))
    };
    assert_says(
        &shown(control(&FailsAt("read"), turn, &ListenControl::Pause)),
        not_followed,
    );
    assert_says(&seek("read", false), not_followed);
    assert_says(&seek("resume", true), "Listening did not start.");
    assert_says(&seek("control", true), "The step was not done.");
}

#[test]
fn a_stored_access_or_a_changed_download_does_not_say_that_it_was_not_done() {
    use crate::book_sources::actions::{QueueRequest, send_queue};
    let access = |fails| {
        let folder = "/device".as_ref();
        shown(crate::sync::actions::choose_device_access(
            &FailsAt(fails),
            folder,
            folder,
        ))
    };
    assert_says(&access("read"), "The state of the device did not load.");
    assert_says(&access("remember"), "The step was not done.");
    let queue = |fails| {
        let request = QueueRequest::Control(BookQueueControl::EndShown);
        shown(send_queue(&FailsAt(fails), &request))
    };
    assert_says(&queue("read"), "Readwyn could not check the downloads.");
    assert_says(&queue("queue"), "The downloads were not changed.");
}

fn failures(texts: &[&str]) -> Failures {
    let mut failures = Failures::default();
    for text in texts {
        failures.add((*text).to_owned());
    }
    failures
}

#[test]
fn each_failure_shows_one_time_and_many_show_as_a_number() {
    let cases: [(&[&str], Option<&str>); 7] = [
        (&[], None),
        (&["A.", "B."], Some("A. B.")),
        (&["A.", "B.", "A."], Some("A. B.")),
        (
            &["Children of Dune failed.", "Dune failed."],
            Some("Children of Dune failed. Dune failed."),
        ),
        (
            &["Dune failed.", "Children of Dune failed."],
            Some("Dune failed. Children of Dune failed."),
        ),
        (
            &["A.", "B.", "C.", "D."],
            Some("A. B. C. And 1 more problem."),
        ),
        (
            &["A.", "B.", "C.", "D.", "E.", "D."],
            Some("A. B. C. And 2 more problems."),
        ),
    ];
    for (texts, shown) in cases {
        assert_eq!(failures(texts).text().as_deref(), shown, "{texts:?}");
    }
}

#[test]
fn two_steps_that_fail_with_equal_words_show_one_time_and_end_one_by_one() {
    let (first, second) = (
        Step::of("Copying", Place::App, 1),
        Step::of("Copying", Place::App, 2),
    );
    let full = "The book was not copied. The device is full.";
    let mut failures = Failures::default();
    for step in [&first, &second] {
        failures.add_of(full.to_owned(), Some(step.clone()));
    }
    assert_eq!(failures.text().as_deref(), Some(full));
    failures.try_again(&first);
    failures.next_comes();
    assert_eq!(failures.text().as_deref(), Some(full));
    failures.try_again(&second);
    failures.next_comes();
    assert_eq!(failures.text(), None);

    for step in [first, second] {
        failures.add_of(full.to_owned(), Some(step));
    }
    failures.dismiss_shown();
    assert!(failures.is_empty());
}

#[test]
fn the_failure_with_an_undo_is_among_the_named_ones() {
    for (before, shown, after) in [
        (vec![], "Undo.", None),
        (vec!["A.", "B."], "A. B. Undo.", None),
        (
            vec!["A.", "B.", "C."],
            "A. B. Undo. And 1 more problem.",
            Some("C."),
        ),
        (
            vec!["A.", "B.", "C.", "D."],
            "A. B. Undo. And 2 more problems.",
            Some("C. D."),
        ),
    ] {
        let mut failures = failures(&before);
        failures.add_with_undo("Undo.".to_owned(), None);
        assert_eq!(failures.text().as_deref(), Some(shown));
        failures.dismiss_shown();
        assert_eq!(failures.text().as_deref(), after, "{before:?}");
    }
}

#[test]
fn steps_with_one_target_are_equal_with_different_busy_lines() {
    let copy = |line: &str, book: u32| Step::quiet("copy", Place::App, book).with_line(line);
    assert_eq!(copy("Copying…", 1), copy("Syncing…", 1));
    assert_ne!(copy("Copying…", 1), copy("Copying…", 2));
    assert_ne!(
        Step::only("copy", Place::App),
        Step::only("switch", Place::App)
    );
}

fn another_computer(address: &str) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: address.into(),
        },
        state: LinkState::Connected,
        ..Connection::this_mac("Study")
    }
}

#[test]
fn an_equal_change_at_another_place_is_another_change() {
    let here = Connection::this_mac("Study");
    let (study, office) = (
        another_computer("study:7313"),
        another_computer("office:7313"),
    );
    let (home, work) = (LibraryId("home".into()), LibraryId("work".into()));
    let places = [
        Place::App,
        Place::computer(&here),
        Place::computer(&study),
        Place::computer(&office),
        Place::library(&here, &home),
        Place::library(&here, &work),
        Place::library(&study, &home),
        Place::library(&office, &home),
    ];
    let size = |place: &Place, size: &str| {
        let fields = |size: &str| [(".size".to_owned(), size.to_owned())].into();
        Try::of_fields("look", place.clone(), &fields("1"), fields(size))
    };
    for (at, place) in places.iter().enumerate() {
        for (other, second) in places.iter().enumerate() {
            let step = |place: &Place| Step::quiet("rating", place.clone(), 1);
            assert_eq!(step(place) == step(second), at == other);
            let notices = SettingsNotices::default();
            notices.begin(size(place, "2")).refused("Not saved.");
            notices.begin(size(second, "3")).saved();
            let message = notices.message();
            assert_eq!(message.is_none(), at == other, "{place:?} {second:?}");
        }
    }
}
