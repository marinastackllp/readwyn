//! The window checks of the Settings window, the e-readers, and the sync.

use super::*;

/// The name of the connected device that the Sync screen and the device card show from the
/// server's record of it.
fn record_name(view: &LibraryWindow) -> Option<String> {
    let device = view.state.sync.device()?;
    view.state.sync.known_of(device).map(|k| k.name.clone())
}

/// Waits until Settings › E-readers lists `want`: each name with its "Connected".
async fn wait_ereaders(
    cx: &mut AsyncApp,
    settings: WindowHandle<ryn_ui::settings::SettingsWindow>,
    what: &str,
    want: &[(&str, bool)],
) {
    let started = Instant::now();
    loop {
        let shown: Vec<(String, bool)> = settings
            .update(cx, |view, _, _| {
                view.state
                    .ereaders
                    .iter()
                    .map(|k| (k.name.clone(), k.connected.is_some()))
                    .collect()
            })
            .expect("the Settings window is open");
        if shown
            .iter()
            .map(|(name, connected)| (name.as_str(), *connected))
            .eq(want.iter().copied())
        {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "timed out waiting for {what}: {shown:?}"
        );
        cx.background_executor()
            .timer(Duration::from_millis(20))
            .await;
    }
}

/// A rename of an e-reader in the Settings window shows at once on the Sync screen of the
/// library window (`Change::Ereaders`), and "Connected" of Settings › E-readers follows the
/// checks for devices of the library window while the tab shows (`Change::Devices`).
pub(crate) async fn ereader_change_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    use ryn_view::settings::state::Tab;
    const KEY: &str = "kobo:window";
    let screen = window.update(cx, |view, _, _| view.state.screen).unwrap();
    let kobo = calls
        .device
        .lock()
        .unwrap()
        .clone()
        .expect("the Kobo is connected");
    // The Kobo synced: it has its key, and the record with the name that I gave it.
    *calls.known.lock().unwrap() = vec![KnownDevice {
        key: KEY.into(),
        name: "Sid’s Kobo".into(),
        custom_name: Some("Sid’s Kobo".into()),
        model: kobo.model.clone(),
        volume: kobo.name.clone(),
        art: None,
        first_synced: Timestamp(0),
        last_synced: None,
        books: 2,
        connected: None,
    }];
    let synced = DeviceInfo {
        key: Some(KEY.into()),
        ..kobo.clone()
    };
    *calls.device.lock().unwrap() = Some(synced.clone());
    wait_for(cx, window, "the record of the Kobo", |v| {
        record_name(v).as_deref() == Some("Sid’s Kobo")
    })
    .await;
    let settings = cx
        .update(|cx| ryn_ui::settings::open(Some(Tab::Ereaders), cx))
        .unwrap()
        .expect("the Settings window opens");
    wait_ereaders(cx, settings, "the connected Kobo", &[("Sid’s Kobo", true)]).await;

    // I rename the Kobo in Settings › E-readers: the backend keeps the name, and the Settings
    // window tells the other windows.
    {
        let mut known = calls.known.lock().unwrap();
        known[0].name = "Reading Kobo".into();
        known[0].custom_name = Some("Reading Kobo".into());
    }
    cx.update(|cx| ryn_ui::shared::publish(ryn_ui::shared::Change::Ereaders, cx))
        .unwrap();
    wait_for(cx, window, "the new name on the Sync screen", |v| {
        record_name(v).as_deref() == Some("Reading Kobo")
    })
    .await;
    wait_ereaders(cx, settings, "the new name", &[("Reading Kobo", true)]).await;

    // While the tab shows, I unplug the Kobo, then plug it in again.
    *calls.device.lock().unwrap() = None;
    wait_ereaders(
        cx,
        settings,
        "the unplugged Kobo",
        &[("Reading Kobo", false)],
    )
    .await;
    *calls.device.lock().unwrap() = Some(synced);
    wait_ereaders(cx, settings, "the Kobo again", &[("Reading Kobo", true)]).await;
    settings
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();

    // The Kobo of the other checks again: no key and no record, on the screen before.
    calls.known.lock().unwrap().clear();
    *calls.device.lock().unwrap() = Some(kobo);
    wait_for(cx, window, "the Kobo without its record", |v| {
        v.state.sync.device().is_some_and(|d| d.key.is_none())
            && v.state.sync.known.is_empty()
            && v.state.sync.device_contents.is_some()
    })
    .await;
    window
        .update(cx, |view, _, cx| view.go(screen, cx))
        .unwrap();
}

pub(crate) async fn settings_window_checks(cx: &mut AsyncApp, window: WindowHandle<LibraryWindow>) {
    use ryn_view::settings::state::Tab;
    let settings = cx
        .update(|cx| ryn_ui::settings::open(None, cx))
        .unwrap()
        .expect("the Settings window opens");
    for tab in Tab::ALL {
        settings
            .update(cx, |view, window, cx| {
                view.show_tab(tab, window, cx);
                window.refresh();
            })
            .unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(60))
            .await;
        let shown = settings.update(cx, |view, _, _| view.tab).unwrap();
        assert_eq!(shown, tab);
    }
    let height = |cx: &mut AsyncApp| {
        settings
            .update(cx, |_, window, _| f32::from(window.viewport_size().height))
            .unwrap()
    };
    settings
        .update(cx, |view, window, cx| {
            view.show_tab(Tab::Appearance, window, cx)
        })
        .unwrap();
    let started = Instant::now();
    let mut appearance = height(cx);
    loop {
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
        let now = height(cx);
        if now == appearance || started.elapsed() > Duration::from_secs(2) {
            break;
        }
        appearance = now;
    }
    settings
        .update(cx, |view, window, cx| {
            view.show_tab(Tab::Reading, window, cx)
        })
        .unwrap();
    let started = Instant::now();
    while height(cx) == appearance {
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "the window takes the height of Reading"
        );
        cx.background_executor()
            .timer(Duration::from_millis(50))
            .await;
    }
    cx.background_executor()
        .timer(Duration::from_millis(300))
        .await;
    let (bounds, screen) = settings
        .update(cx, |_, window, cx| {
            (window.bounds(), window.display(cx).unwrap().bounds())
        })
        .unwrap();
    assert!(
        bounds.top() >= screen.top() && bounds.bottom() <= screen.bottom(),
        "the window {bounds:?} stays on the screen {screen:?}"
    );
    assert!(
        f32::from(bounds.size.height) <= f32::from(screen.size.height) * 0.8,
        "the window {bounds:?} is at most 80 % of the screen {screen:?}"
    );
    let again = cx
        .update(|cx| ryn_ui::settings::open(Some(Tab::Appearance), cx))
        .unwrap()
        .expect("the Settings window shows");
    assert_eq!(again.window_id(), settings.window_id());
    settings
        .update(cx, |view, _, cx| {
            view.set_appearance(
                Appearance {
                    accent: Accent::Mint,
                    ..Appearance::default()
                },
                cx,
            )
        })
        .unwrap();
    wait_for(cx, window, "the accent of Settings", |v| {
        v.state.appearance.accent == Accent::Mint
    })
    .await;
    settings
        .update(cx, |view, _, cx| {
            view.set_appearance(Appearance::default(), cx)
        })
        .unwrap();
    wait_for(cx, window, "Cobalt again", |v| {
        v.state.appearance == Appearance::default()
    })
    .await;
    settings
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(60))
        .await;
    assert!(
        cx.update(|cx| ryn_ui::settings::window(cx).is_none())
            .unwrap()
    );
    assert!(cx.update(|cx| ryn_ui::library_window_open(cx)).unwrap());
    let about = cx
        .update(ryn_ui::about::open)
        .unwrap()
        .expect("About Readwyn opens");
    cx.background_executor()
        .timer(Duration::from_millis(60))
        .await;
    about
        .update(cx, |_, window, _| window.remove_window())
        .unwrap();
}

pub(crate) async fn sync_checks(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    calls: &Arc<FakeBackend>,
) {
    let calls_contain = |text: &str| calls.calls.lock().unwrap().iter().any(|c| c == text);
    window
        .update(cx, |view, window, cx| {
            view.preview_sync(
                PathBuf::from("/Volumes/KOBOeReader"),
                SyncDirection::FromDevice,
                window,
                cx,
            )
        })
        .unwrap();
    wait_for(cx, window, "the sync preview", |v| {
        v.state.sync.dialog.is_some()
    })
    .await;
    window
        .update(cx, |view, window, cx| {
            window.refresh();
            let dialog = view.state.sync.dialog.as_ref().unwrap();
            assert!(dialog.merge);
            assert_eq!(dialog.selected_count(), 2);
            assert_eq!(
                dialog.preview.rows[1].action(dialog.merge),
                SyncAction::Keep
            );
            view.toggle_sync_row(3, cx);
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| view.apply_sync(window, cx))
        .unwrap();
    wait_for(cx, window, "the applied sync", |v| {
        v.state.sync.dialog.is_none()
            && v.state.notices.busy.is_none()
            && v.state.notices.message.is_some()
    })
    .await;
    window
        .update(cx, |view, _, _| {
            let message = view.state.notices.message.clone().unwrap_or_default();
            assert!(
                message == "Applied 1 change from Kobo Libra Colour.",
                "{message} {:?}",
                calls.calls.lock().unwrap()
            );
        })
        .unwrap();
    assert!(calls_contain("preview /Volumes/KOBOeReader FromDevice"));
    // Row 2 is newer on the target, so it starts unticked.
    assert!(
        calls_contain("apply 1 merge=true unchecked=[2, 3]"),
        "{:?}",
        calls.calls.lock().unwrap()
    );
    let kobo = PathBuf::from("/Volumes/KOBOeReader");
    window
        .update(cx, |view, _, _| {
            let applied = view.state.applied_sync(&kobo).unwrap();
            assert_eq!(applied.direction, SyncDirection::FromDevice);
            assert_eq!((applied.changes, applied.unticked), (1, 1));
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            view.preview_sync(
                PathBuf::from("/Volumes/KOBOeReader"),
                SyncDirection::ToDevice,
                window,
                cx,
            )
        })
        .unwrap();
    wait_for(cx, window, "the second preview", |v| {
        v.state.sync.dialog.is_some()
    })
    .await;
    window
        .update(cx, |view, window, cx| {
            view.toggle_sync_merge(cx);
            assert!(!view.state.sync.dialog.as_ref().unwrap().is_checked(2));
            view.toggle_sync_row(2, cx);
            window.refresh();
            let dialog = view.state.sync.dialog.as_ref().unwrap();
            assert_eq!(
                dialog.preview.rows[1].action(dialog.merge),
                SyncAction::Delete
            );
            assert_eq!(dialog.selected_count(), 3);
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| view.apply_sync(window, cx))
        .unwrap();
    wait_for(cx, window, "the replacing sync", |v| {
        calls_contain("apply 2 merge=false unchecked=[]") && v.state.notices.busy.is_none()
    })
    .await;
    window
        .update(cx, |view, _, _| {
            let applied = view.state.applied_sync(&kobo).unwrap();
            assert_eq!(applied.direction, SyncDirection::ToDevice)
        })
        .unwrap();
    window
        .update(cx, |view, window, cx| {
            view.preview_sync(
                PathBuf::from("/Volumes/KOBOeReader"),
                SyncDirection::ToDevice,
                window,
                cx,
            )
        })
        .unwrap();
    wait_for(cx, window, "the third preview", |v| {
        v.state.sync.dialog.is_some()
    })
    .await;
    cx.update_window(window.into(), |_, window, cx| {
        window.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx);
    })
    .unwrap();
    wait_for(cx, window, "the closed preview", |v| {
        v.state.sync.dialog.is_none()
    })
    .await;
    assert!(
        !calls
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.starts_with("apply 3"))
    );
}
