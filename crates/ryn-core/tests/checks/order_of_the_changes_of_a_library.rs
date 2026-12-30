use crate::support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crate::support::Env;
use crate::support::groups::{groups, pairs_of};
use ryn_api::calls::*;
use ryn_api::health::{
    AddAction, AddChoice, BookMerge, Check, DetailField, FieldPick, FixChange, FixField, FixRequest,
};
use ryn_api::*;
use ryn_fixtures::books::{self, BookSpec};
use ryn_http::{Method, Response};
use ryn_store::StepClock;
use ryn_view::book::BookChange;
use ryn_view::book::actions::{
    begin_delete_shown, begin_highlight_edit, begin_undo_delete, remove_book, send_field_change,
};
use ryn_view::book::picked_colours::PickedColours;
use ryn_view::book::state::{BookTarget, NoteEdit, UndoDelete};
use ryn_view::covers::ApplyCoversRequest;
use ryn_view::covers::actions::begin_replace_covers;
use ryn_view::health::actions::{
    begin_fix, begin_ignore_finding, begin_merge, begin_not_duplicates, begin_save_details,
    begin_undo_not_duplicates,
};
use ryn_view::health::fetch::SaveDetailsRequest;
use ryn_view::health::{ApplyFixRequest, DuplicateMergeRequest, NotDuplicatesRequest};
use ryn_view::listen::actions::{begin_add_language, begin_choose_voice, begin_voice_of_book};
use ryn_view::many::actions::{begin_selection_shelf, begin_selection_status, remove_selection};
use ryn_view::many::state::SelectionTarget;
use ryn_view::notebook::actions::begin_remove_words;
use ryn_view::open_stores::{OpenStore, OpenStores, Touched};
use ryn_view::reader::lookup::{SavedWordRequest, begin_toggle_saved_word};
use ryn_view::reader::place::{BookClose, CloseRequest};
use ryn_view::reader::source::Source;
use ryn_view::settings::actions::{begin_confirmed, begin_save_name};
use ryn_view::settings::state::{ConfirmCall, Editing, NameRequest};
use ryn_view::smart::actions::{
    begin_delete_shelf, begin_delete_smart_shelf, begin_rename_shelf, begin_save_smart_shelf,
};
use ryn_view::smart::{
    ShelfDeleteRequest, ShelfRenameRequest, SmartDeleteRequest, SmartSaveRequest,
};
use ryn_view::state::ViewState;
use ryn_view::store_order::StoreOrder;
use ryn_view::sync::actions::{begin_device_option, begin_rename_device};
use ryn_view::sync::option_orders::DeviceOptionOrders;
use ryn_view::sync::state::{DeviceOptionsRequest, DeviceRename};

const KOBO: &str = "kobo:1";
const GOODREADS: &str = "goodreads";
const COVER: &str = "https://books.google.com/books/content?id=g1";

type Run = Box<dyn Fn(&dyn Backend)>;
type Begin<S> = fn(&S, &OpenStores) -> Run;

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
    deleted: Annotation,
    bookmark: String,
    smart: String,
    fix: Vec<FixChange>,
    covers: JobId,
    details: JobId,
    settings: Settings,
}

impl Setup {
    fn target(&self) -> BookTarget {
        BookTarget {
            library: self.library.clone(),
            book: self.books[0],
        }
    }

    fn edit(&self, stores: &OpenStores, of: usize, change: HighlightChange) -> Run {
        let id = self.highlights[of].id.clone();
        run(begin_highlight_edit(
            stores,
            &PickedColours::default(),
            self.target(),
            NoteEdit { id, change },
        ))
    }

    fn colour(&self, stores: &OpenStores, of: usize, colour: HighlightColor) -> Run {
        self.edit(stores, of, HighlightChange::color(colour))
    }

    fn fixed(&self, stores: &OpenStores, field: FixField, before: &str, after: &str) -> Run {
        let change = FixChange {
            book: self.books[0],
            title: String::new(),
            field,
            before: before.into(),
            after: after.into(),
            authors: vec![after.into()],
            series: Some(SeriesRef {
                name: after.into(),
                index: 2.0,
            }),
        };
        self.fixes(stores, vec![change])
    }

    fn fixes(&self, stores: &OpenStores, changes: Vec<FixChange>) -> Run {
        let library = self.library.clone();
        run(begin_fix(stores, ApplyFixRequest { library, changes }))
    }

    fn covers(&self, stores: &OpenStores, books: &[BookId]) -> Run {
        let request = ApplyCoversRequest {
            job: self.covers,
            books: books.to_vec(),
        };
        run(begin_replace_covers(stores, &self.library, request))
    }

    fn details(&self, stores: &OpenStores, field: DetailField) -> Run {
        let request = SaveDetailsRequest {
            job: self.details,
            picks: self.books.map(|book| FieldPick { book, field }).to_vec(),
        };
        run(begin_save_details(stores, &self.library, request))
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

    fn mark(&self) -> Touched {
        Touched::mark(&self.library, self.books[0])
    }

    fn in_reader(
        &self,
        stores: &OpenStores,
        touched: Touched,
        work: impl FnOnce(&dyn Backend, &LibraryId, BookId) -> ApiResult<()> + Send + 'static,
    ) -> Run {
        let (library, book) = (self.library.clone(), self.books[0]);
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

    fn removal(&self, stores: &OpenStores, books: &[usize]) -> Run {
        let target = SelectionTarget {
            library: self.library.clone(),
            books: books.iter().map(|at| self.books[*at]).collect(),
        };
        let touched = Touched::whole_books(&target.library, target.books.clone());
        run(stores
            .begin_change_without_limit(touched, move |backend| remove_selection(backend, &target)))
    }

    fn renamed_shelf(&self, stores: &OpenStores, shelf: &str, name: &str) -> Run {
        let request = ShelfRenameRequest {
            library: self.library.clone(),
            shelf: shelf.into(),
            name: name.into(),
            sheet: 0,
        };
        run(begin_rename_shelf(stores, request))
    }

    fn merge(&self, stores: &OpenStores, keep: usize, other: usize) -> Run {
        let request = DuplicateMergeRequest {
            library: self.library.clone(),
            merge: BookMerge {
                keep: self.books[keep],
                others: vec![self.books[other]],
                files: vec![(Format::Epub, self.books[keep])],
            },
            title: String::new(),
        };
        run(begin_merge(stores, request))
    }

    fn voice(&self, stores: &OpenStores, voice: Option<&str>) -> Run {
        let voice = voice.map(str::to_owned);
        let library = self.library.clone();
        run(begin_voice_of_book(stores, library, self.books[0], voice))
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

struct Settings {
    library: LibraryId,
    other_library: LibraryId,
    font: u64,
    font_file: PathBuf,
    crash: CrashReport,
    reader: StoreOrder,
    appearance: StoreOrder,
    library_3d: StoreOrder,
    libraries: StoreOrder,
    device_options: DeviceOptionOrders,
}

impl Settings {
    fn in_order(
        order: &StoreOrder,
        stores: &OpenStores,
        work: impl Fn(&dyn Backend) -> ApiResult<()> + Send + 'static,
    ) -> Run {
        let turn = order.next();
        Self::of_nothing(stores, move |backend| turn.store(|| work(backend)))
    }

    fn name(stores: &OpenStores, editing: Editing, name: &str) -> Run {
        let name = name.into();
        run(begin_save_name(stores, NameRequest { editing, name }))
    }

    fn of_nothing(
        stores: &OpenStores,
        work: impl FnOnce(&dyn Backend) -> ApiResult<()> + Send + 'static,
    ) -> Run {
        run(stores.begin_change(Touched::default(), work))
    }
}

fn name_of_the_kobo(stores: &OpenStores, name: &str) -> Run {
    let request = DeviceRename {
        key: KOBO.into(),
        name: name.into(),
        old_name: String::new(),
        old_custom_name: None,
    };
    run(begin_rename_device(stores, request))
}

fn speed(stores: &OpenStores, speed: f32) -> Run {
    run(
        stores.begin_change(Touched::listen_speed(), move |backend| {
            backend.listen_control(ListenTurn::begin(), &ListenControl::Speed(speed))
        }),
    )
}

fn added(core: &dyn Backend, library: &LibraryId, files: &[PathBuf]) -> [BookId; 3] {
    let choice = |path: &PathBuf| AddChoice {
        path: path.clone(),
        action: AddAction::NewBook,
    };
    let choices: Vec<_> = files.iter().map(choice).collect();
    let report = core.add_reviewed(library, &choices).unwrap();
    report.added.try_into().unwrap()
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

fn device_options(
    orders: &DeviceOptionOrders,
    stores: &OpenStores,
    key: Option<&str>,
    change: impl FnOnce(&mut DeviceOptions),
) -> Run {
    let mut options = DeviceOptions::default();
    change(&mut options);
    let key = key.map(str::to_owned);
    run(begin_device_option(
        stores,
        orders,
        DeviceOptionsRequest { key, options },
    ))
}

fn health_field(stores: &OpenStores, field: DetailField) -> Run {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("any".into()));
    state.health.health = Some(health::LibraryHealth::default());
    let request = state.toggle_health_field(stores, field).unwrap();
    Box::new(move |backend| {
        let _ = ryn_view::health::actions::save_health_fields(backend, &request);
    })
}

const SETTINGS: &[(&str, Begin<Settings>)] = &[
    ("name of the Kobo", |_, o| name_of_the_kobo(o, "Bed")),
    ("another name of the Kobo", |_, o| {
        name_of_the_kobo(o, "Train")
    }),
    ("speed", |_, o| speed(o, 1.5)),
    ("another speed", |_, o| speed(o, 2.0)),
    ("added font", |s, o| {
        let files = vec![s.font_file.clone()];
        run(o.begin_change(Touched::fonts(), move |backend| {
            Ok(ryn_view::reader::text::add_font_files(backend, files))
        }))
    }),
    ("removed font", |s, o| {
        let font = s.font;
        run(o.begin_change(Touched::fonts(), move |backend| {
            ryn_view::reader::text::remove_font(backend, font)
        }))
    }),
    ("size of the text", |s, o| {
        Settings::in_order(&s.reader, o, |backend| {
            backend.set_reader_settings(ReaderSettings {
                font_size: Some(20.0),
                ..ReaderSettings::default()
            })
        })
    }),
    ("one page", |s, o| {
        Settings::in_order(&s.reader, o, |backend| {
            backend.set_reader_settings(ReaderSettings {
                always_one_page: true,
                ..ReaderSettings::default()
            })
        })
    }),
    ("dark appearance", |s, o| {
        Settings::in_order(&s.appearance, o, |backend| {
            backend.set_appearance(Appearance {
                scheme: Scheme::Dark,
                ..Appearance::default()
            })
        })
    }),
    ("larger covers", |s, o| {
        Settings::in_order(&s.appearance, o, |backend| {
            backend.set_appearance(Appearance {
                larger_covers: true,
                ..Appearance::default()
            })
        })
    }),
    ("closed controls of the 3D library", |s, o| {
        Settings::in_order(&s.library_3d, o, |backend| {
            backend.set_library_3d_settings(&Library3dSettings {
                controls_shown: true,
                ..Library3dSettings::default()
            })
        })
    }),
    ("speed of the 3D library", |s, o| {
        Settings::in_order(&s.library_3d, o, |backend| {
            backend.set_library_3d_settings(&Library3dSettings {
                look_speed: 2.0,
                ..Library3dSettings::default()
            })
        })
    }),
    ("answer about the 3D materials", |_, o| {
        run(o.begin_change(Touched::materials(), |backend| {
            backend.download_library_3d_materials("nook")
        }))
    }),
    ("removed 3D materials", |_, o| {
        run(begin_confirmed(o, ConfirmCall::RemoveMaterials))
    }),
    ("closed offer of a language", |_, o| {
        Settings::of_nothing(o, |backend| backend.close_language_offer("fr"))
    }),
    ("closed offer of another language", |_, o| {
        Settings::of_nothing(o, |backend| backend.close_language_offer("ja"))
    }),
    ("closed card of the year", |s, o| {
        let library = s.library.clone();
        Settings::of_nothing(o, move |backend| {
            backend.close_year_review_card(&library, 2026)
        })
    }),
    ("later update", |_, o| {
        Settings::of_nothing(o, |backend| backend.dismiss_update(UpdateKind::App, "9.0"))
    }),
    ("closed crash report", |s, o| {
        let report = s.crash.clone();
        Settings::of_nothing(o, move |backend| backend.dismiss_crash_report(&report))
    }),
    ("connected Goodreads", |_, o| {
        run(o.begin_change(Touched::service(GOODREADS), |backend| {
            backend.finish_connect(GOODREADS)
        }))
    }),
    ("disconnected Goodreads", |_, o| {
        run(o.begin_change(Touched::service(GOODREADS), |backend| {
            backend.disconnect_service(GOODREADS)
        }))
    }),
    ("key of Goodreads", |_, o| {
        run(o.begin_change(Touched::service(GOODREADS), |backend| {
            let (key, secret) = ("key".into(), "secret".into());
            backend.set_service_key(GOODREADS, &ServiceKey { key, secret })
        }))
    }),
    ("removed key of Goodreads", |_, o| {
        run(o.begin_change(Touched::service(GOODREADS), |backend| {
            backend.remove_service_key(GOODREADS)
        }))
    }),
    ("language of the app", |_, o| {
        run(o.begin_change(Touched::language(), |backend| {
            backend.set_language(Some("de"))
        }))
    }),
    ("another language of the app", |_, o| {
        run(o.begin_change(Touched::language(), |backend| {
            backend.set_language(Some("fr"))
        }))
    }),
    ("font of the system", |_, o| {
        run(
            o.begin_change(Touched::script_font(Script::Tamil), |backend| {
                backend.set_script_font_use(Script::Tamil, ScriptFontUse::System)
            }),
        )
    }),
    ("font of Readwyn for the same script", |_, o| {
        run(
            o.begin_change(Touched::script_font(Script::Tamil), |backend| {
                backend.set_script_font_use(Script::Tamil, ScriptFontUse::Readwyn)
            }),
        )
    }),
    ("font of the system for another script", |_, o| {
        run(
            o.begin_change(Touched::script_font(Script::Korean), |backend| {
                backend.set_script_font_use(Script::Korean, ScriptFontUse::System)
            }),
        )
    }),
    ("sync of a connected device", |_, o| {
        Settings::of_nothing(o, |backend| {
            backend.set_on_device_connect(OnDeviceConnect::ShowSync)
        })
    }),
    ("voice of English", |_, o| {
        run(begin_choose_voice(o, "en".into(), "natural-emma".into()))
    }),
    ("another voice of English", |_, o| {
        run(begin_choose_voice(o, "en".into(), "natural-george".into()))
    }),
    ("added language of the voices", |_, o| {
        run(begin_add_language(o, "de".into()))
    }),
    ("another added language of the voices", |_, o| {
        run(begin_add_language(o, "fr".into()))
    }),
    ("new library", |_, o| {
        Settings::name(o, Editing::NewLibrary, "New")
    }),
    ("renamed library", |s, o| {
        Settings::name(o, Editing::Library(s.other_library.clone()), "New")
    }),
    ("deleted library", |s, o| {
        let library = s.other_library.clone();
        run(begin_confirmed(o, ConfirmCall::DeleteLibrary(library)))
    }),
    ("order of the libraries", |s, o| {
        let order = [s.other_library.clone(), s.library.clone()];
        Settings::in_order(&s.libraries, o, move |backend| {
            backend.set_library_order(&order)
        })
    }),
];

const CHANGES: &[(&str, Begin<Setup>)] = &[
    ("each setting", |s, o| {
        let begun = SETTINGS.iter().map(|(_, begin)| begin(&s.settings, o));
        let begun: Vec<Run> = begun.collect();
        Box::new(move |backend| begun.iter().for_each(|run| run(backend)))
    }),
    ("another colour of highlight 1", |s, o| {
        s.colour(o, 0, HighlightColor::Blue)
    }),
    ("note of highlight 1", |s, o| {
        s.edit(o, 0, HighlightChange::note(Some("A note".into())))
    }),
    ("another note of highlight 1", |s, o| {
        s.edit(o, 0, HighlightChange::note(Some("Another note".into())))
    }),
    ("fixed authors", |s, o| {
        s.fixed(o, FixField::Authors, "Mira Okafor", "Mira Okafor-Lind")
    }),
    ("other fixed authors", |s, o| {
        s.fixed(o, FixField::Authors, "Mira Okafor", "M. Okafor")
    }),
    ("fixed series", |s, o| {
        s.fixed(o, FixField::Series, "", "The Harbour")
    }),
    ("found covers of book 1", |s, o| s.covers(o, &s.books[..1])),
    ("found details with a cover", |s, o| {
        s.details(o, DetailField::Cover)
    }),
    ("reader: colour of highlight 1", |s, o| {
        let id = s.highlights[0].id.clone();
        let green = HighlightChange::color(HighlightColor::Green);
        let touched = Touched::highlight_edit(&s.target(), &id, &green);
        s.in_reader(o, touched, move |backend, library, book| {
            let changed = backend.update_highlight(library, book, &id, &green);
            changed.map(drop)
        })
    }),
    ("reader: undo of a delete", |s, o| {
        let deleted = s.deleted.clone();
        s.in_reader(
            o,
            Touched::highlight(&s.target(), &s.deleted.id),
            move |backend, library, book| backend.restore_highlight(library, book, &deleted),
        )
    }),
    ("found covers", |s, o| s.covers(o, &s.books)),
    ("found details", |s, o| {
        s.details(o, DetailField::Description)
    }),
    ("narration of book 1", |s, o| s.voice(o, None)),
    ("removed books 1 and 3", |s, o| s.removal(o, &[0, 2])),
    ("another renamed shelf", |s, o| {
        s.renamed_shelf(o, "Kept", "Harbour")
    }),
    ("copies merged the other way", |s, o| s.merge(o, 1, 0)),
    ("status of two books", |s, o| {
        let target = SelectionTarget {
            library: s.library.clone(),
            books: s.books[..2].to_vec(),
        };
        let status = Some(ReadingStatus::NextUp);
        run(begin_selection_status(o, target, status))
    }),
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
        s.in_reader(o, s.mark(), |backend, library, book| {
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
        s.in_reader(
            o,
            Touched::highlight(&s.target(), &id),
            move |backend, library, book| backend.delete_highlight(library, book, &id),
        )
    }),
    // After both deletes: between them, each order would end with a delete.
    ("undo of the delete of highlight 1", |s, o| {
        run(begin_undo_delete(o, s.undo(&s.highlights[0])))
    }),
    ("reader: new bookmark", |s, o| {
        let chapter = s.chapter.clone();
        s.in_reader(o, s.mark(), move |backend, library, book| {
            let place = ReadingPosition {
                chapter,
                offset: 60,
            };
            backend.add_bookmark(library, book, &place).map(drop)
        })
    }),
    ("reader: removed bookmark", |s, o| {
        let id = s.bookmark.clone();
        s.in_reader(o, s.mark(), move |backend, library, book| {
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
    ("renamed shelf", |s, o| s.renamed_shelf(o, "Sea", "Harbour")),
    ("deleted shelf", |s, o| {
        let request = ShelfDeleteRequest {
            library: s.library.clone(),
            shelf: "Sea".into(),
            sheet: 0,
        };
        run(begin_delete_shelf(o, request))
    }),
    (WITH_ITS_UNDO[0], |s, o| {
        run(begin_not_duplicates(o, s.copies()))
    }),
    (WITH_ITS_UNDO[1], |s, o| {
        run(begin_undo_not_duplicates(o, s.copies()))
    }),
    ("ignored finding of book 1", |s, o| s.finding(o, 0, true)),
    ("shown finding of book 1", |s, o| s.finding(o, 0, false)),
    ("ignored finding of book 3", |s, o| s.finding(o, 2, true)),
    ("merged copies", |s, o| s.merge(o, 0, 1)),
    ("fixed titles", |s, o| s.fixes(o, s.fix.clone())),
    ("voice of book 1", |s, o| {
        s.voice(o, Some("kokoro:af_heart"))
    }),
    ("removed book 1", |s, o| {
        let target = s.target();
        let touched = Touched::whole_books(&target.library, [target.book]);
        run(o.begin_change(touched, move |backend| remove_book(backend, &target)))
    }),
    ("options of the Kobo", |s, o| {
        device_options(&s.settings.device_options, o, Some(KOBO), |options| {
            options.merge = false
        })
    }),
    ("other options of the Kobo", |s, o| {
        device_options(&s.settings.device_options, o, Some(KOBO), |options| {
            options.skip_finished_when_reopened = true
        })
    }),
    ("options of each device", |s, o| {
        device_options(&s.settings.device_options, o, None, |options| {
            options.skip_finished_when_reopened = true
        })
    }),
    ("other options of each device", |s, o| {
        device_options(&s.settings.device_options, o, None, |options| {
            options.merge = false
        })
    }),
    ("fields of Library health", |_, o| {
        health_field(o, DetailField::Cover)
    }),
    ("other fields of Library health", |_, o| {
        health_field(o, DetailField::Publisher)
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
                added: None,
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
    fn update_highlight(&LibraryId, BookId, &str, &HighlightChange) -> ChangedNote;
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
    fn set_books_status(&LibraryId, &[BookId], Option<ReadingStatus>) -> ();
    fn apply_found_covers(JobId, &[BookId]) -> AppliedFound;
    fn apply_found_details(JobId, &[FieldPick]) -> AppliedFound;
    fn rename_device(&str, Option<&str>) -> ();
    fn listen_control(ListenTurn, &ListenControl) -> ();
    fn add_reader_font(&Path) -> FontAdd;
    fn remove_reader_font(u64, Option<&[PathBuf]>) -> ();
    fn set_reader_settings(ReaderSettings) -> ();
    fn set_appearance(Appearance) -> ();
    fn set_library_3d_settings(&Library3dSettings) -> ();
    fn download_library_3d_materials(&str) -> ();
    fn remove_library_3d_materials() -> ();
    fn close_language_offer(&str) -> ();
    fn close_year_review_card(&LibraryId, i32) -> ();
    fn dismiss_update(UpdateKind, &str) -> ();
    fn dismiss_crash_report(&CrashReport) -> ();
    fn finish_connect(&str) -> ();
    fn disconnect_service(&str) -> ();
    fn set_service_key(&str, &ServiceKey) -> ();
    fn remove_service_key(&str) -> ();
    fn set_language(Option<&str>) -> ();
    fn set_script_font_use(Script, ScriptFontUse) -> ();
    fn set_on_device_connect(OnDeviceConnect) -> ();
    fn set_language_voice(&str, Option<&str>) -> ();
    fn add_speak_language(&str) -> ();
    fn create_library(&str) -> LibraryInfo;
    fn rename_library(&LibraryId, &str) -> LibraryInfo;
    fn delete_library(&LibraryId) -> ();
    fn set_library_order(&[LibraryId]) -> ();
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

/// Without the shapes of the letters, the checks of the font take much less time.
fn small_font() -> Vec<u8> {
    let mut font = support::renamed("Booker");
    let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
    for record in font[12..12 + 16 * tables].chunks_mut(16) {
        let length = &mut record[12..];
        if length[2] >= 16 {
            length.copy_from_slice(&[0, 0, 0, 4]);
        }
    }
    font
}

fn found_on_google(env: &Env) {
    let volumes = ["Harbour Lights", "The Last Pilot"].map(|title| {
        serde_json::json!({ "id": "g1", "volumeInfo": {
            "title": title,
            "description": format!("About {title}"),
            "imageLinks": { "thumbnail": COVER },
        } })
    });
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes?q=",
        Response::ok(serde_json::json!({ "items": volumes }).to_string()),
    );
    let cover = books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], 100, 150);
    env.http.on(Method::Get, COVER, Response::ok(cover));
}

trait State: Sized + 'static {
    fn new(env: &Env, library: LibraryId) -> Self;
    fn stored(&self, env: &Env) -> Vec<String>;
}

impl State for Settings {
    fn new(env: &Env, library: LibraryId) -> Settings {
        let (core, paths) = (&env.core, &env.paths);
        let folder = paths.crash_reports_folder();
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join("readwyn-2026-01-01-00-00-00-1.txt");
        std::fs::write(&path, "a crash").unwrap();
        let font_file = env.file("Booker.ttf", &small_font());
        Settings {
            library,
            other_library: core.create_library("Other").unwrap().id,
            font: core.add_reader_font(&font_file).unwrap().font.id,
            font_file,
            crash: CrashReport { path },
            reader: StoreOrder::default(),
            appearance: StoreOrder::default(),
            library_3d: StoreOrder::default(),
            libraries: StoreOrder::default(),
            device_options: DeviceOptionOrders::default(),
        }
    }

    fn stored(&self, env: &Env) -> Vec<String> {
        let core = &env.core;
        let file = std::fs::read(env.paths.settings_file()).unwrap_or_default();
        let mut file = serde_json::from_slice(&file).unwrap_or_default();
        without_ids_and_times(&mut file);
        let fonts = std::fs::read_dir(env.paths.fonts_dir()).unwrap();
        let mut fonts: Vec<_> = fonts.map(|font| font.unwrap().file_name()).collect();
        fonts.sort();
        let devices = core.known_devices().unwrap();
        let devices: Vec<_> = devices.iter().map(|device| &device.custom_name).collect();
        let goodreads = &core.services().unwrap()[0];
        let goodreads = (goodreads.connected, goodreads.developer_key);
        let libraries = core.libraries().unwrap();
        let libraries: Vec<_> = libraries.iter().map(|library| &library.name).collect();
        let crash = core.crash_report().unwrap();
        let rest = format!("{fonts:?} {devices:?} {goodreads:?} {libraries:?} {crash:?}");
        vec![file.to_string(), rest]
    }
}

impl State for Setup {
    fn new(env: &Env, empty: LibraryId) -> Setup {
        let core = &env.core;
        let settings = Settings::new(env, empty);
        let library = env.home_library();
        let books = added(core, &library, &files(env));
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
        let start = ReadingPosition {
            chapter: chapter.clone(),
            offset: 0,
        };
        let bookmark = core.add_bookmark(&library, first, &start).unwrap().id;
        core.set_shelf(&library, first, "Sea", true).unwrap();
        core.set_shelf(&library, third, "Sea", true).unwrap();
        core.set_shelf(&library, second, "Kept", true).unwrap();
        core.set_rating(&library, second, Some(8)).unwrap();
        core.save_word("quay", &library, first).unwrap();
        let smart = core.save_smart_shelf(&library, None, "At sea", &on_shelf("Sea"));
        let case = FixRequest::Case { book: None };
        let fix = core.preview_fix(&library, &case).unwrap().changes;
        assert!(fix.iter().any(|change| change.book == third), "{fix:?}");
        let ended = |job: ApiResult<Job>| {
            let job = support::ended_job(core, job.unwrap().id);
            assert_eq!(job.state, JobState::Done);
            job.id
        };
        Setup {
            covers: ended(core.start_find_covers(&library, &books)),
            details: ended(core.start_fetch_details(&library, &books)),
            settings,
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

    fn stored(&self, env: &Env) -> Vec<String> {
        let (core, library) = (&env.core, &self.library);
        let checks = [Check::MissingDetails, Check::Case, Check::SmallCover];
        let findings = checks.map(|check| core.health_findings(library, check).unwrap());
        let parts = [
            serde_json::to_value(self.books.map(|book| core.book(library, book).ok())),
            serde_json::to_value(core.facets(library).unwrap()),
            serde_json::to_value(core.library_health(library).unwrap()),
            serde_json::to_value(findings),
            serde_json::to_value(core.my_words(None).unwrap()),
        ];
        let folder = core.libraries().unwrap();
        let folder = folder.iter().find(|one| one.id == *library).unwrap();
        let folder = folder.data_folder.to_str().unwrap();
        let text = |part: serde_json::Result<serde_json::Value>| {
            let mut part = part.unwrap();
            without_ids_and_times(&mut part);
            part.to_string().replace(folder, "").replace(&library.0, "")
        };
        let mut stored: Vec<_> = parts.into_iter().map(text).collect();
        stored.extend(self.settings.stored(env));
        stored
    }
}

struct Start<S> {
    env: Env,
    state: S,
    saved: PathBuf,
}

impl<S: State> Start<S> {
    fn new() -> Start<S> {
        let mut env = Env::new();
        let empty = env.core.create_library("Empty").unwrap();
        let kobo = ryn_store::Event::DeviceRegistered {
            key: KOBO.into(),
            model: None,
            volume: "KOBOeReader".into(),
            first_seen: Timestamp(support::START),
        };
        support::write_records(&empty.data_folder, Timestamp(support::START), &[kobo]);
        env.restart();
        env.core.set_cover_pace(Duration::ZERO);
        found_on_google(&env);
        for (method, path) in [
            (Method::Get, "request_token"),
            (Method::Post, "access_token"),
        ] {
            env.http.on(
                method,
                &format!("https://www.goodreads.com/oauth/{path}"),
                Response::ok("oauth_token=token&oauth_token_secret=secret"),
            );
        }
        let state = S::new(&env, empty.id);
        // The open of each library makes its cache.
        env.core.known_devices().unwrap();
        env.core.close_all();
        let saved = env.dir.path().join("saved");
        support::copy_folder(&env.home(), &saved);
        Start { env, state, saved }
    }

    fn again(&mut self) {
        let env = &mut self.env;
        env.core.close_all();
        std::fs::remove_dir_all(env.home()).unwrap();
        support::copy_folder(&self.saved, &env.home());
        env.secrets = Arc::default();
        let later = StepClock::at(support::START + 10_000_000, 1000);
        let (paths, dictionaries) = (&env.paths, &env.dictionaries);
        env.core = Env::core_with_clock(paths, &env.http, &env.secrets, dictionaries, later);
        env.core.continue_handed_jobs();
        env.core.begin_connect(GOODREADS).unwrap();
    }

    fn stored_after(&mut self, changes: &[Begin<S>], last_first: bool) -> Vec<String> {
        self.again();
        let begin = |change: &Begin<S>| change(&self.state, &OpenStores::default());
        let mut runs: Vec<Run> = changes.iter().map(begin).collect();
        if last_first {
            runs.reverse();
        }
        runs.iter().for_each(|run| run(&self.env.core));
        self.state.stored(&self.env)
    }
}

fn newer_waits_for_older<S>(state: &S, older: Begin<S>, newer: Begin<S>) -> bool {
    let (stores, library) = (OpenStores::default(), CountsCalls::default());
    let _older = older(state, &stores);
    newer(state, &stores)(&library);
    library.0.into_inner() == 2
}

type Changes<S> = &'static [(&'static str, Begin<S>)];

fn groups_that_do_not_wait<S: State>(state: &S, changes: Changes<S>) -> Vec<Vec<usize>> {
    let mut free = BTreeSet::new();
    for (one, older) in changes.iter().enumerate() {
        for (other, newer) in changes.iter().enumerate().skip(one + 1) {
            if !newer_waits_for_older(state, older.1, newer.1) {
                free.insert((one, other));
            }
        }
    }
    groups(changes.len(), |one, other| free.contains(&(one, other)))
}

fn differences<S: State>(app: &mut Start<S>, changes: Changes<S>, group: &[usize]) -> Vec<String> {
    let begins: Vec<_> = group.iter().map(|at| changes[*at].1).collect();
    let first = app.stored_after(&begins, false);
    let second = app.stored_after(&begins, true);
    let names: Vec<_> = group.iter().map(|at| changes[*at].0).collect();
    let parts = first.iter().zip(&second);
    parts
        .filter(|(first, second)| first != second)
        .map(|(first, second)| format!("{}:\n{first}\n{second}", names.join(" and ")))
        .collect()
}

/// A change of the authors in their group makes the books no copies, and so hides a wrong order.
const WITH_ITS_UNDO: [&str; 2] = ["not duplicates", "undo of not duplicates"];

/// They take back what no change before them did, or add what is there.
const NO_CHANGE: [&str; 8] = [
    "undo of the delete of highlight 1",
    WITH_ITS_UNDO[1],
    "shown finding of book 1",
    "narration of book 1",
    "added font",
    "disconnected Goodreads",
    "removed key of Goodreads",
    "removed 3D materials",
];

fn that_change_nothing<S: State>(changes: Changes<S>) -> Vec<&'static str> {
    let mut app = Start::new();
    let mut left: Vec<usize> = (0..changes.len())
        .filter(|at| !NO_CHANGE.contains(&changes[*at].0))
        .collect();
    let mut same = Vec::new();
    for group in groups_that_do_not_wait(&app.state, changes) {
        let (now, later) = left.into_iter().partition(|at| group.contains(at));
        left = later;
        if now.is_empty() {
            continue;
        }
        app.again();
        let mut before = app.state.stored(&app.env);
        for at in now {
            let change = changes[at].1;
            change(&app.state, &OpenStores::default())(&app.env.core);
            let after = app.state.stored(&app.env);
            if after == before {
                same.push(at);
            }
            before = after;
        }
    }
    // Another change of its group can take its effect: then the change runs alone.
    let alone = left.into_iter().chain(same);
    let start = app.stored_after(&[], false);
    let same = alone.filter(|at| app.stored_after(&[changes[*at].1], false) == start);
    same.map(|at| changes[at].0).collect()
}

#[test]
fn each_change_of_a_library_changes_what_is_stored() {
    assert_eq!(that_change_nothing(CHANGES), [""; 0]);
    assert_eq!(that_change_nothing(SETTINGS), [""; 0]);
}

fn check_pairs<S: State>(changes: Changes<S>, part: usize, parts: usize) {
    let mut app = Start::new();
    let mut groups = groups_that_do_not_wait(&app.state, changes);
    assert!(
        !groups.is_empty(),
        "each change waits for each other change"
    );
    let at = |name: &str| changes.iter().position(|change| change.0 == name);
    if let [Some(older), Some(newer)] = WITH_ITS_UNDO.map(at)
        && !newer_waits_for_older(&app.state, changes[older].1, changes[newer].1)
    {
        groups.push(vec![older, newer]);
    }
    let mut wrong = Vec::new();
    for group in groups.iter().skip(part).step_by(parts) {
        let of_group = differences(&mut app, changes, group);
        if !of_group.is_empty() {
            let pairs = pairs_of(group).flat_map(|pair| differences(&mut app, changes, &pair));
            let of_pairs: Vec<_> = pairs.collect();
            wrong.extend(if of_pairs.is_empty() {
                of_group
            } else {
                of_pairs
            });
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn each_two_changes_that_do_not_wait_are_in_a_group() {
    let together = |one: usize, other: usize| !(one + other).is_multiple_of(3);
    let groups = groups(9, together);
    for one in 0..9 {
        for other in one + 1..9 {
            let has_both = |group: &&Vec<usize>| group.contains(&one) && group.contains(&other);
            let with_both = groups.iter().filter(has_both).count();
            assert_eq!(
                with_both > 0,
                together(one, other),
                "{one} and {other}: {groups:?}"
            );
        }
    }
}

#[test]
fn two_changes_of_a_library_that_do_not_wait_store_the_same_in_each_order_part_1() {
    check_pairs(CHANGES, 0, 4);
}

#[test]
fn two_changes_of_a_library_that_do_not_wait_store_the_same_in_each_order_part_2() {
    check_pairs(CHANGES, 1, 4);
}

#[test]
fn two_changes_of_a_library_that_do_not_wait_store_the_same_in_each_order_part_3() {
    check_pairs(CHANGES, 2, 4);
}

#[test]
fn two_changes_of_a_library_that_do_not_wait_store_the_same_in_each_order_part_4() {
    check_pairs(CHANGES, 3, 4);
}

#[test]
fn two_changes_of_the_settings_that_do_not_wait_store_the_same_in_each_order() {
    check_pairs(SETTINGS, 0, 1);
}
