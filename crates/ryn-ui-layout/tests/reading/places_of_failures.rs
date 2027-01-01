use crate::common;
use crate::common::book_remove_device::on_the_kobo;
use crate::common::health::panel;
use crate::common::import_over_a_sheet::two_libraries;
use crate::common::notebook::two_saved_words;
use crate::common::quit_while_a_change_of_the_library_is_open::click;
use crate::quit_with_a_refused_change_of_a_list::open_health;
use crate::quit_with_a_refused_setting::with_goodreads;

use std::sync::atomic::Ordering;
use std::time::Duration;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::health::DetailField;
use ryn_api::server::Target;
use ryn_api::{
    AddReport, BookId, Connection, DeviceFile, DeviceInfo, KnownDevice, Level, LibraryId,
    LinkState, SyncDirection,
};
use ryn_ui::LibraryWindow;
use ryn_ui::shared::{Change, publish};
use ryn_view::state::{NotebookView, Screen};

type View = Entity<LibraryWindow>;
type Act = fn(&View, &mut VisualTestContext);
type Go<'a> = &'a dyn Fn(&View, &mut VisualTestContext);
/// What it is, what the user opens before it, and the change.
type Kind = (&'static str, Act, Act);

/// The change is refused at the first place, works at the second one, and then at the first one.
fn a_failure_ends_only_at_its_place(fake: Fake, (what, open, change): Kind, places: [Go<'_>; 2]) {
    let mut cx = TestAppContext::single();
    let (fails, asked) = (fake.saves_fail.clone(), fake.saves_asked.clone());
    let (view, vcx) = open_with(&mut cx, fake);
    let [first, second] = places;
    for (place, is_refused, stays) in [
        (first, true, true),
        (second, false, true),
        (first, false, false),
    ] {
        place(&view, vcx);
        open(&view, vcx);
        settle(vcx);
        let before = asked.load(Ordering::Relaxed);
        *fails.lock().unwrap() = is_refused;
        change(&view, vcx);
        settle(vcx);
        *fails.lock().unwrap() = false;
        assert!(asked.load(Ordering::Relaxed) > before, "{what} ran");
        let has_failures = view.read_with(vcx, |v, _| v.state.notices.has_failures());
        assert_eq!(has_failures, stays, "{what}, refused: {is_refused}");
    }
}

const OPEN_BOOK: Act = |view, vcx| update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
const NOTHING: Act = |_, _| {};
const RATE: Act = |view, vcx| update(view, vcx, |v, _, cx| v.set_rating(Some(4), cx));
const SHELVE: Act = |view, vcx| {
    update(view, vcx, |v, _, cx| v.set_shelf("Novels".into(), true, cx));
};
const SELECT: Act = |view, vcx| {
    update(view, vcx, |v, _, cx| {
        v.go(Screen::Library, cx);
        v.select_all_books(cx);
        assert!(v.selection().len() > 1);
    });
};
const SHELVE_ALL: Act = |view, vcx| {
    update(view, vcx, |v, _, cx| {
        v.set_selection_shelf("Novels".into(), true, None, cx)
    });
};
const COPY: Act = |view, vcx| update(view, vcx, |v, _, cx| v.send_to_device(cx));
const REVIEW: Act = |view, vcx| {
    update(view, vcx, |v, window, cx| {
        v.go(Screen::Sync, cx);
        v.preview_sync(MOUNT.into(), SyncDirection::FromDevice, window, cx);
    });
};
const SYNC: Act = |view, vcx| update(view, vcx, |v, window, cx| v.apply_sync(window, cx));

fn library_named(id: &'static str) -> impl Fn(&View, &mut VisualTestContext) {
    move |view, vcx| {
        update(view, vcx, |v, _, cx| {
            v.select_library(LibraryId(id.into()), cx)
        })
    }
}

#[test]
fn a_change_in_another_library_ends_no_failure() {
    let add: Act = |view, vcx| {
        update(view, vcx, |v, _, cx| {
            let library = v.state.library.current.clone().unwrap();
            v.add_files(library, vec!["/books/a.epub".into()], cx);
        });
    };
    let kinds = [
        ("a rating", OPEN_BOOK, RATE),
        ("a shelf", OPEN_BOOK, SHELVE),
        ("a shelf of many books", SELECT, SHELVE_ALL),
        ("new books", NOTHING, add),
    ];
    for kind in kinds {
        let fake = two_libraries();
        *fake.add_answer.lock().unwrap() = Some(Ok(AddReport::default()));
        let (home, work) = (library_named("home"), library_named("work"));
        a_failure_ends_only_at_its_place(fake, kind, [&home, &work]);
    }
}

#[test]
fn a_change_of_a_device_from_another_library_ends_no_failure() {
    for kind in [
        ("a copy", OPEN_BOOK, COPY),
        ("the review of a sync", NOTHING, REVIEW),
        ("a sync", REVIEW, SYNC),
    ] {
        let mut fake = with_a_kobo();
        fake.libraries.push(library("work", "Work library"));
        let (home, work) = (library_named("home"), library_named("work"));
        a_failure_ends_only_at_its_place(fake, kind, [&home, &work]);
    }
}

fn at(address: &str) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: address.into(),
        },
        state: LinkState::Connected,
        level: Some(Level::Admin),
        ..Connection::this_mac("Study")
    }
}

/// Both computers have a library with the same id.
fn a_change_on_another_computer_ends_no_failure(
    fake: Fake,
    kind: Kind,
    [first, second]: [Connection; 2],
) {
    let (next, removed) = (fake.next_connection.clone(), fake.removed_words.clone());
    let connect = |connection: &Connection, vcx: &mut VisualTestContext| {
        // Each computer has its own words.
        removed.lock().unwrap().clear();
        *next.lock().unwrap() = Some(connection.clone());
        vcx.update(|_, cx| publish(Change::Connection(connection.clone()), cx));
        settle(vcx);
    };
    a_failure_ends_only_at_its_place(
        fake,
        kind,
        [&|_, vcx| connect(&first, vcx), &|_, vcx| {
            connect(&second, vcx)
        }],
    );
}

fn this_computer_and_another() -> [Connection; 2] {
    [Connection::this_mac("Study"), at("192.168.1.20:7313")]
}

#[test]
fn a_change_of_a_book_on_another_computer_ends_no_failure() {
    let pairs = [
        this_computer_and_another(),
        [at("192.168.1.20:7313"), at("192.168.1.21:7313")],
    ];
    for computers in pairs {
        a_change_on_another_computer_ends_no_failure(
            middlemarch_on_shelves(),
            ("a rating", OPEN_BOOK, RATE),
            computers,
        );
    }
    a_change_on_another_computer_ends_no_failure(
        middlemarch_on_shelves(),
        ("a shelf", OPEN_BOOK, SHELVE),
        this_computer_and_another(),
    );
    a_change_on_another_computer_ends_no_failure(
        two_libraries(),
        ("a shelf of many books", SELECT, SHELVE_ALL),
        this_computer_and_another(),
    );
}

#[test]
fn a_setting_of_another_computer_ends_no_failure() {
    let publisher: Act = |view, vcx| {
        update(view, vcx, |v, _, cx| {
            v.toggle_health_field(DetailField::Publisher, cx)
        });
    };
    a_change_on_another_computer_ends_no_failure(
        panel(),
        ("a field of Clean Up", open_health, publisher),
        this_computer_and_another(),
    );
    a_change_on_another_computer_ends_no_failure(
        with_goodreads(),
        (
            "the end of a service",
            |view, vcx| {
                update(view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
                press_button(vcx, "Disconnect");
            },
            |_, vcx| click(vcx, Role::Button, "Disconnect"),
        ),
        this_computer_and_another(),
    );
}

#[test]
fn a_word_or_a_request_of_another_computer_ends_no_failure() {
    a_change_on_another_computer_ends_no_failure(
        two_saved_words(),
        (
            "the removal of a word",
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    v.go(Screen::Notebook, cx);
                    v.set_notebook_view(NotebookView::Words, cx);
                });
            },
            |view, vcx| {
                update(view, vcx, |v, window, cx| {
                    v.remove_word_group_in(0, window, cx)
                });
            },
        ),
        this_computer_and_another(),
    );
    let guest_of = |address| Connection {
        level: Some(Level::Guest),
        ..at(address)
    };
    a_change_on_another_computer_ends_no_failure(
        middlemarch_on_shelves(),
        ("a request for access", NOTHING, |_, vcx| {
            click(vcx, Role::Button, "Ask ")
        }),
        [guest_of("192.168.1.20:7313"), guest_of("192.168.1.21:7313")],
    );
}

const OPEN_SYNC: Act = |view, vcx| update(view, vcx, |v, _, cx| v.go(Screen::Sync, cx));
const RENAME: Act = |view, vcx| {
    update(view, vcx, |v, window, cx| v.start_device_rename(window, cx));
    press(vcx, "secondary-a");
    type_text(vcx, "Bedside");
    update(view, vcx, |v, window, cx| v.save_device_name(window, cx));
};

#[test]
fn a_name_of_a_device_on_another_computer_ends_no_failure() {
    a_change_on_another_computer_ends_no_failure(
        with_a_kobo(),
        ("a name", OPEN_SYNC, RENAME),
        this_computer_and_another(),
    );
}

fn with_a_kobo() -> Fake {
    let mut fake = on_the_kobo(sync_fake());
    fake.sync_report = Some(Default::default());
    fake.known_devices = ["kobo:1", "kobo:2"]
        .map(|key| KnownDevice {
            key: key.into(),
            ..record()
        })
        .into();
    fake
}

/// Both e-readers have the same mount path, one after the other.
fn a_change_of_another_device_ends_no_failure(kind: Kind) {
    let fake = with_a_kobo();
    let (next, device) = (fake.next_devices.clone(), fake.devices[0].clone());
    let plug = |key: &str, vcx: &mut VisualTestContext| {
        let device = DeviceInfo {
            key: Some(key.into()),
            ..device.clone()
        };
        for devices in [vec![], vec![device]] {
            *next.lock().unwrap() = Some(devices);
            vcx.executor().advance_clock(Duration::from_secs(5));
            settle(vcx);
        }
    };
    a_failure_ends_only_at_its_place(
        fake,
        kind,
        [&|_, vcx| plug("kobo:1", vcx), &|_, vcx| plug("kobo:2", vcx)],
    );
}

#[test]
fn a_copy_to_another_device_at_the_same_path_ends_no_failure() {
    a_change_of_another_device_ends_no_failure(("a copy", OPEN_BOOK, COPY));
}

#[test]
fn a_removal_from_another_device_at_the_same_path_ends_no_failure() {
    let remove: Act = |view, vcx| {
        press_to(vcx, "tab", 4, Role::Button, "Remove without syncing");
        press(vcx, "enter");
        settle(vcx);
        assert!(view.read_with(vcx, |v, _| v.state.book_remove_device_alert().is_none()));
    };
    let ask: Act = |view, vcx| {
        OPEN_BOOK(view, vcx);
        update(view, vcx, |v, window, cx| {
            let key = v.state.sync.device().and_then(|d| d.key.clone()).unwrap();
            let file = DeviceFile {
                key,
                ..on_the_kobo(middlemarch_on_shelves()).device_files[0].clone()
            };
            v.ask_remove_from_device(file, false, window, cx);
        });
    };
    a_change_of_another_device_ends_no_failure(("a removal", ask, remove));
}

#[test]
fn an_eject_of_another_device_at_the_same_path_ends_no_failure() {
    let eject: Act = |view, vcx| update(view, vcx, |v, window, cx| v.eject_device(window, cx));
    a_change_of_another_device_ends_no_failure(("an eject", NOTHING, eject));
}

#[test]
fn a_review_of_another_device_at_the_same_path_ends_no_failure() {
    a_change_of_another_device_ends_no_failure(("the review of a sync", NOTHING, REVIEW));
}

#[test]
fn a_sync_of_another_device_at_the_same_path_ends_no_failure() {
    a_change_of_another_device_ends_no_failure(("a sync", REVIEW, SYNC));
}

#[test]
fn a_name_of_another_device_at_the_same_path_ends_no_failure() {
    a_change_of_another_device_ends_no_failure(("a name", OPEN_SYNC, RENAME));
}

/// The user sorts the list of books between the two tries.
fn a_second_try_in_another_order_ends_the_failure(fake: Fake, change: Act) {
    let mut cx = TestAppContext::single();
    let fails = fake.saves_fail.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    let mut orders = Vec::new();
    for is_refused in [true, false] {
        *fails.lock().unwrap() = is_refused;
        update(&view, vcx, |v, _, cx| {
            v.clear_selection(cx);
            if !is_refused {
                v.state.library.rows.reverse();
            }
            v.select_all_books(cx);
            orders.push(v.state.selected_books());
        });
        change(&view, vcx);
        settle(vcx);
        let has_failures = view.read_with(vcx, |v, _| v.state.notices.has_failures());
        assert_eq!(has_failures, is_refused);
    }
    assert!(orders[0].len() > 1 && orders[0] != orders[1], "{orders:?}");
}

#[test]
fn a_second_try_with_the_files_in_another_order_ends_the_failure() {
    let fake = two_libraries();
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport::default()));
    a_second_try_in_another_order_ends_the_failure(fake, |view, vcx| {
        update(view, vcx, |v, _, cx| {
            let books = v.state.selected_books();
            let files = books.iter().map(|book| format!("/{}.epub", book.0).into());
            v.add_files(LibraryId("home".into()), files.collect(), cx);
        });
    });
}

#[test]
fn a_second_removal_with_the_books_in_another_order_ends_the_failure() {
    a_second_try_in_another_order_ends_the_failure(two_libraries(), |view, vcx| {
        update(view, vcx, |v, window, cx| {
            v.ask_remove_selection(window, cx)
        });
        click(vcx, Role::Button, "Remove 3 books");
        vcx.executor().advance_clock(Duration::from_secs(6));
    });
}

#[test]
fn a_second_search_for_the_books_in_another_order_ends_the_failure() {
    a_second_try_in_another_order_ends_the_failure(two_libraries(), |view, vcx| {
        update(view, vcx, |v, window, cx| {
            v.start_selection_fetch(window, cx)
        });
    });
    a_second_try_in_another_order_ends_the_failure(two_libraries(), |_, vcx| {
        click(vcx, Role::Button, ryn_view::covers::button());
    });
}
