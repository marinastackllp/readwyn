use ryn_api::{DictionaryInfo, Library3dSettings, LibraryInfo, ReaderMargins, ReaderSettings};

use super::save_order_tests::{ThisMac, opened, three_dictionaries, three_libraries};
use super::*;

/// The load of `T` reads the old value before the choice, and replies after it.
fn choice_stays_shown<T, S: PartialEq + std::fmt::Debug>(
    cx: &mut gpui::TestAppContext,
    (tab, this_mac): (Tab, ThisMac),
    choose: impl FnOnce(&mut SettingsWindow, &mut Context<SettingsWindow>),
    shown: impl Fn(&SettingsState) -> S,
) {
    let (backend, view, vcx) = opened(cx, tab, this_mac);
    let read = backend.reads_of::<T>();
    view.update(vcx, |v, cx| v.load_tab(cx));
    while backend.reads_of::<T>() == read {
        assert!(vcx.executor().tick(), "the load runs");
    }
    let old = view.read_with(vcx, |v, _| shown(&v.state));
    view.update(vcx, choose);
    let chosen = view.read_with(vcx, |v, _| shown(&v.state));
    assert_ne!(chosen, old);
    let stays = |vcx: &mut gpui::VisualTestContext| {
        while vcx.executor().tick() {
            assert_eq!(view.read_with(vcx, |v, _| shown(&v.state)), chosen);
        }
    };
    stays(vcx);
    vcx.executor().advance_clock(shared::READ_AGAIN_AFTER);
    stays(vcx);
    assert!(backend.reads_of::<T>() > read + 1, "the value loads again");
}

#[gpui::test(iterations = 3)]
fn a_late_load_keeps_a_newer_reader_setting(cx: &mut gpui::TestAppContext) {
    let choose = |v: &mut SettingsWindow, cx: &mut Context<SettingsWindow>| {
        let margins = ReaderMargins::Wide;
        let next = ReaderSettings {
            margins,
            ..v.state.reader
        };
        v.set_reader(next, cx);
    };
    let tab = (Tab::Reading, ThisMac::default());
    choice_stays_shown::<ReaderSettings, _>(cx, tab, choose, |s| s.reader);
}

#[gpui::test(iterations = 3)]
fn a_late_load_keeps_a_newer_look_speed(cx: &mut gpui::TestAppContext) {
    let tab = (Tab::Library3d, ThisMac::default());
    choice_stays_shown::<Library3dSettings, _>(
        cx,
        tab,
        |v, cx| v.set_look_speed(0.004, SlidBy::Press, cx),
        |s| s.library3d.look_speed,
    );
}

#[gpui::test(iterations = 3)]
fn a_late_load_keeps_a_newer_e_reader_option(cx: &mut gpui::TestAppContext) {
    let choose = |v: &mut SettingsWindow, cx: &mut Context<SettingsWindow>| {
        let options = DeviceOptions {
            merge: !v.state.device_options.merge,
            ..v.state.device_options
        };
        v.set_device_options(options, cx);
    };
    let tab = (Tab::Ereaders, ThisMac::default());
    choice_stays_shown::<OnDeviceConnect, _>(cx, tab, choose, |s| s.device_options);
}

#[gpui::test(iterations = 3)]
fn a_late_load_keeps_a_newer_choice_for_a_connected_e_reader(cx: &mut gpui::TestAppContext) {
    let tab = (Tab::Ereaders, ThisMac::default());
    choice_stays_shown::<OnDeviceConnect, _>(
        cx,
        tab,
        |v, cx| v.set_on_connect(OnDeviceConnect::Stay, cx),
        |s| s.on_connect,
    );
}

#[gpui::test(iterations = 3)]
fn a_late_load_keeps_a_newer_order_of_the_libraries(cx: &mut gpui::TestAppContext) {
    choice_stays_shown::<Vec<LibraryInfo>, _>(
        cx,
        (Tab::Libraries, three_libraries()),
        |v, cx| v.move_library(2, 0, cx),
        |s| {
            s.libraries
                .iter()
                .map(|l| l.name.clone())
                .collect::<Vec<_>>()
        },
    );
}

#[gpui::test(iterations = 3)]
fn a_late_load_keeps_a_newer_order_of_the_dictionaries(cx: &mut gpui::TestAppContext) {
    choice_stays_shown::<Vec<DictionaryInfo>, _>(
        cx,
        (Tab::Reading, three_dictionaries()),
        |v, cx| v.move_dictionary(2, 0, cx),
        |s| {
            s.dictionaries
                .iter()
                .map(|d| d.name.clone())
                .collect::<Vec<_>>()
        },
    );
}

#[gpui::test]
fn while_a_store_hangs_a_load_reads_again_only_after_each_wait(cx: &mut gpui::TestAppContext) {
    let (backend, view, vcx) = opened(cx, Tab::Reading, three_dictionaries());
    let _hangs = vcx.update(|_, cx| shared::store_orders(cx).reader.next());
    view.update(vcx, |v, cx| v.load_tab(cx));
    vcx.run_until_parked();
    let mut read = backend.reads_of::<ReaderSettings>();
    for _ in 0..5 {
        vcx.executor().advance_clock(shared::READ_AGAIN_AFTER);
        vcx.run_until_parked();
        let reads = backend.reads_of::<ReaderSettings>();
        assert_eq!(reads - read, 1);
        read = reads;
    }
}

#[gpui::test]
fn a_load_does_not_read_again_after_the_window_closed(cx: &mut gpui::TestAppContext) {
    let (backend, view, vcx) = opened(cx, Tab::Reading, three_dictionaries());
    let _hangs = vcx.update(|_, cx| shared::store_orders(cx).reader.next());
    view.update(vcx, |v, cx| v.load_tab(cx));
    vcx.run_until_parked();
    let read = backend.reads_of::<ReaderSettings>();
    vcx.update(|window, _| window.remove_window());
    drop(view);
    vcx.run_until_parked();
    vcx.executor().advance_clock(shared::READ_AGAIN_AFTER);
    vcx.run_until_parked();
    assert_eq!(backend.reads_of::<ReaderSettings>(), read);
}
