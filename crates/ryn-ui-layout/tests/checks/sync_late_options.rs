use crate::common;
use crate::sync_quick_options::{
    kobo_before_its_first_sync, press_merge_in, settings_beside, shown_in,
};

use std::sync::atomic::Ordering;

use common::*;
use gpui::{Context, TestAppContext, VisualTestContext};
use ryn_ui::LibraryWindow;
use ryn_ui::shared::{Change, READ_AGAIN_AFTER, publish, store_orders};
use ryn_view::state::Screen;

type Load = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

/// With the number of its reads of the options. Settings reads them too after a [`Change`].
const LOADS: [(Load, usize); 4] = [
    (
        |v, cx| {
            v.go(Screen::Library, cx);
            v.go(Screen::Sync, cx);
        },
        1,
    ),
    (|v, cx| v.reload_libraries(cx), 1),
    (|_, cx| publish(Change::Ereaders, cx), 2),
    (|_, cx| publish(Change::EreaderOptions, cx), 2),
];

/// The load reads the old options before the choice, and replies after it.
fn choice_stays_after_a_late((load, of_load): (Load, usize), is_in_settings: bool) {
    let mut cx = TestAppContext::single();
    let fake = kobo_before_its_first_sync();
    let (stored, reads) = (
        fake.stored_device_options.clone(),
        fake.option_reads.clone(),
    );
    let (view, vcx) = open_sync(&mut cx, fake);
    let settings = settings_beside(vcx);
    let before = shown_in(&view, &settings, vcx);
    let until = reads.load(Ordering::SeqCst) + of_load;
    view.update(vcx, load);
    while reads.load(Ordering::SeqCst) < until {
        assert!(vcx.executor().tick(), "the load runs");
    }
    if is_in_settings {
        press_merge_in(&settings, vcx);
    } else {
        view.update(vcx, |v, cx| v.toggle_skip_finished(cx));
    }
    let chosen = shown_in(&view, &settings, vcx);
    assert_ne!(chosen, before);
    let stays = |vcx: &mut VisualTestContext| {
        while vcx.executor().tick() {
            assert_eq!(shown_in(&view, &settings, vcx), chosen);
        }
    };
    stays(vcx);
    vcx.executor().advance_clock(READ_AGAIN_AFTER);
    stays(vcx);
    assert_eq!([*stored.lock().unwrap(); 2], chosen);
}

macro_rules! late_loads {
    ($($name:ident: $load:literal, $is_in_settings:literal;)*) => {$(
        #[test]
        fn $name() {
            choice_stays_after_a_late(LOADS[$load], $is_in_settings);
        }
    )*};
}

late_loads! {
    a_late_load_of_the_sync_page_keeps_a_choice_there: 0, false;
    a_late_load_of_the_sync_page_keeps_a_choice_in_settings: 0, true;
    a_late_load_of_the_libraries_keeps_a_choice_on_the_sync_page: 1, false;
    a_late_load_of_the_libraries_keeps_a_choice_in_settings: 1, true;
    a_late_load_of_the_e_readers_keeps_a_choice_on_the_sync_page: 2, false;
    a_late_load_of_the_e_readers_keeps_a_choice_in_settings: 2, true;
    a_late_load_of_the_options_keeps_a_choice_on_the_sync_page: 3, false;
    a_late_load_of_the_options_keeps_a_choice_in_settings: 3, true;
}

#[gpui::test]
fn while_a_store_hangs_no_load_reads_the_options_again(cx: &mut TestAppContext) {
    let fake = kobo_before_its_first_sync();
    let reads = fake.option_reads.clone();
    let (view, vcx) = open_sync(cx, fake);
    let hangs = vcx.update(|_, cx| store_orders(cx).device_options.defaults.next());
    view.update(vcx, |v, cx| v.reload_libraries(cx));
    settle(vcx);
    let after_the_load = reads.load(Ordering::SeqCst);
    let ten_waits = |vcx: &mut VisualTestContext| {
        for _ in 0..10 {
            vcx.executor().advance_clock(READ_AGAIN_AFTER);
            settle(vcx);
        }
        reads.load(Ordering::SeqCst) - after_the_load
    };
    assert_eq!(ten_waits(vcx), 0);
    hangs.store(|| Ok(())).unwrap();
    let after_the_store = ten_waits(vcx);
    assert!((1..=2).contains(&after_the_store), "{after_the_store}");
    assert_eq!(ten_waits(vcx), after_the_store);
}
