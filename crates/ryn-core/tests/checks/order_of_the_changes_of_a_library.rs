#[path = "../support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice, BookMerge, Check, DetailField, FixChange, FixRequest};
use ryn_api::*;
use ryn_fixtures::books::{self, BookSpec};
use ryn_view::book::BookChange;
use ryn_view::book::actions::{
    begin_delete_shown, begin_highlight_edit, begin_undo_delete, remove_book, send_field_change,
};
use ryn_view::book::state::{BookTarget, NoteEdit, UndoDelete};
use ryn_view::health::actions::{
    begin_fix, begin_ignore_finding, begin_merge, begin_not_duplicates, begin_undo_not_duplicates,
};
use ryn_view::health::{ApplyFixRequest, DuplicateMergeRequest, NotDuplicatesRequest};
use ryn_view::listen::actions::begin_voice_of_book;
use ryn_view::many::actions::begin_selection_shelf;
use ryn_view::many::state::SelectionTarget;
use ryn_view::notebook::actions::begin_remove_words;
use ryn_view::open_stores::{OpenStore, OpenStores, Touched};
use ryn_view::reader::lookup::{SavedWordRequest, begin_toggle_saved_word};
use ryn_view::reader::place::{BookClose, CloseRequest};
use ryn_view::reader::source::Source;
use ryn_view::smart::actions::{
    begin_delete_shelf, begin_delete_smart_shelf, begin_rename_shelf, begin_save_smart_shelf,
};
use ryn_view::smart::{
    ShelfDeleteRequest, ShelfRenameRequest, SmartDeleteRequest, SmartSaveRequest,
};
use ryn_view::state::ViewState;
use ryn_view::store_order::StoreOrder;
use ryn_view::sync::actions::begin_device_option;
use ryn_view::sync::state::DeviceOptionsRequest;
use support::Env;

const KOBO: &str = "kobo:1";

type Run = Box<dyn Fn(&dyn Backend)>;
type Begin = fn(&Setup, &OpenStores) -> Run;

fn run<T: Send + 'static>(store: OpenStore<ApiResult<T>>) -> Run {
    Box::new(move |backend| {
        let _ = store.run(backend);
    })
}

struct Setup {
    library: LibraryId,
    /// The first two are copies of one book.
    books: [BookId; 3],
    chapter: String,
    highlights: [Annotation; 2],
    /// It is not in the book now.
    deleted: Annotation,
    bookmark: String,
    smart: String,
    fix: Vec<FixChange>,
}

impl Setup {
    fn new(core: &dyn Backend, files: &[PathBuf]) -> Setup {
        let library = core.create_library("Home").unwrap().id;
        let books = [0, 1, 2].map(|at| add(core, &library, &files[at]));
        let [first, second, third] = books;
        let highlight = |book, start| {
            let new = NewHighlight {
                chapter: 0,
                start,
                end: start + 12,
                color: HighlightColor::Yellow,
                note: None,
            };
            core.create_highlight(&library, book, &new).unwrap()
        };
        let highlights = [highlight(first, 0), highlight(first, 40)];
        let deleted = highlight(first, 80);
        core.delete_highlight(&library, first, &deleted.id).unwrap();
        highlight(second, 120);
        let chapter = core.open_reader(&library, first).unwrap().chapters[0].clone();
        core.close_reader(&library, first).unwrap();
        let place = |offset| ReadingPosition {
            chapter: chapter.clone(),
            offset,
        };
        let bookmark = core.add_bookmark(&library, first, &place(0)).unwrap().id;
        core.set_shelf(&library, first, "Sea", true).unwrap();
        core.set_shelf(&library, third, "Sea", true).unwrap();
        core.set_shelf(&library, second, "Kept", true).unwrap();
        core.set_rating(&library, second, Some(8)).unwrap();
        core.save_word("quay", &library, first).unwrap();
        let smart = core.save_smart_shelf(&library, None, "At sea", &on_shelf("Sea"));
        let case = FixRequest::Case { book: None };
        let fix = core.preview_fix(&library, &case).unwrap().changes;
        assert!(fix.iter().any(|change| change.book == third), "{fix:?}");
        Setup {
            chapter,
            highlights,
            deleted,
            bookmark,
            smart: smart.unwrap().id,
            fix,
            library,
            books,
        }
    }

    fn target(&self) -> BookTarget {
        BookTarget {
            library: self.library.clone(),
            book: self.books[0],
        }
    }

    fn colour(&self, stores: &OpenStores, of: usize, colour: HighlightColor) -> Run {
        let edit = NoteEdit {
            id: self.highlights[of].id.clone(),
            change: HighlightChange::color(colour),
        };
        run(begin_highlight_edit(stores, self.target(), edit))
    }

    fn undo(&self, annotation: &Annotation) -> UndoDelete {
        UndoDelete {
            target: self.target(),
            annotation: annotation.clone(),
        }
    }

    fn field(&self, stores: &OpenStores, change: BookChange) -> Run {
        let mut state = ViewState::default();
        state.library.current = Some(self.library.clone());
        state.book.selected = Some(self.books[0]);
        let request = state.begin_field_change(stores, change).unwrap();
        Box::new(move |backend| {
            let _ = send_field_change(backend, &request);
        })
    }

    fn in_reader(
        &self,
        stores: &OpenStores,
        work: impl FnOnce(&dyn Backend, &LibraryId, BookId) -> ApiResult<()> + Send + 'static,
    ) -> Run {
        let (library, book) = (self.library.clone(), self.books[0]);
        let touched = Touched::mark_in_reader(&library, book);
        run(stores.begin_in_turn(touched, move |backend| work(backend, &library, book)))
    }

    fn smart(&self, stores: &OpenStores, id: Option<&str>, name: &str, shelf: &str) -> Run {
        let request = SmartSaveRequest {
            library: self.library.clone(),
            id: id.map(str::to_owned),
            name: name.into(),
            rules: on_shelf(shelf),
            sheet: 0,
        };
        run(begin_save_smart_shelf(stores, request))
    }

    fn word(&self, stores: &OpenStores, term: &str, saved: bool) -> Run {
        let request = SavedWordRequest {
            term: term.into(),
            saved,
            library: self.library.clone(),
            book: self.books[0],
        };
        run(begin_toggle_saved_word(stores, request))
    }

    fn copies(&self) -> NotDuplicatesRequest {
        NotDuplicatesRequest {
            library: self.library.clone(),
            books: self.books[..2].to_vec(),
        }
    }

    fn finding(&self, stores: &OpenStores, book: usize, ignored: bool) -> Run {
        let (library, book) = (self.library.clone(), self.books[book]);
        run(begin_ignore_finding(
            stores,
            library,
            book,
            Check::MissingDetails,
            ignored,
        ))
    }
}

fn add(core: &dyn Backend, library: &LibraryId, path: &PathBuf) -> BookId {
    let added = core.add_books(library, std::slice::from_ref(path)).unwrap();
    if let [book] = added.added[..] {
        return book;
    }
    let choice = AddChoice {
        path: path.clone(),
        action: AddAction::NewBook,
    };
    core.add_reviewed(library, &[choice]).unwrap().added[0]
}

fn on_shelf(name: &str) -> SmartRules {
    SmartRules {
        matching: SmartMatch::default(),
        rules: vec![SmartRule {
            field: SmartField::Shelf,
            condition: SmartCondition::Is,
            value: name.into(),
        }],
    }
}

const CHANGES: &[(&str, Begin)] = &[
    ("colour of highlight 1", |s, o| {
        s.colour(o, 0, HighlightColor::Pink)
    }),
    ("colour of highlight 2", |s, o| {
        s.colour(o, 1, HighlightColor::Blue)
    }),
    ("delete of highlight 1", |s, o| {
        run(begin_delete_shown(o, s.undo(&s.highlights[0])))
    }),
    ("undo of a delete", |s, o| {
        run(begin_undo_delete(o, s.undo(&s.deleted)))
    }),
    ("reader: new highlight", |s, o| {
        s.in_reader(o, |backend, library, book| {
            let new = NewHighlight {
                chapter: 0,
                start: 200,
                end: 220,
                color: HighlightColor::Green,
                note: None,
            };
            backend.create_highlight(library, book, &new).map(drop)
        })
    }),
    ("reader: delete of highlight 1", |s, o| {
        let id = s.highlights[0].id.clone();
        s.in_reader(o, move |backend, library, book| {
            backend.delete_highlight(library, book, &id)
        })
    }),
    ("reader: new bookmark", |s, o| {
        let chapter = s.chapter.clone();
        s.in_reader(o, move |backend, library, book| {
            let place = ReadingPosition {
                chapter,
                offset: 60,
            };
            backend.add_bookmark(library, book, &place).map(drop)
        })
    }),
    ("reader: removed bookmark", |s, o| {
        let id = s.bookmark.clone();
        s.in_reader(o, move |backend, library, book| {
            backend.remove_bookmark(library, book, &id)
        })
    }),
    ("reader: saved word", |s, o| s.word(o, "Lamp", false)),
    ("reader: removed word", |s, o| s.word(o, "Quay", true)),
    ("removed group of words", |_, o| {
        run(begin_remove_words(o, vec!["quay".into(), "lamp".into()]))
    }),
    ("new smart shelf", |s, o| {
        s.smart(o, None, "Harbour", "Harbour")
    }),
    ("changed smart shelf", |s, o| {
        s.smart(o, Some(&s.smart), "At home", "Kept")
    }),
    ("deleted smart shelf", |s, o| {
        let request = SmartDeleteRequest {
            library: s.library.clone(),
            id: s.smart.clone(),
            sheet: 0,
        };
        run(begin_delete_smart_shelf(o, request))
    }),
    ("renamed shelf", |s, o| {
        let request = ShelfRenameRequest {
            library: s.library.clone(),
            shelf: "Sea".into(),
            name: "Harbour".into(),
            sheet: 0,
        };
        run(begin_rename_shelf(o, request))
    }),
    ("deleted shelf", |s, o| {
        let request = ShelfDeleteRequest {
            library: s.library.clone(),
            shelf: "Sea".into(),
            sheet: 0,
        };
        run(begin_delete_shelf(o, request))
    }),
    ("not duplicates", |s, o| {
        run(begin_not_duplicates(o, s.copies()))
    }),
    ("undo of not duplicates", |s, o| {
        run(begin_undo_not_duplicates(o, s.copies()))
    }),
    ("ignored finding of book 1", |s, o| s.finding(o, 0, true)),
    ("shown finding of book 1", |s, o| s.finding(o, 0, false)),
    ("ignored finding of book 3", |s, o| s.finding(o, 2, true)),
    ("merged copies", |s, o| {
        let request = DuplicateMergeRequest {
            library: s.library.clone(),
            merge: BookMerge {
                keep: s.books[0],
                others: vec![s.books[1]],
                files: vec![(Format::Epub, s.books[0])],
            },
            title: String::new(),
        };
        run(begin_merge(o, request))
    }),
    ("fixed titles", |s, o| {
        let request = ApplyFixRequest {
            library: s.library.clone(),
            changes: s.fix.clone(),
        };
        run(begin_fix(o, request))
    }),
    ("voice of book 1", |s, o| {
        let voice = Some("kokoro:af_heart".to_owned());
        run(begin_voice_of_book(o, s.library.clone(), s.books[0], voice))
    }),
    ("removed book 1", |s, o| {
        let target = s.target();
        let touched = Touched::whole_books(&target.library, [target.book]);
        run(o.begin_change(touched, move |backend| remove_book(backend, &target)))
    }),
    ("options of the Kobo", |_, o| {
        let request = DeviceOptionsRequest {
            key: Some(KOBO.into()),
            options: DeviceOptions {
                merge: false,
                ..DeviceOptions::default()
            },
        };
        run(begin_device_option(o, request))
    }),
    ("options of each device", |_, o| {
        let request = DeviceOptionsRequest {
            key: None,
            options: DeviceOptions {
                skip_finished_when_reopened: true,
                ..DeviceOptions::default()
            },
        };
        run(begin_device_option(o, request))
    }),
    ("fields of Library health", |_, o| {
        let mut state = ViewState::default();
        state.library.current = Some(LibraryId("any".into()));
        state.health.health = Some(health::LibraryHealth::default());
        let request = state.toggle_health_field(o, DetailField::Cover).unwrap();
        Box::new(move |backend| {
            let _ = ryn_view::health::actions::save_health_fields(backend, &request);
        })
    }),
    ("rating", |s, o| s.field(o, BookChange::Rating(Some(4)))),
    ("status", |s, o| {
        s.field(o, BookChange::Status(Some(ReadingStatus::Read)))
    }),
    ("progress", |s, o| s.field(o, BookChange::Progress(40.0))),
    ("spoilers", |s, o| s.field(o, BookChange::Spoilers(true))),
    ("shelf of book 1", |s, o| {
        let name = "Harbour".into();
        s.field(o, BookChange::Shelf { name, on: true })
    }),
    ("shelf of two books", |s, o| {
        let target = SelectionTarget {
            library: s.library.clone(),
            books: s.books[1..].to_vec(),
        };
        run(begin_selection_shelf(o, target, "Harbour".into(), true))
    }),
    ("place", |s, o| {
        let close = BookClose {
            note: None,
            save: None,
            close: CloseRequest {
                source: Source::Library(s.library.clone()),
                book: s.books[0],
                adding: false,
                spent: None,
                position: Some(ReadingPosition {
                    chapter: s.chapter.clone(),
                    offset: 60,
                }),
            },
            turn: StoreOrder::default().next(),
        };
        run(close.begin(o).store)
    }),
];

const OLD_KINDS: [&str; 7] = [
    "rating",
    "status",
    "progress",
    "spoilers",
    "shelf of book 1",
    "shelf of two books",
    "place",
];

#[derive(Default)]
struct CountsCalls(AtomicUsize);

macro_rules! counts_calls {
    ($(fn $name:ident($($of:ty),*) -> $reply:ty;)*) => {
        impl PartialBackend for CountsCalls {
            $(fn $name(&self, $(_: $of),*) -> ApiResult<$reply> {
                self.0.fetch_add(1, Ordering::SeqCst);
                Err(ApiError::other("this library only counts"))
            })*
        }
    };
}

counts_calls! {
    fn update_highlight(&LibraryId, BookId, &str, &HighlightChange) -> ();
    fn highlight_to_delete(&LibraryId, BookId, &Annotation) -> Option<Annotation>;
    fn restore_highlight(&LibraryId, BookId, &Annotation) -> ();
    fn create_highlight(&LibraryId, BookId, &NewHighlight) -> Annotation;
    fn delete_highlight(&LibraryId, BookId, &str) -> ();
    fn add_bookmark(&LibraryId, BookId, &ReadingPosition) -> Bookmark;
    fn remove_bookmark(&LibraryId, BookId, &str) -> ();
    fn save_word(&str, &LibraryId, BookId) -> ();
    fn remove_words(&[String]) -> ();
    fn save_smart_shelf(&LibraryId, Option<&str>, &str, &SmartRules) -> SmartShelf;
    fn remove_smart_shelf(&LibraryId, &str) -> ();
    fn rename_shelf(&LibraryId, &str, &str) -> ();
    fn remove_shelf(&LibraryId, &str) -> ();
    fn set_not_duplicates(&LibraryId, &[BookId]) -> ();
    fn undo_not_duplicates(&LibraryId, &[BookId]) -> ();
    fn ignore_finding(&LibraryId, BookId, Check, bool) -> ();
    fn merge_duplicates(&LibraryId, &BookMerge) -> ();
    fn apply_fix(&LibraryId, &[FixChange]) -> ();
    fn edit_details(&LibraryId, BookId, &BookEdit) -> EditReport;
    fn remove_books(&LibraryId, &[BookId]) -> ();
    fn remove_book(&LibraryId, BookId) -> ();
    fn set_device_options(DeviceOptions) -> ();
    fn set_device_options_for(&str, DeviceOptions) -> ();
    fn set_health_fields(&[DetailField]) -> ();
    fn set_rating(&LibraryId, BookId, Option<u8>) -> ();
    fn set_status(&LibraryId, BookId, Option<ReadingStatus>) -> ();
    fn record_progress(&LibraryId, BookId, f32) -> ();
    fn set_review_spoilers(&LibraryId, BookId, bool) -> ();
    fn set_shelf(&LibraryId, BookId, &str, bool) -> ();
    fn set_books_shelf(&LibraryId, &[BookId], &str, bool) -> ();
    fn set_reading_position(&LibraryId, BookId, &ReadingPosition) -> ();
}

fn files(env: &Env) -> Vec<PathBuf> {
    let of = |file: &str, title: &str, author: &str| {
        let mut spec = BookSpec::new(title, author);
        spec.chapters = vec![books::paragraphs(12, 20, "harbour")];
        env.file(file, &books::epub(&spec))
    };
    vec![
        of("first.epub", "HARBOUR LIGHTS", "Mira Okafor"),
        of("second.epub", "Harbour Lights", "Mira Okafor"),
        of("third.epub", "THE LAST PILOT", "Jonas Berg"),
    ]
}

/// Two runs give other IDs and times.
fn without_ids_and_times(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Number(number)
            if number.as_i64().is_some_and(|n| n >= support::START) =>
        {
            *value = serde_json::Value::Null;
        }
        serde_json::Value::Array(all) => {
            all.iter_mut().for_each(without_ids_and_times);
            all.sort_by_cached_key(ToString::to_string);
        }
        serde_json::Value::Object(fields) => {
            fields.retain(|name, value| name != "id" || !value.is_string());
            fields.values_mut().for_each(without_ids_and_times);
        }
        _ => {}
    }
}

/// One app for each thread: a new library is much faster than a new app.
struct App {
    env: Env,
    files: Vec<PathBuf>,
    fields: Vec<DetailField>,
}

impl App {
    fn new() -> App {
        let env = Env::new();
        let library = env.core.create_library("Empty").unwrap().id;
        App {
            files: files(&env),
            fields: env.core.library_health(&library).unwrap().fields,
            env,
        }
    }

    fn library(&self) -> Setup {
        let core = &self.env.core;
        core.set_health_fields(&self.fields).unwrap();
        core.set_device_options(DeviceOptions::default()).unwrap();
        let words = ["quay", "lamp"].map(str::to_owned);
        core.remove_words(&words).unwrap();
        Setup::new(core, &self.files)
    }

    fn stored(&self, setup: &Setup) -> Vec<String> {
        let (core, library) = (&self.env.core, &setup.library);
        let checks = [Check::MissingDetails, Check::Case];
        let findings = checks.map(|check| core.health_findings(library, check).unwrap());
        let parts = [
            serde_json::to_value(setup.books.map(|book| core.book(library, book).ok())),
            serde_json::to_value(core.facets(library).unwrap()),
            serde_json::to_value(core.library_health(library).unwrap()),
            serde_json::to_value(findings),
            serde_json::to_value(core.my_words(None).unwrap()),
            serde_json::to_value(core.device_options().unwrap()),
            serde_json::to_value(core.device_options_for(KOBO).unwrap()),
        ];
        let folder = core.libraries().unwrap();
        let folder = folder.iter().find(|one| one.id == *library).unwrap();
        let folder = folder.data_folder.to_str().unwrap();
        let text = |part: serde_json::Result<serde_json::Value>| {
            let mut part = part.unwrap();
            without_ids_and_times(&mut part);
            part.to_string().replace(folder, "").replace(&library.0, "")
        };
        parts.map(text).into()
    }

    fn stored_after(&self, changes: &[Begin]) -> Vec<String> {
        let setup = self.library();
        for change in changes {
            change(&setup, &OpenStores::default())(&self.env.core);
        }
        let stored = self.stored(&setup);
        self.env.core.delete_library(&setup.library).unwrap();
        stored
    }
}

fn newer_waits_for_older(setup: &Setup, older: Begin, newer: Begin) -> bool {
    let (stores, library) = (OpenStores::default(), CountsCalls::default());
    let _older = older(setup, &stores);
    newer(setup, &stores)(&library);
    library.0.into_inner() == 2
}

type Pair = [&'static (&'static str, Begin); 2];

fn pairs_that_do_not_wait() -> Vec<Pair> {
    let setup = App::new().library();
    let mut pairs = Vec::new();
    for (at, one) in CHANGES.iter().enumerate() {
        for other in &CHANGES[at + 1..] {
            let is_new = !OLD_KINDS.contains(&one.0) || !OLD_KINDS.contains(&other.0);
            if is_new && !newer_waits_for_older(&setup, one.1, other.1) {
                pairs.push([one, other]);
            }
        }
    }
    pairs
}

fn wrong_pairs(pairs: &[Pair]) -> Vec<String> {
    let (app, mut wrong) = (App::new(), Vec::new());
    for [one, other] in pairs {
        let first = app.stored_after(&[one.1, other.1]);
        let second = app.stored_after(&[other.1, one.1]);
        for (first, second) in first.iter().zip(&second) {
            if first != second {
                wrong.push(format!("{} and {}:\n{first}\n{second}", one.0, other.0));
            }
        }
    }
    wrong
}

#[test]
fn each_change_of_a_library_changes_what_is_stored() {
    let app = App::new();
    let before = app.stored_after(&[]);
    let changes = CHANGES.iter().filter(|(name, _)| !NO_CHANGE.contains(name));
    let same = changes.filter(|(_, change)| app.stored_after(&[*change]) == before);
    let same: Vec<_> = same.map(|(name, _)| name).collect();
    assert!(same.is_empty(), "{same:?}");
}

/// They take back what no change before them did.
const NO_CHANGE: [&str; 2] = ["undo of not duplicates", "shown finding of book 1"];

#[test]
fn two_changes_of_a_library_that_do_not_wait_store_the_same_in_each_order() {
    let pairs = pairs_that_do_not_wait();
    let parts = std::thread::available_parallelism().map_or(4, |all| all.get().min(8));
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let part = pairs.chunks(pairs.len().div_ceil(parts));
        let runs: Vec<_> = part.map(|part| scope.spawn(|| wrong_pairs(part))).collect();
        runs.into_iter()
            .flat_map(|run| run.join().unwrap())
            .collect()
    });
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
