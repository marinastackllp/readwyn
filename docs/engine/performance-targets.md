# Performance targets for large libraries

Readwyn stays fast with libraries of up to 10,000 books. This document defines the test libraries, the measurements, and the targets. `docs/engine/performance.md` gives the method, the commands, and the latest results.

## Scope

- The measurements use four libraries of 10, 100, 1,000, and 10,000 books.
- The measurements cover these screens: Library (grid and list), the book screen (all tabs), the reader, Notebook, Stats (and each range), Sync, Settings, and About Readwyn.
- The measurements cover three things: responsiveness, CPU use, and memory use.
- The measurements do not cover the import flow. Each test library exists before the measurement starts.
- The measurements do not cover device sync. No device is connected during the measurements. The measurements cover the Sync screen in its "No device connected" state.

## Test libraries

`tools/make-library` makes the test libraries.

- The generator adds each book through the calls of "Add books", as a new book. It does not use the calibre importer.
- Each book is a copy of a real book from `corpus/`, with its own ID, title, authors, language, series, publication date, and date added.
- Each book has its own cover image of a realistic size.

## Measurements

For each library, a run records:

- Cold start time to the first drawn library frame
- Screen switch time (each rail item, open book, open reader, back)
- Filter, sort, and status tab time
- Library switch time, between each pair of the four libraries
- Frame time while scrolling the grid and the list, and the column of the reader (`docs/reading/reader.md`, "The view Scroll")
- Frame time while turning pages in the reader
- Find time: each query of `SEARCHES` in `crates/ryn-app/tests/perf.rs` in the find bar of the reader
- Idle CPU on each screen
- CPU during scrolling and page turns
- Resident memory (RSS) on each screen, and peak RSS
- RSS after visiting every screen 3 times

## Targets

- Every frame takes 16.7 ms or less (60 fps) while scrolling or turning pages, in every library.
- Every screen switch, filter, sort, and library switch finishes in 100 ms or less, including the 10,000-book library.
- Every find in the reader finishes in 100 ms or less, in every library, for every query of the set.
- Idle CPU is below 1 % on every screen. If nothing changes, the app does not redraw. The 3D library draws no new frame while nothing moves (`docs/library/3d.md`, "The frames").
- A hidden app runs no timer of the library window ("A hidden app").
- Memory does not grow in proportion to the number of books on any screen: a value over 1.5 times the value with 100 books is a miss.
- RSS after visiting every screen 3 times is within 5 % of RSS after the first visit.

## A hidden app

The app is hidden while no part of a window of Readwyn is visible on the screen: the app is hidden (⌘H), each window is minimized, or other windows cover them all. macOS gives this as the occlusion state of the app (`NSApplication.occlusionState`, `NSApplicationDidChangeOcclusionStateNotification`). A visible window of an app in the background counts as shown. Linux and Windows give no such state to GPUI: there the app always counts as shown.

- While the app is hidden, these timers of the library window do not run: the check for devices (every 2 s, `LibraryWindow::watch_device`), the check of the server (every 2 s, `LibraryWindow::watch_server`), and the watch of the jobs (every 0.5 s or 2 s, `LibraryWindow::watch_jobs`). A run that started before the app hid ends.
- A quit can come while the app is hidden, for example a logout. The quit reads the jobs again before it asks about a running import (`ViewState::quit_needs_jobs`).
- When the app shows again, each timer runs at once, and then at its interval. A device that came while the app was hidden shows at once.
- The layout test `the_timers_of_the_window_wait_while_the_app_is_hidden` (`crates/ryn-ui-layout/tests/checks/timers.rs`) checks the rule.
- The menu bar icon brings the app to the front for each page that it asks for (`docs/engine/server.md`), so the check of the server reads the page at once. On Linux and Windows, where the app always counts as shown, the check of the server reads it at its interval.
