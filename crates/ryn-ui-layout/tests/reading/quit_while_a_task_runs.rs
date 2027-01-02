use crate::common;
use crate::common::book_remove_device::on_the_kobo;
use crate::common::health::panel;
use crate::common::import_over_a_sheet::two_libraries;
use crate::quit_with_a_refused_change_of_a_list::{open_health, two_parts};
use crate::quit_with_a_refused_setting::with_goodreads;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::{
    AddReport, BookId, GoodreadsImportPreview, LibraryId, ServiceBookState, ServiceChange,
    ServiceStateChange, ServiceSyncPreview, SyncDirection,
};
use ryn_ui::LibraryWindow;
use ryn_view::long_tasks::LongTask;
use ryn_view::state::Screen;
use ryn_view::sync::{GoodreadsPreviewReply, ServicePreviewReply};

type View = Entity<LibraryWindow>;
type Act = fn(&View, &mut VisualTestContext);

/// `start` starts the task, and the library sees it in the list of a quit until its call ends.
fn a_quit_knows(task: LongTask, fake: Fake, open: Act, start: Act) {
    let mut cx = TestAppContext::single();
    let (tasks, seen) = (fake.long_tasks.clone(), fake.tasks_seen.clone());
    let (view, vcx) = open_with(&mut cx, fake);
    open(&view, vcx);
    settle(vcx);
    let list = vcx.update(|_, cx| ryn_ui::shared::long_tasks(cx));
    *tasks.lock().unwrap() = Some(list.clone());
    start(&view, vcx);
    settle(vcx);
    assert_eq!(*seen.lock().unwrap(), [task]);
    assert_eq!(list.stopped_by_quit(true), [], "{task:?} ended");
}

const NOTHING: Act = |_, _| {};
const OPEN_BOOK: Act = |view, vcx| update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx));

fn with_a_kobo() -> Fake {
    let mut fake = on_the_kobo(sync_fake());
    fake.sync_report = Some(Default::default());
    fake
}

#[test]
fn a_quit_knows_each_long_task_of_a_book() {
    a_quit_knows(
        LongTask::CountWords,
        middlemarch_on_shelves(),
        OPEN_BOOK,
        |view, vcx| update(view, vcx, |v, _, cx| v.count_words(cx)),
    );
    a_quit_knows(
        LongTask::FetchDetails,
        middlemarch_on_shelves(),
        OPEN_BOOK,
        |view, vcx| update(view, vcx, |v, _, cx| v.fetch_metadata(cx)),
    );
    a_quit_knows(
        LongTask::KeepOffline,
        middlemarch_on_shelves(),
        OPEN_BOOK,
        |view, vcx| update(view, vcx, |v, _, cx| v.set_available_offline(true, cx)),
    );
    a_quit_knows(
        LongTask::Split,
        two_parts(),
        |view, vcx| {
            OPEN_BOOK(view, vcx);
            update(view, vcx, |v, _, cx| v.open_split(cx));
            settle(vcx);
            let form = view.read_with(vcx, |v, _| v.split_form().cloned());
            let mut form = form.expect("the sheet is open");
            form.checked = vec![true, true];
            update(view, vcx, |v, _, cx| v.open_split_with(form, cx));
        },
        |view, vcx| update(view, vcx, |v, _, cx| v.split_now(cx)),
    );
}

#[test]
fn a_quit_knows_each_long_task_of_a_library() {
    let fake = two_libraries();
    *fake.add_answer.lock().unwrap() = Some(Ok(AddReport::default()));
    a_quit_knows(LongTask::AddBooks, fake, NOTHING, |view, vcx| {
        update(view, vcx, |v, _, cx| {
            v.add_files(LibraryId("home".into()), vec!["/books/a.epub".into()], cx)
        })
    });
    a_quit_knows(
        LongTask::Merge,
        Fake::new(numbered_books(2)),
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.selection.select_all(&[BookId(1), BookId(2)]);
                v.open_merge(cx);
            })
        },
        |view, vcx| update(view, vcx, |v, _, cx| v.merge_now(cx)),
    );
    a_quit_knows(
        LongTask::ConvertBooks,
        two_libraries(),
        NOTHING,
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.select_library(LibraryId("work".into()), cx)
            })
        },
    );
    let mut fake = panel();
    fake.health.as_mut().expect("the checks").unchecked = 66;
    a_quit_knows(LongTask::CheckFiles, fake, NOTHING, open_health);
}

#[test]
fn a_quit_knows_each_long_task_with_a_device() {
    a_quit_knows(
        LongTask::SendToDevice,
        with_a_kobo(),
        OPEN_BOOK,
        |view, vcx| update(view, vcx, |v, _, cx| v.send_to_device(cx)),
    );
    a_quit_knows(
        LongTask::SyncDevice,
        with_a_kobo(),
        |view, vcx| {
            update(view, vcx, |v, window, cx| {
                v.go(Screen::Sync, cx);
                v.preview_sync(MOUNT.into(), SyncDirection::FromDevice, window, cx);
            })
        },
        |view, vcx| update(view, vcx, |v, window, cx| v.apply_sync(window, cx)),
    );
    a_quit_knows(
        LongTask::EjectDevice,
        with_a_kobo(),
        NOTHING,
        |view, vcx| update(view, vcx, |v, window, cx| v.eject_device(window, cx)),
    );
    a_quit_knows(
        LongTask::RemoveFromDevice,
        with_a_kobo(),
        |view, vcx| {
            OPEN_BOOK(view, vcx);
            update(view, vcx, |v, window, cx| {
                let key = v.state.sync.device().and_then(|d| d.key.clone());
                let mut file = on_the_kobo(middlemarch_on_shelves()).device_files.remove(0);
                file.key = key.expect("the key of the device");
                v.ask_remove_from_device(file, false, window, cx);
            })
        },
        |_, vcx| press_button(vcx, "Remove without syncing"),
    );
}

fn a_new_rating() -> ServiceChange {
    ServiceChange {
        book: BookId(1),
        title: "Middlemarch".into(),
        remote_id: "100".into(),
        to_service: None,
        from_service: Some(ServiceStateChange {
            before: Some(ServiceBookState::default()),
            after: ServiceBookState {
                rating: Some(16),
                ..ServiceBookState::default()
            },
        }),
        remote_updated: None,
        links: Vec::new(),
        unpicked: Vec::new(),
        removed: false,
        cuts_review: false,
        leaves_reads: false,
    }
}

#[test]
fn a_quit_knows_a_sync_of_a_service_and_an_import_from_goodreads() {
    a_quit_knows(
        LongTask::SyncService,
        with_goodreads(),
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.go(Screen::Sync, cx);
                let home = LibraryId("home".into());
                let asked = v.state.sync.open_service_review(home, "goodreads".into());
                v.state.apply_service_preview(ServicePreviewReply {
                    seq: asked.seq,
                    outcome: Ok((
                        ServiceSyncPreview {
                            changes: vec![a_new_rating()],
                            left_out: Vec::new(),
                            progress: Vec::new(),
                            unmatched: 0,
                        },
                        Vec::new(),
                    )),
                });
            })
        },
        |view, vcx| update(view, vcx, |v, window, cx| v.sync_service_review(window, cx)),
    );
    a_quit_knows(
        LongTask::ImportGoodreads,
        with_goodreads(),
        |view, vcx| {
            update(view, vcx, |v, window, cx| {
                v.open_goodreads_import(window, cx);
                let export = "/in/goodreads_library_export.csv".into();
                let request = v.state.sync.goodreads_preview_request(export);
                v.state.apply_goodreads_preview(GoodreadsPreviewReply {
                    seq: request.expect("a request").seq,
                    outcome: Ok((
                        "".into(),
                        GoodreadsImportPreview {
                            changes: vec![a_new_rating()],
                            ..Default::default()
                        },
                        Vec::new(),
                    )),
                });
            })
        },
        |view, vcx| update(view, vcx, |v, _, cx| v.import_goodreads_review(cx)),
    );
}
