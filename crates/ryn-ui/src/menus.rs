//! The menu bar (`docs/features.md`, "The menu bar"). Each command that has a shortcut
//! is in a menu, with its shortcut. The menu bar is native, so VoiceOver and the keyboard
//! (Control-F2) reach it. Linux has no menu bar of the app (`docs/platforms/linux.md`): there, the
//! menus are not shown, the shortcuts work as on macOS, and the window "Keyboard
//! shortcuts" lists the keys of the menus (`crate::shortcuts`).

use gpui::{App, KeyBinding, Menu, MenuItem, actions};
use ryn_api::LargerText;
use ryn_text::text;

use crate::reader::{
    CloseReader, EndOfBook, FindInBook, FindNext, FindPrevious, LineDown, LineUp, NextPage,
    PlayPause, PreviousPage, SelectNextCharacter, SelectNextLine, SelectNextWord,
    SelectPreviousCharacter, SelectPreviousLine, SelectPreviousWord, StartOfBook, ToggleBookmark,
};
use crate::{About, EnterLibrary3d, FocusSearch, OpenSettings, Quit};

actions!(
    readwyn_menu,
    [
        Hide,
        HideOthers,
        ShowAll,
        AddBooks,
        ImportCalibre,
        CloseWindow,
        LargerTextOff,
        LargerText125,
        LargerText150,
        LargerText175,
        LargerText200,
        LargerTextUp,
        LargerTextDown,
        TextBigger,
        TextSmaller,
        TextDefaultSize,
        OpenBook,
        BookMenu,
        GoBack,
        GoLibrary,
        GoNotebook,
        GoStats,
        GoHealth,
        GoSync,
        GoToPage,
        Minimize,
        Zoom,
        ToggleFullScreen,
        ShowIntroduction,
        Library1,
        Library2,
        Library3,
        Library4,
        Library5,
        Library6,
        Library7,
        Library8,
        Library9,
    ]
);

/// The action that switches to the library at `index` of the list (⌘1 to ⌘9), and the
/// index of such an action.
pub fn library_action(index: usize) -> Option<Box<dyn gpui::Action>> {
    let action: Box<dyn gpui::Action> = match index {
        0 => Box::new(Library1),
        1 => Box::new(Library2),
        2 => Box::new(Library3),
        3 => Box::new(Library4),
        4 => Box::new(Library5),
        5 => Box::new(Library6),
        6 => Box::new(Library7),
        7 => Box::new(Library8),
        8 => Box::new(Library9),
        _ => return None,
    };
    Some(action)
}

/// The key of full screen: ⌃⌘F on macOS, F11 on Linux and Windows. A reader that shows
/// hides its bars in full screen (`crate::reader::full_screen`).
pub const FULL_SCREEN_KEY: &str = if ryn_api::system::MAC {
    "ctrl-cmd-f"
} else {
    "f11"
};

/// [`FULL_SCREEN_KEY`] in the form that `crate::keys::label` reads: "⌃⌘F", or "F11".
pub const FULL_SCREEN_LABEL: &str = if ryn_api::system::MAC {
    "⌃⌘F"
} else {
    "F11"
};

/// The keys of the commands of the menus that no screen binds. Hide and Hide Others have
/// keys only on macOS: GPUI does nothing for them on Linux, and Hide Others panics on
/// Windows.
pub fn bindings() -> Vec<KeyBinding> {
    let mac = ryn_api::system::MAC;
    [
        mac.then(|| crate::keys::binding("cmd-h", Hide, None))
            .flatten(),
        mac.then(|| crate::keys::binding("alt-cmd-h", HideOthers, None))
            .flatten(),
        crate::keys::binding("cmd-o", AddBooks, None),
        crate::keys::binding("cmd-w", CloseWindow, None),
        crate::keys::binding("cmd-=", TextBigger, None),
        crate::keys::binding("cmd-+", TextBigger, None),
        crate::keys::binding("cmd--", TextSmaller, None),
        crate::keys::binding("cmd-0", TextDefaultSize, None),
        crate::keys::binding("alt-cmd-=", LargerTextUp, None),
        crate::keys::binding("alt-cmd--", LargerTextDown, None),
        crate::keys::binding("cmd-[", GoBack, None),
        crate::keys::binding("cmd-1", Library1, None),
        crate::keys::binding("cmd-2", Library2, None),
        crate::keys::binding("cmd-3", Library3, None),
        crate::keys::binding("cmd-4", Library4, None),
        crate::keys::binding("cmd-5", Library5, None),
        crate::keys::binding("cmd-6", Library6, None),
        crate::keys::binding("cmd-7", Library7, None),
        crate::keys::binding("cmd-8", Library8, None),
        crate::keys::binding("cmd-9", Library9, None),
        crate::keys::binding("alt-cmd-g", GoToPage, None),
        crate::keys::binding("cmd-m", Minimize, None),
        crate::keys::binding(FULL_SCREEN_KEY, ToggleFullScreen, None),
        crate::keys::binding("ctrl-enter", BookMenu, None),
        crate::keys::binding("shift-f10", BookMenu, None),
        // The context-menu key (`Menu`) of a keyboard of Windows and Linux, as Shift+F10; a
        // Mac keyboard has none.
        crate::keys::binding("menu", BookMenu, None),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// The commands that the app runs without a window.
pub fn install(cx: &mut App) {
    cx.on_action(|_: &Hide, cx: &mut App| cx.hide());
    install_larger_text(cx);
    cx.on_action(|_: &HideOthers, cx: &mut App| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx: &mut App| cx.unhide_other_apps());
    cx.on_action(|_: &Minimize, cx: &mut App| {
        if let Some(window) = cx.active_window() {
            let _ = window.update(cx, |_, window, _| window.minimize_window());
        }
    });
    cx.on_action(|_: &Zoom, cx: &mut App| {
        if let Some(window) = cx.active_window() {
            let _ = window.update(cx, |_, window, _| window.zoom_window());
        }
    });
    // Full screen of a window without a reader: a reader that shows takes the action first.
    cx.on_action(|_: &ToggleFullScreen, cx: &mut App| {
        if let Some(window) = cx.active_window() {
            let _ = window.update(cx, |_, window, _| window.toggle_fullscreen());
        }
    });
}

/// The menus, with the libraries of this Mac (by name, in the order of the library menu)
/// in File › Libraries.
pub fn menus_with(libraries: &[String]) -> Vec<Menu> {
    let mut view = vec![
        larger_text_menu(),
        MenuItem::separator(),
        MenuItem::action(text!("menus-bigger-text-in-books"), TextBigger),
        MenuItem::action(text!("menus-smaller-text-in-books"), TextSmaller),
        MenuItem::action(text!("menus-default-text-size-in-books"), TextDefaultSize),
    ];
    // macOS adds Enter Full Screen to the menu View itself.
    if !ryn_api::system::MAC {
        view.push(MenuItem::separator());
        view.push(MenuItem::action(
            text!("menus-full-screen"),
            ToggleFullScreen,
        ));
    }
    if crate::library3d::AVAILABLE {
        view.push(MenuItem::separator());
        view.push(MenuItem::action(
            text!("menus-enter-the-library"),
            EnterLibrary3d,
        ));
    }
    vec![
        Menu {
            name: text!("menus-menu-app").into(),
            items: vec![
                MenuItem::action(text!("menus-about-app"), About),
                MenuItem::separator(),
                MenuItem::action(text!("menus-settings"), OpenSettings),
                MenuItem::separator(),
                MenuItem::action(text!("menus-hide-app"), Hide),
                MenuItem::action(text!("menus-hide-others"), HideOthers),
                MenuItem::action(text!("menus-show-all"), ShowAll),
                MenuItem::separator(),
                MenuItem::action(text!("menus-quit-app"), Quit),
            ],
        },
        Menu {
            name: text!("menus-menu-file").into(),
            items: vec![
                MenuItem::action(text!("menus-add-books"), AddBooks),
                MenuItem::action(text!("menus-import-from-calibre"), ImportCalibre),
                MenuItem::separator(),
                MenuItem::Submenu(Menu {
                    name: text!("menus-menu-libraries").into(),
                    items: libraries
                        .iter()
                        .enumerate()
                        .filter_map(|(i, name)| {
                            library_action(i).map(|action| MenuItem::Action {
                                name: name.clone().into(),
                                action,
                                os_action: None,
                            })
                        })
                        .collect(),
                }),
                MenuItem::separator(),
                MenuItem::action(text!("menus-close"), CloseWindow),
            ],
        },
        Menu {
            name: text!("menus-menu-edit").into(),
            // The commands of a text field act on the field that has the focus. Without
            // one, Copy copies the selection of a book, and Select All selects the books
            // of the library. Undo and Redo are enabled only while the field has a step
            // (`crate::input`).
            items: vec![
                MenuItem::action(text!("menus-undo"), crate::input::Undo),
                MenuItem::action(text!("menus-redo"), crate::input::Redo),
                MenuItem::separator(),
                MenuItem::action(text!("menus-cut"), crate::input::Cut),
                MenuItem::action(text!("menus-copy"), crate::input::Copy),
                MenuItem::action(text!("menus-paste"), crate::input::Paste),
                MenuItem::action(text!("menus-select-all"), crate::input::SelectAll),
                MenuItem::Submenu(Menu {
                    name: text!("menus-menu-select-in-the-book").into(),
                    items: vec![
                        MenuItem::action(text!("menus-next-character"), SelectNextCharacter),
                        MenuItem::action(
                            text!("menus-previous-character"),
                            SelectPreviousCharacter,
                        ),
                        MenuItem::action(text!("menus-next-word"), SelectNextWord),
                        MenuItem::action(text!("menus-previous-word"), SelectPreviousWord),
                        MenuItem::action(text!("menus-to-the-next-line"), SelectNextLine),
                        MenuItem::action(text!("menus-to-the-previous-line"), SelectPreviousLine),
                    ],
                }),
                MenuItem::separator(),
                MenuItem::action(text!("menus-search-the-library"), FocusSearch),
                MenuItem::action(text!("menus-find-in-book"), FindInBook),
                MenuItem::action(text!("menus-find-next"), FindNext),
                MenuItem::action(text!("menus-find-previous"), FindPrevious),
            ],
        },
        Menu {
            name: text!("menus-menu-view").into(),
            items: view,
        },
        Menu {
            name: text!("menus-menu-book").into(),
            items: vec![
                MenuItem::action(text!("menus-open"), OpenBook),
                MenuItem::action(text!("menus-read-privately"), crate::window::ReadPrivately),
                MenuItem::action(text!("menus-edit-details"), crate::edit::sheet::EditDetails),
                MenuItem::action(text!("menus-show-the-menu-of-the-book"), BookMenu),
                MenuItem::separator(),
                MenuItem::action(text!("menus-add-bookmark"), ToggleBookmark),
                MenuItem::action(
                    text!("menus-show-highlights"),
                    crate::reader::contents::ShowHighlights,
                ),
                MenuItem::action(text!("menus-listen-or-pause"), PlayPause),
                MenuItem::action(text!("menus-close-the-book"), CloseReader),
            ],
        },
        Menu {
            name: text!("menus-menu-go").into(),
            items: vec![
                MenuItem::action(text!("menus-back"), GoBack),
                MenuItem::separator(),
                MenuItem::action(text!("menus-library"), GoLibrary),
                MenuItem::action(text!("menus-notebook"), GoNotebook),
                MenuItem::action(text!("menus-stats"), GoStats),
                MenuItem::action(text!("menus-library-health"), GoHealth),
                MenuItem::action(text!("menus-sync"), GoSync),
                MenuItem::separator(),
                MenuItem::action(text!("menus-next-page"), NextPage),
                MenuItem::action(text!("menus-previous-page"), PreviousPage),
                MenuItem::action(text!("menus-line-down"), LineDown),
                MenuItem::action(text!("menus-line-up"), LineUp),
                MenuItem::action(text!("menus-start-of-the-book"), StartOfBook),
                MenuItem::action(text!("menus-end-of-the-book"), EndOfBook),
                MenuItem::action(text!("menus-go-to-page"), GoToPage),
            ],
        },
        Menu {
            name: text!("menus-menu-window").into(),
            items: vec![
                MenuItem::action(text!("menus-minimize"), Minimize),
                MenuItem::action(text!("menus-zoom"), Zoom),
            ],
        },
        Menu {
            name: text!("menus-menu-help").into(),
            items: help_items(),
        },
    ]
}

/// Help: the manual (`crate::help`), the introduction, and where no menu bar lists the
/// keys, the window "Keyboard shortcuts" (`crate::shortcuts`).
fn help_items() -> Vec<MenuItem> {
    let mut items = vec![
        MenuItem::action(text!("menus-app-help"), crate::help::OpenHelp),
        MenuItem::action(text!("menus-app-introduction"), ShowIntroduction),
    ];
    if !ryn_api::system::MAC {
        items.push(MenuItem::action(
            text!("menus-keyboard-shortcuts"),
            crate::shortcuts::OpenShortcuts,
        ));
    }
    items
}

/// The menus before the window knows its libraries.
pub fn menus() -> Vec<Menu> {
    menus_with(&[])
}

/// The menus with the libraries that they show now: the commands of the window "Keyboard
/// shortcuts".
pub fn shown(cx: &App) -> Vec<Menu> {
    let names = cx
        .try_global::<MenuLibraries>()
        .map(|shown| shown.0.clone())
        .unwrap_or_default();
    menus_with(&names)
}

/// The library names that the menus show now.
struct MenuLibraries(Vec<String>);

impl gpui::Global for MenuLibraries {}

/// Sets the menus again if the libraries changed.
pub fn show_libraries(names: Vec<String>, cx: &mut App) {
    if cx
        .try_global::<MenuLibraries>()
        .is_some_and(|shown| shown.0 == names)
    {
        return;
    }
    cx.set_menus(menus_with(&names));
    cx.set_global(MenuLibraries(names));
}

/// The commands of View › Larger Text (`docs/ui/accessibility.md`, "Larger text"): a size, or
/// one size larger or smaller.
fn install_larger_text(cx: &mut App) {
    fn set(cx: &mut App, size: impl FnOnce(LargerText) -> LargerText) {
        crate::a11y::change(cx, |c| c.larger_text = size(c.larger_text));
    }
    cx.on_action(|_: &LargerTextOff, cx: &mut App| set(cx, |_| LargerText::Off));
    cx.on_action(|_: &LargerText125, cx: &mut App| set(cx, |_| LargerText::Percent125));
    cx.on_action(|_: &LargerText150, cx: &mut App| set(cx, |_| LargerText::Percent150));
    cx.on_action(|_: &LargerText175, cx: &mut App| set(cx, |_| LargerText::Percent175));
    cx.on_action(|_: &LargerText200, cx: &mut App| set(cx, |_| LargerText::Percent200));
    cx.on_action(|_: &LargerTextUp, cx: &mut App| set(cx, LargerText::larger));
    cx.on_action(|_: &LargerTextDown, cx: &mut App| set(cx, LargerText::smaller));
}

/// View › Larger Text: Off and the four sizes, then Larger (⌥⌘=) and Smaller (⌥⌘−), one
/// size up or down. A menu of GPUI shows no check mark, so the submenu does not show the
/// size that is on: the windows show the size. Linux and Windows have no menu bar of the
/// app: there, Ctrl+Alt+= and Ctrl+Alt+− step the size, and the explanation of "Larger
/// text" in Settings names these keys in place of the View menu
/// (`LinuxSettingsAccessibility.dc.html`).
fn larger_text_menu() -> MenuItem {
    let size = |s: LargerText| crate::settings::accessibility::size_label(s);
    MenuItem::submenu(Menu {
        name: text!("menus-larger-text").into(),
        items: vec![
            MenuItem::action(size(LargerText::Off), LargerTextOff),
            MenuItem::action(size(LargerText::Percent125), LargerText125),
            MenuItem::action(size(LargerText::Percent150), LargerText150),
            MenuItem::action(size(LargerText::Percent175), LargerText175),
            MenuItem::action(size(LargerText::Percent200), LargerText200),
            MenuItem::separator(),
            MenuItem::action(text!("menus-larger-text-up"), LargerTextUp),
            MenuItem::action(text!("menus-larger-text-down"), LargerTextDown),
        ],
    })
}

#[cfg(test)]
#[path = "menus_tests.rs"]
mod tests;
