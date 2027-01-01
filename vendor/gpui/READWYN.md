# GPUI 0.2.2 with the Readwyn patch

This folder is GPUI 0.2.2 from crates.io (Apache-2.0, see `LICENSE-APACHE`) with these changes. The workspace uses it through `[patch.crates-io]` in the root `Cargo.toml`.

## The change: pause the frame requests of an idle window

On macOS, GPUI runs a display link for each visible window. The display link wakes the main thread at every refresh of the display, also when nothing changes. In the VM, an idle Readwyn window used 1.0 to 1.6 % of a CPU this way. A minimized window, whose display link GPUI stops, used 0.03 %. The target is less than 1 % on every screen (`docs/information/performance.md`, "Targets").

The patch stops the display link after 30 frames in a row that drew nothing, presented nothing, and ran no frame callback. The first such frame comes after the one second of presents that GPUI keeps after each input. These calls restart the display link:

- an invalidation of the window: `WindowInvalidator::set_dirty(true)` and `WindowInvalidator::invalidate_view`, which every `notify` and `refresh` reaches;
- `Window::on_next_frame`, and through it `Window::request_animation_frame`;
- `Window::dispatch_event`: every input event.

The changed files:

- `src/platform.rs`: `PlatformWindow::pause_frames` and `PlatformWindow::frame_waker`, with defaults that do nothing.
- `src/window.rs`: the waker of `WindowInvalidator`, the count of idle frames in the frame callback, and the wake in `on_next_frame` and `dispatch_event`.
- `src/platform/mac/window.rs`: `MacWindowState::frames_paused`, and `pause_frames` and `frame_waker` for `MacWindow`. The waker starts the display link on the next turn of the main loop, because it can run while the window state is locked. That turn also draws a frame at once, because the first tick of a new display link can be a frame away.

On Windows, one vsync thread of GPUI invalidates each window at every refresh of the display (`RedrawWindow`), and the `WM_PAINT` of the window asks GPUI for a frame. The same rule pauses these requests:

- `pause_frames` puts the window in the list of paused windows (`pause_window_frames`). The vsync thread does not invalidate a window of the list.
- The waker runs on the main thread. It takes the window out of the list (`resume_window_frames`) and invalidates the window. The next turn of the message loop paints it, so GPUI draws a frame at once, before the next vsync. The waker does not paint the window itself, because it can run inside a GPUI update.
- `WM_DESTROY` takes the window out of the list.
- A paint that Windows asks for (for example a window that comes out from under another window) and the paints of the size-move loop still reach GPUI while the window is paused.
- The vsync thread still waits for each vsync while every window is paused. It only wakes, and does not wake the main thread.

The changed files of Windows:

- `src/platform/windows/vsync.rs`: the list of paused windows, `pause_window_frames`, `resume_window_frames`, and `window_frames_paused`.
- `src/platform/windows/platform.rs`: the vsync thread skips a paused window.
- `src/platform/windows/window.rs`: `pause_frames` and `frame_waker` for `WindowsWindow`.
- `src/platform/windows/events.rs`: `WM_DESTROY` takes the window out of the list.

## The change: ease the scroll of a mouse wheel

A mouse wheel with notches sends one scroll event for each notch. macOS marks these events as not precise, and GPUI gives them as `ScrollDelta::Lines`. GPUI 0.2.2 adds each delta to the scroll offset at once. One notch thus moves a list by 60 px in one frame, and the scroll looks jumpy. Other macOS apps move the content over a short time.

The patch spreads each line delta of a scroll container over the frames that follow it. Each frame moves a share of the distance that is left: `1 - exp(-dt / 40 ms)`. After 120 ms, 95 % of the distance is done. A new notch in the same direction adds to the distance that is left. A notch in the opposite direction replaces it. The total distance of a notch does not change. Precise deltas, from a trackpad or a mouse with smooth scrolling, still apply at once.

The changed files:

- `src/window/wheel_scroll.rs` (new): `Window::scroll_by_wheel` and the frame callback that steps each scroll. It reads the clock of the background executor, so a test moves the time. It has unit tests for the ease.
- `src/window.rs`: the fields `wheel_scrolls` and `wheel_scroll_scheduled` of `Window`.
- `src/elements/div.rs`: the scroll listener of a scroll container sends line deltas to `Window::scroll_by_wheel`.
- `src/elements/list.rs`: the scroll listener of `list` does the same.

A view that handles `on_scroll_wheel` itself, such as the reader, still gets each notch as one event.

To run the unit tests: `cargo nextest run -p gpui --lib wheel_scroll`. The test `wheel_steps` of `crates/ryn-ui-layout` checks the steps and the distance of one notch without a window. The window test `crates/ryn-ui/tests/window.rs` sends one event of AppKit and checks that the list moves in steps.

## The change: a scroll that does not move a list draws no frame

GPUI 0.2.2 notifies the view of a `list` at each scroll event, also when the list is at its start or its end and the event does not move it. The view is the library window, so each such event drew the whole window again with the same picture. In the VM, the scroll run of the performance test drew 300 frames at 24 % CPU over a grid of 10 books that never moves. A scroll container (`div`) already notifies only when its offset changes.

The patch compares the stored top of the list before and after the event in `StateInner::scroll` (`src/elements/list.rs`). If the top did not change, the list does not notify its view. For a top-aligned list, no stored top is the start of the list. For a bottom-aligned list, a change between "follow the end" (no stored top) and a stored top is always a change. The scroll handler of the list still gets every event, and every event that moves the list still draws a frame. The ease of a mouse wheel calls the same function and requests its own frames, so it still runs to its end.

A frame that draws nothing still presents the last picture for one second after input, so the CPU of a scroll at the edge does not go to zero.

The tests `scroll_without_move` check a list that cannot move, a list that moves, and a list at its end that leaves it after an event in the other direction: `cargo nextest run -p gpui --lib scroll_without_move`.

## The change: the scroll range holds the margins of the children

GPUI 0.2.2 computes the content of a scroll container from the border boxes of its direct children. The top margin of the first child and the bottom margin of the last child are not in it. In CSS they are. The end of a scroll then shows less space under the last child than the design has: the lookup body ended 2 px above its foot rule instead of 22 px.

The patch adds the margins of each child to the content of a scroll container: the content reaches from the margin box of the first child to the margin box of the last child. A negative margin does not make the content smaller. A container that does not scroll is unchanged, and so are the child bounds of a `ScrollHandle`.

The changed files:

- `src/taffy.rs`: `TaffyLayoutEngine::layout_margin`.
- `src/window.rs`: `Window::layout_margin`.
- `src/elements/div.rs`: `Div::prepaint` adds the margins to the content size if the div scrolls.

The headless test `crates/ryn-ui-layout/tests/checks/scroll.rs` checks the scroll range with and without margins.

## The layout engine: taffy with a stricter cache

GPUI lays out its elements with taffy 0.9.0. The workspace also patches taffy: `vendor/taffy` takes a cached layout only for a request with the same known dimensions. Taffy 0.9 also took it when a known dimension was equal to the cached size. That gave the book screen a wrong height when the column was as wide as the min-content width of a tab. A measure of a node (`RunMode::ComputeSize`) also stores no layout: a block measured after its final layout, at another width, left its text at that width (the direction cards of the sync screen in Tamil on Windows). `vendor/taffy/READWYN.md` describes the changes and their cost. This folder has no change for them.

## All changes

Each change carries a comment that starts with "Readwyn:".

`src/taffy.rs` also writes two float literals as `f32` (`0.0_f32`, `1.0_f32`). A dependency from the registry builds with its warnings capped; a path dependency does not, and the compiler warned about the float fallback. To check the whole change, compare this folder with the crate in the cargo registry.

## The change: the window controls of Windows

On Windows, Readwyn draws the caption buttons of Windows 11 and tags them and its top bars with a `WindowControlArea` (`crates/ryn-ui/src/chrome.rs`). GPUI 0.2.2 gave the area of the first hitbox of the frame that lay under the pointer: a top bar is painted before its buttons, so a bar that is a drag area took the presses of its buttons and of the caption buttons in it. A drag area also hid the resize edge at the top of the window.

- The area of the topmost hitbox under the pointer wins (`Window::new`, the callback of `on_hit_test_window_control`).
- `WindowControlArea::Client` (new): an area of the app inside another area, for example a button in a drag area. Windows gets `HTCLIENT`, and the press goes to the app.
- A drag area gives `HTCAPTION` only after the resize edges: a press on the top edge of a window resizes it (`handle_hit_test_msg`).
- A press on a drag area goes on to Windows after the app saw it (`handle_nc_mouse_down_msg`). GPUI 0.2.2 kept a press that the app had handled, and a focusable element under the press always handles it: it takes the focus and prevents the default. Windows then never moved the window. Found on 2026-11-25 in a test VM: a drag of the top bar did not move the window, and the same drag moved a window of Explorer.
- `zoom` toggles, as on macOS and Linux (`src/platform/windows/window.rs`): a maximized window is restored. The Maximize button of the app calls `zoom_window`, and GPUI 0.2.2 only maximized, so the button of a maximized window did nothing.

The changed files: `src/window.rs` (the enum and the callback), `src/platform/windows/events.rs`, and `src/platform/windows/window.rs`.

## The change: the folder that a path prompt shows first

In the App Sandbox (the Mac App Store build), the app reads a calibre library or a Kobo only after the user selects it in a Finder dialog. The dialog must open at the default calibre library or at the Kobo, so the user only confirms. GPUI 0.2.2 cannot set the first folder of `prompt_for_paths`.

The patch adds the field `directory` to `PathPromptOptions`. On macOS, `prompt_for_paths` gives it to `NSOpenPanel` as `directoryURL`. On Windows, the open dialog gets it with `IFileDialog::SetFolder`. On Linux, the request to the file chooser portal gets it as `current_folder`. Without it, the chooser of GTK opened on an empty view of the recent files, also when the app asked for the default calibre library (adding-10 of the robot users, run 4). A folder that the portal cannot take (a path with a NUL byte) is left out, and the chooser opens where the portal chooses.

The changed files:

- `src/platform.rs`: the field `PathPromptOptions::directory`.
- `src/platform/mac/platform.rs`: `setDirectoryURL:` in `prompt_for_paths`.
- `src/platform/windows/platform.rs`: `set_start_folder`, which `file_open_dialog` and `file_save_dialog` call. In GPUI 0.2.2, the save dialog did not open if the shell refused the start folder.
- `src/platform/shell_path.rs`: the form of a folder on a network share that the shell reads, with the tests `readwyn_shell_path_tests`, which run on each system.
- `src/platform/linux/platform.rs`: `open_file_request`, which `prompt_for_paths` sends, with the tests `readwyn_path_prompt_tests`. To run them on Linux: `cargo nextest run -p gpui --lib readwyn_path_prompt`.

## The change: Metal work of the app before a frame, and BGRA8 surfaces

The 3D library draws its scene with its own Metal renderer (`crates/ryn-render3d`) into a BGRA8 IOSurface pixel buffer, and a view paints that pixel buffer with `Window::paint_surface`. GPUI 0.2.2 cannot do this: `paint_surface` draws only biplanar YCbCr pixel buffers (video frames), and the app has no way to put GPU work in the order of a frame.

The patch has two parts.

The frame encoder. `Window::set_metal_frame_encoder` sets a closure (`MetalFrameEncoder`) that gets the Metal device and a command buffer of the window's command queue. For each frame that the window draws, the renderer:

1. takes the next drawable;
2. calls the closure with a new command buffer, encodes a signal of a `MTLEvent` after the work of the closure, and commits that command buffer;
3. encodes a wait for that event at the start of the command buffer of its own frame.

The 3D render and the GPUI frame thus run on one command queue, in order, and the GPU starts the frame only after the 3D render is done. The CPU never waits. The closure gets its own command buffer, so that a retry of the frame with a larger instance buffer does not encode the 3D work twice. The event is needed because the 3D renderer and GPUI use two Metal textures of one IOSurface, and Metal does not track a dependency between two textures. The closure runs on the main thread while the window state is locked: it must not call into GPUI. `None` removes the closure. The other platforms and the test platform ignore it (a default method of `PlatformWindow` that does nothing).

BGRA8 surfaces. `paint_surface` also draws a pixel buffer of the format `kCVPixelFormatType_32BGRA`. The pixel buffer must be backed by an IOSurface. Its colour is premultiplied (or opaque, alpha 1), and the pipeline `surfaces_bgra` blends it with the factors one and one minus source alpha. The renderer also keeps the Core Video textures of each surface until the GPU has finished the frame; before, it dropped them while the GPU could still read them.

The changed files:

- `src/platform.rs`: the type `MetalFrameEncoder`, and `PlatformWindow::set_metal_frame_encoder` with a default that does nothing.
- `src/window.rs`: `Window::set_metal_frame_encoder`, and the documentation of `paint_surface`.
- `src/platform/mac/window.rs`: `set_metal_frame_encoder` for `MacWindow`.
- `src/platform/mac/metal_renderer.rs`: the frame encoder, its event, and its call in `draw`; the wait in `draw_primitives`; the BGRA8 branch in `draw_surfaces`, the pipeline `surfaces_bgra`, and `build_premultiplied_pipeline_state`; the list of surface textures of a frame.
- `src/platform/mac/shaders.metal`: `surface_bgra_fragment`.

The demo `crates/ryn-render3d-demo` uses both parts. It runs only in the VM: `docs/information/3d-library.md`, "Show the demo window in the macOS VM", gives the steps.

## The change: a test window has no native window, without a panic

GPUI 0.2.2 panics in the test platform when code asks a test window for its native window (`HasWindowHandle::window_handle` and `HasDisplayHandle::display_handle`: "Test Windows are not backed by a real platform window"). The Settings window asks for its `NSWindow` to keep its top edge in place when its height changes, and handles a window without one. The panic thus kept the Settings window out of the headless tests.

The patch returns `HandleError::Unavailable` instead. Only the test platform changes, and only builds with the feature `test-support` have it.

The changed file:

- `src/platform/test/window.rs`: `window_handle` and `display_handle` of `TestWindow`.

The headless test `crates/ryn-ui-layout/tests/checks/pairing.rs` opens the Settings window.

## The change: the pinch of the trackpad

GPUI 0.2.2 has no event for the pinch of a trackpad: the view gets no `magnifyWithEvent:`. The page reader of a comic zooms with a pinch.

The patch adds the mouse event `PinchEvent`: the position, the change of the magnification since the last event (0.1 is 10 % larger), the modifiers, and the phase (`TouchPhase`). The view of a window takes `magnifyWithEvent:` and gives it to GPUI as `PlatformInput::Pinch`. GPUI dispatches it like the other mouse events: an element registers a listener with `Window::on_mouse_event::<PinchEvent>` while it paints.

The changed files:

- `src/interactive.rs`: `PinchEvent`, `PlatformInput::Pinch`.
- `src/window.rs`: the mouse position and the modifiers of a pinch in `Window::dispatch_event`.
- `src/platform/mac/events.rs`: the event of the type `NSEventTypeMagnify` becomes a `PinchEvent`.
- `src/platform/mac/window.rs`: the view takes `magnifyWithEvent:`.

The VM has no trackpad, so the pinch is not checked in the VM. The zoom of Cmd+= and Cmd+- takes the same path in the reader (`ComicView::set_zoom`).

## The change: the pointer lock of Linux and Windows

The 3D library turns the view with the mouse while the pointer is locked. On macOS, the app locks the pointer itself through AppKit and Core Graphics (`crates/ryn-ui/src/library3d/native.rs`). GPUI 0.2.2 on Linux and on Windows has no pointer lock, no relative motion, and no warp of the pointer, and the app cannot reach the Wayland or X11 connection of GPUI.

The patch adds `Window::lock_pointer(on_motion)`. It hides the cursor, holds the pointer in the window, and calls `on_motion` with each motion of the pointer: the movement in logical pixels, x to the right and y down. It returns a `PointerLock`; the pointer is free again when the `PointerLock` drops. A `PlatformWindow` without a lock returns `None` (a default method): macOS and the test platform. The callback runs on the main thread, outside of a GPUI update, and requests no frame: the 3D view draws a frame for each display refresh and takes the movement in each frame.

The unlock runs at the next turn of the event loop of GPUI (`insert_idle`), because a `PointerLock` can drop while the platform client is borrowed. A new lock frees the lock before it.

Wayland:

- `zwp_pointer_constraints_v1.lock_pointer` locks the pointer to the surface of the window, with the lifetime `persistent`. The position hint is the middle of the window: the compositor shows the cursor there after the unlock.
- `zwp_relative_pointer_v1` gives the motion. The callback gets the unaccelerated motion (`dx_unaccel`, `dy_unaccel`), and only between the events `locked` and `unlocked` of the lock.
- The cursor is hidden (`wl_pointer.set_cursor` with no surface). While the pointer is locked, `set_cursor_style` only records the style of GPUI; the unlock sets it again.
- Without one of the two protocols, `lock_pointer` returns `None`. GNOME (mutter), KDE (KWin), and the wlroots compositors have both.

X11 (`src/platform/pointer_lock.rs` holds the rules, without X11 types, with their tests):

- The window gets the invisible cursor, and an active grab of the pointer (`GrabPointer`, owner events, confined to the window) keeps the cursor in the window.
- A relative device (a mouse, a touchpad) moves the view by its raw motion of XInput 2 (`XI_RawMotion`, selected on the root window for the master devices while the pointer is locked): the movement of the device without the acceleration of the X server, divided by the scale factor. After each motion event of the device, the cursor goes back to the middle of the window (`WarpPointer`).
- An absolute device (the x valuator of the device is absolute: a tablet, a touch screen, the pointer of a VM or of VNC) moves the view by the difference of two of its positions. A warp would break the difference, so the cursor of such a device is not warped back; the grab keeps it in the window. The first position after the lock only starts the difference.
- The motion event of a warp lands on the middle and counts for nothing. While the pointer is locked, a motion event of the window goes only to the callback, not to GPUI as a mouse move.
- The unlock ends the grab and the raw motion, sets the cursor style that GPUI asked for last, and warps the cursor to the middle of the window.
- The X server of Ubuntu 24.04 (Xorg of GNOME 46) sent each raw motion twice while the pointer was locked: two events with the same sequence number, time, device, and values. The second of two such events counts for nothing. A real second motion with the same values in the same millisecond, between the same two requests, is lost too; that is one movement of a few points at most.

The changed files:

- `src/platform.rs`: the type `RelativeMotionCallback`, `PlatformWindow::lock_pointer` with a default that returns `None`, and the module `pointer_lock`.
- `src/window.rs`: `Window::lock_pointer` and `PointerLock`.
- `src/platform/pointer_lock.rs`: the motion of a locked pointer on X11 (`Look`), the fixed-point numbers of XInput 2, and the tests.
- `src/platform/linux/wayland/client.rs`: the two protocols in `Globals`, the lock (`WaylandPointerLock`, `lock_pointer`, `unlock_pointer`), the hidden cursor in `set_cursor_style` and at `wl_pointer.enter`, and the events of the lock and of the relative pointer.
- `src/platform/linux/wayland/window.rs`: `lock_pointer` for `WaylandWindow`.
- `src/platform/linux/x11/client.rs`: the lock (`X11PointerLock`, `lock_pointer`, `unlock_pointer`), the events `XinputRawMotion` and `XinputMotion` of the locked pointer, the hidden cursor in `set_cursor_style`, the unlock when the window closes, and `absolute_pointer_devices`.
- `src/platform/linux/x11/window.rs`: `lock_pointer` for `X11Window`, and `pointer_lock_middle`.

Windows (`src/platform/windows/locked_pointer.rs`; `RawMouse` in `src/platform/pointer_lock.rs` holds the rules, without Windows types, with their tests):

- The lock registers the raw input of the mouse (`RegisterRawInputDevices`, usage page 1, usage 2) with the window as the target and no flag: the window gets `WM_INPUT` while it is the foreground window, and the clicks still come as the messages of the mouse. The unlock removes the registration (`RIDEV_REMOVE`).
- A relative device (`MOUSE_MOVE_RELATIVE`: a mouse, a touchpad) moves the view by `lLastX` and `lLastY` of `RAWMOUSE`: the movement of the device without the acceleration of Windows, divided by the scale factor. After each report of the device, the cursor goes back to the middle of the window (`SetCursorPos`) if it moved away. A warp makes no raw input.
- An absolute device (`MOUSE_MOVE_ABSOLUTE`: a tablet, the pointer of a VM or of a remote desktop) moves the view by the difference of two of its positions. A position goes from 0 to 65535 across the primary monitor, or across the virtual desktop with `MOUSE_VIRTUAL_DESKTOP` (`GetSystemMetrics`). The first report after the lock only starts the difference. The cursor of such a device is not warped.
- The cursor is hidden: while the window is the foreground window, `WM_SETCURSOR` sets no cursor. While the pointer is locked, a change of the cursor style of GPUI (`WM_GPUI_CURSOR_STYLE_CHANGED`) is only recorded; the unlock sets it again.
- `ClipCursor` holds the cursor in the client area of the window. The clip follows the window at `WM_ACTIVATE` (active), `WM_SIZE`, `WM_MOVE`, and `WM_DPICHANGED`, and ends when the window stops being active.
- While the window is the foreground window, `WM_MOUSEMOVE` does not reach GPUI as a mouse move, and `WM_NCHITTEST` gives `HTCLIENT`: the resize edges inside the client area do not show or act.
- One window of the process holds the lock at a time (a thread-local state). The unlock ends the raw input and the clip, sets the cursor that GPUI asked for last, and puts the cursor at the middle of the window. If the window is not the foreground window, the unlock does not move the cursor. `WM_DESTROY` ends the lock.

The changed files of Windows:

- `src/platform/windows/locked_pointer.rs` (new): the lock, `handle_pointer_lock_msg`, and the raw input.
- `src/platform/windows.rs`: the module `locked_pointer`.
- `src/platform/windows/events.rs`: `handle_msg` gives each message to `handle_pointer_lock_msg` first.
- `src/platform/windows/window.rs`: `lock_pointer` for `WindowsWindow`.
- `src/platform/pointer_lock.rs`: `RawMouse` and its tests.
- `src/platform.rs`: the module `pointer_lock` also on Windows.

GPUI is not a member of the workspace, so `cargo test -p gpui` does not run. To run the tests of `src/platform/pointer_lock.rs`, include the file with `#[path]` in a small crate of its own and run `cargo test` there.

## The change: the words of the scripts that separate words with spaces

GPUI 0.2.2 wraps a line only at a space between two word characters, but it can break before any character that is not a word character. Its word characters are ASCII, Latin-1, Latin Extended-A and -B, Cyrillic, and some punctuation. A line of Tamil, Devanagari, Greek, Arabic, or another script that separates words with spaces could thus break inside a word: the title "பொன்னியின் செல்வன்" wrapped as "பொன்னியின் செ / ல்வன்" on a drawn cover.

The patch makes the letters, the combining marks, and the punctuation of these scripts word characters, block by block: IPA Extensions and the Spacing Modifier Letters, the Combining Diacritical Marks and their Supplement and Extended blocks, Greek and Greek Extended, the Cyrillic Supplement and Extended blocks, Armenian, Hebrew, Arabic and its Supplement, Extended, and Presentation Forms blocks, Syriac, Thaana, NKo, Samaritan, Mandaic, the Indic scripts from Devanagari to Sinhala, Georgian, Ethiopic, Cherokee, the Canadian Aboriginal Syllabics, Mongolian, the Vedic Extensions, the Latin Extended Additional, -C, -D, and -E blocks (Vietnamese), the Alphabetic Presentation Forms, and the zero width non-joiner and joiner. A line of these scripts breaks inside a word only if the word alone is wider than the line. The scripts that break between characters keep the behaviour of GPUI: the CJK ideographs, kana, Thai, Lao, Khmer, Myanmar, and Tibetan. Hangul is a word character since "The line breaks of Japanese, Chinese, and Korean".

The changed file:

- `src/text_system/line_wrapper.rs`: `LineWrapper::is_space_separated_script_char`, called by `LineWrapper::is_word_char`. `is_word_char` serves both wraps of GPUI: `LineWrapper::wrap_line` and the wrap of a shaped line (`src/text_system/line_layout.rs`). The tests `test_is_word_char` and `test_wrap_line_space_separated_scripts` check Tamil, Greek, and CJK.

The same change makes the one space after a word hang at the end of a line, as in CSS. GPUI 0.2.2 broke a line before a space that did not fit, so the next line started with the space: a word that filled a line exactly put a space before the next word (the title of a drawn cover in Stats, "Books finished"). Now that space stays on the line, past the wrap width by its own width at most, and the break comes before the next word. Only one space hangs: a further space that does not fit starts the next line itself, and the word before it stays on its line. Spaces typed at the wrap point of a text field thus wrap, and the caret and the selection stay inside the field. Spaces before the first word of the text wrap as before. Two expectations of the upstream test `test_wrap_line` change for this: a space after an element no longer starts the next line. Both wraps have the change: `wrap_line` and the wrap of a shaped line (`src/text_system/line_layout.rs`). The tests `test_wrap_line_space_separated_scripts` (`wrap_line`) and `test_wrap_shaped_line_spaces_after_a_word` (a shaped line: the caret after ten spaces at the wrap point stays inside the wrap width) check it.

## The change: no break at a no-break space

GPUI 0.2.2 can break a line before any character that is not a word character, also before a no-break space. The line "New cover · Open Library" of the edit details sheet, with a no-break space in the name of the source, broke as "New cover · Open / Library" in the narrow cover column.

The patch makes the no-break space (U+00A0), the narrow no-break space (U+202F), and the word joiner (U+2060) word characters in `LineWrapper::is_word_char` (`src/text_system/line_wrapper.rs`). A line breaks at them only if the joined words alone are wider than the line. The test `test_wrap_line_space_separated_scripts` checks it. `LineWrapper::may_break_before` also gives no break on either side of a word joiner, also before a character that is not a word character: `ryn_api::text_units::unbroken` joins a path ("~/Calibre Library") with word joiners, and GPUI broke it as "~" / "/Calibre Library" in the note of the import sheet. The test `test_wrap_line_no_break_at_a_word_joiner` checks it.

A word character after an ideograph may break (`breaks_between_characters`, "The line breaks of Japanese, Chinese, and Korean"), and the no-break space is a word character. So the date "3–25 8月\u{a0}2026" of the stats in Traditional Chinese broke after "月", and the next line started with the no-break space (2026-12-15). `may_break_before` now gives no break on either side of a no-break space (U+00A0, U+202F), as it does for a word joiner (`LineWrapper::joins`). The test `test_wrap_line_no_break_beside_a_no_break_space` checks it.

## The change: the wrap of a line of clusters

The wrap of a shaped line (`LineLayout::compute_wrap_boundaries`, `src/text_system/line_layout.rs`) read one character for each glyph: the first character of the cluster of the glyph (`text[glyph.index..]`). It gave `LineWrapper::may_break_before` the characters of the glyphs before as the characters before a glyph. DirectWrite gives one glyph for each cluster (`ClusterAnalyzer`, `src/platform/windows/direct_write.rs`), and puts a word joiner (U+2060) in the cluster of the character before it. The rule thus never saw the joiner, and a line of Windows broke beside it: in the Tamil captures of Windows of 2026-12-16, "Shift" / "+Enter" of the hint of a note, "3" / "–25 ஆக. 2026" of the stats, "/Users" / "/admin\Calibre Library" of the import sheet, and a line that started with "›" or "·". The Linux captures (cosmic-text) had no such break.

The patch takes the two characters before a glyph from the text, the last two characters before `glyph.index`. It also gives no break between two glyphs of one cluster (two glyphs with the same `index`): a break without a candidate comes before the cluster, not inside it. `LineWrapper::wrap_line` reads each character of the text, not the glyphs, and has no such fault. The tests `readwyn_cluster_wrap_tests` build a `LineLayout` with the glyphs of DirectWrite by hand.

To run the tests: `cargo nextest run -p gpui --lib readwyn_cluster_wrap`.

## The change: a unit wider than the line

GPUI 0.2.2 breaks a word that is wider than the line before the character that overflows. A path in a sentence is one unit of word joiners and no-break spaces (`ryn_api::text_units::unbroken` of Readwyn). On Windows the Tamil note of the import sheet held the path with its case ending, `/Users/admin\Calibre Library-ஐக்`, wider than its column of about 200 px, and broke it inside the ending: `/Users/admin\Calibre Library-ஐ` / `க்` (2026-12-16).

The patch gives both wraps a second kind of place: `LineWrapper::breaks_inside_a_unit` gives a place after a path separator (`/` or `\`), also with a word joiner after it, and after a no-break space (U+00A0, U+202F), but not before a space, a joiner, or a character that may not start a line. A wrap takes such a place only if no place of `may_break_before` fits the line, so a unit that fits a line moves to the next line whole. If no place of either kind fits, the wrap breaks before the character that overflows, as before. A place inside a unit after a break at a place of `may_break_before` stays a place of the next line.

The changed files: `src/text_system/line_wrapper.rs` (`LineWrapper::breaks_inside_a_unit` and `wrap_line`) and `src/text_system/line_layout.rs` (`compute_wrap_boundaries`). The tests `test_wrap_line_a_unit_wider_than_the_line` and `readwyn_cluster_wrap_tests::test_a_unit_wider_than_the_line_breaks_after_a_separator` check it, the second with the glyphs of DirectWrite and of cosmic-text.

## The change: a joiner has no width in the text system of the tests

`NoopTextSystem` (`src/platform.rs`) gives every character the width of one em. A word joiner (U+2060) and the zero width space, non-joiner, and joiner have no width in a real face, but they made a text of the layout tests wider: the key "Shift+Enter" of the hint of a note (`keys::label_in_text` of Readwyn) has two word joiners, and the hint wrapped in a layout test and not on the screen. The patch gives these characters the glyph 0, which has no advance, in `glyph_for_char` and `layout_line`.

## The change: the line breaks of Japanese, Chinese, and Korean

GPUI 0.2.2 breaks a line before any character that is not a word character. A line of Japanese or Chinese could thus start with "。" or "」" and end with "「", and a word of Korean broke between any two letters. A word character after an ideograph got no break: "日本Hello" could break only before "本".

The patch gives both wraps of GPUI the rule of Readwyn (`ryn_text::line_break` holds the same rule for the Readwyn crates):

- `LineWrapper::may_break_before(prev, c)` decides each place. It keeps the rule of GPUI (a break at a space before a word character, and before any other character that is not a space), adds a break between a character of Japanese or Chinese and a word character after it (`breaks_between_characters`: the Han ideographs, kana, Bopomofo, Yi, the CJK punctuation, and the full-width forms), and takes away each break before a character of `may_not_start_line` and after a character of `may_not_end_line`.
- `may_not_start_line`: the closing brackets and quotes (also `)`, `]`, `}`, ’, ”, »), the full stops, commas, colons, question and exclamation marks of CJK and of ASCII, the middle dot ・, the separator dot · (also right after a word: "어린이·청소년" of the Korean genre names of Readwyn), the prolonged sound mark ー, the iteration marks, the ellipses … and ‥, the small kana, and the marks that join the character before them (combining marks, the combining voiced sound marks of kana, the variation selectors, the zero width joiner). The rule applies to every script: a closing quote of English ("say “hi”") no longer starts a line either.
- `may_not_end_line`: the opening brackets and quotes (also `(`, `[`, `{`, ‘, “, «, and the low marks „ and ‚ that open a quote in German and Polish).
- “ and ‘ close a quote in German and Polish („Middlemarch“). Right after a word character, such a mark closes the word before it: `may_break_before` gives no break before it. An English opening mark follows a space, where the line still breaks. On 2026-12-15 the voice picker in German broke „Middlemarch“ before its closing mark. The test `test_wrap_line_german_quotes` checks it.
- Hangul is a word character (`is_space_separated_script_char`): Korean breaks at its spaces, and inside a word only if the word alone is wider than the line.
- A number or a word of Latin letters next to Japanese stays whole: the rule of GPUI gives no break between two word characters.

If no place fits, GPUI still breaks before the character that overflows, also before a character of `may_not_start_line`.

`wrap_line` of GPUI 0.2.2 did not update the character before the next one when it returned a boundary. After a break before "世" in "「世界」", the next character "界" thus saw "「" before it, and the rule took away the break before "界". The patch updates the character before the check of the width.

The changed files:

- `src/text_system/line_wrapper.rs`: `LineWrapper::may_break_before`, `breaks_between_characters`, `may_not_start_line`, `may_not_end_line`, the Hangul blocks in `is_space_separated_script_char`, and the call in `wrap_line`. The test `test_wrap_line_keeps_the_line_rules_of_chinese_japanese_and_korean` checks each rule, `test_wrap_line_no_line_starts_with_a_separator_dot` checks the separator dot, and `test_is_word_char` checks Hangul.
- `src/text_system/line_layout.rs`: the wrap of a shaped line (`compute_wrap_boundaries`) calls `LineWrapper::may_break_before`.

To run the tests: `cargo nextest run -p gpui --lib line_wrapper`.

## The change: a break after a hyphen

GPUI 0.2.2 makes the hyphen-minus a word character, so a line never breaks after it. A browser breaks a compound after its hyphen. On 2026-12-02 the first highlight of `BookHighlights.dc.html` broke as "…whose loving heart-" / "beats and sobs…", and the app moved "heart-beats" whole to the next line, about 55 px short of the end of the line.

The patch adds a break after a hyphen (the hyphen-minus `-` or the hyphen U+2010, `LineWrapper::is_hyphen`) before a letter (`char::is_alphabetic`) to `LineWrapper::may_break_before`. No break comes before a digit ("1990-1995"), a punctuation mark, or another hyphen. The hyphen-minus stays a word character: a line does not break before it. This is the rule of `ryn_text::line_break::breaks_after_hyphen` of Readwyn.

A hyphen between a Latin name or a number and a suffix of another script is not a place of a break. On 2026-12-15 the last slide of the introduction in Tamil broke "calibre-" / "இலிருந்து". `may_break_before` takes the character before the hyphen too (`before_prev`), and breaks after the hyphen only if that character and the letter after the hyphen are both characters of Latin text (`LineWrapper::is_latin_text`, the same rule as `ryn_text::line_break::is_latin_text`), or both not. Both wraps keep the character before the previous one for it.

The changed file: `src/text_system/line_wrapper.rs`, `LineWrapper::may_break_before`, `LineWrapper::is_hyphen`, and `LineWrapper::is_latin_text`. Both wraps use it: `wrap_line` and the wrap of a shaped line (`src/text_system/line_layout.rs`). The test `test_wrap_line_after_a_hyphen` checks it.

## The change: a parenthesis after a letter

GPUI 0.2.2 breaks a line before any character that is not a word character, also before "(" right after a letter. Korean writes a particle pair right after its word: "을(를)", "이(가)", "은(는)". On 2026-12-16 the Korean captures of Windows broke "“Middlemarch”을" / "(를) 제거하겠습니까?" and "3개이" / "(가) 전송됩니다.": Malgun Gothic made the line a little wider than the font of Linux, and the break before "(" was the last place that fit. The Latin plural "Transcript(s)" of the accessibility of a book has the same form.

The patch gives no break before "(" right after a letter (`char::is_alphabetic`) that is not a character of `breaks_between_characters`. The parenthesis stays with the word before it, as in `ryn_text::line_break` of Readwyn, which breaks Korean and Latin text only at a space. After a space, and after a Han character or a kana, a line still breaks before "(". A ")" never starts a line (`may_not_start_line`).

The changed file: `src/text_system/line_wrapper.rs`, `LineWrapper::may_break_before`. Both wraps use it: `wrap_line` and the wrap of a shaped line (`src/text_system/line_layout.rs`). The test `test_wrap_line_parenthesis_after_a_letter` checks it.

## The change: the first row of a `uniform_list` with a top padding

GPUI 0.2.2 places the rows of a `uniform_list` at twice its top padding: once in the padded bounds and once in the origin of the row. The first visible row counts the padding only once. A row that still showed by less than the top padding at the top of the list was not built, so it disappeared before it left the list.

The patch counts the padding twice for the first visible row (`src/elements/uniform_list.rs`). The padding itself stays doubled: the Notebook sets half of the distance that it wants (`crates/ryn-ui/src/window/notebook.rs`). The headless test `a_long_book_list_builds_only_the_rows_in_view` of `crates/ryn-ui-layout/tests/reading/notebook.rs` checks a row at the top edge.

## The change: a click hides the tooltip of its element

GPUI 0.2.2 hides a visible tooltip at a mouse down, but the next mouse move over the element shows it again after the delay of 500 ms. A click before the tooltip shows does not cancel it. A tooltip thus stayed over the popover or the menu that its button opened.

The patch adds the state `ActiveTooltip::Suppressed`. A mouse down on the hitbox of the element hides its tooltip, cancels a tooltip that waits to show, and sets this state. In this state, the element shows no tooltip. The first mouse move outside the hitbox ends the state, so that the next hover shows the tooltip again. A mouse down outside the element hides a tooltip that is not hoverable, as before. The handler of the mouse down runs in the capture phase too, so a button that stops the propagation of its mouse down also hides its tooltip.

The changed files:

- `src/elements/div.rs`: `ActiveTooltip::Suppressed`; the hitbox of the element as a new argument of `register_tooltip_mouse_handlers` and `handle_tooltip_mouse_move`; the mouse down and the mouse move of the tooltip. The tests `readwyn_tooltip_tests` check a click after the tooltip shows and a click before it shows.
- `src/elements/text.rs`: the hitbox of an `InteractiveText` for `register_tooltip_mouse_handlers`.

To run the tests of both changes: `cargo nextest run -p gpui --lib line_wrapper readwyn_tooltip`.

## The change: the text of a hovered element

GPUI 0.2.2 applies a hover style (`hover`, `group_hover`) only at the paint, because only the paint has the hitbox of the element. A text takes its colour from the text style at its layout, before the paint. So the text colour of a hover style never reached the text. On a hovered menu item, the background and the icons took the hover colours, and the label kept its colour of rest: dark text on the accent.

The patch keeps the hover of an element for the layout of the next frame:

- An element with an id and a hover style or a group remembers whether it was hovered at its last paint (`InteractiveElementState::hover_seen`). A mouse move updates the value before the next frame.
- The layout and the prepaint of the element apply the text colour of its hover style if the remembered value is true. A group gives its remembered value to the layout and the prepaint of its children (`LayoutHoverGroups`), so the text colour of the `group_hover` style of a child applies there too.
- The layout takes only the text colour. The other parts of a hover style still apply only at the paint, as before. If a hover changed the size of an element at the layout, the element could move away from the pointer and back at each frame.
- The layout sets the colour into the text style of the element (`text_colour_of`). It does not refine with the text style of the hover: that refine replaces the whole text style, so the second line of a hovered menu item lost its 12 px size and wrapped (found in a capture on 2026-11-28).
- If the paint finds another hover than the layout of its frame used (for example after a scroll under a pointer that did not move), the view draws again.

An element without an id has no state, so its own hover style still reaches only the paint. If the text of an element changes colour on hover, give the element an id, or put the text colour on a `group_hover` of a group that has an id.

The changed file: `src/elements/div.rs`. The test `readwyn_hover_text_tests` checks the colour that a text sees at its layout, its prepaint, and its paint, for the hover of its element and for the hover of its group.

To run the tests of the patch on Linux, for example in a work container: `cargo nextest run -p gpui --lib readwyn_hover readwyn_tooltip`.

## The change: a line layout outside the cache of the frame

GPUI 0.2.2 keeps each line that `WindowTextSystem::layout_line` lays out in the line layout cache of the current frame. The cache drops the line when the next frame after it ends. The reader counts the pages of the whole book between frames (`paginate_slice` in `crates/ryn-ui/src/reader/mod.rs`). With the cache, every line that the counting measured stayed in memory until the next frame, and the next frame can come seconds later.

The patch adds `WindowTextSystem::layout_line_uncached`. It lays out a line as `layout_line` does, with the platform text system, and keeps the line in no cache. The text measure of the reader (`GpuiMeasure` in `crates/ryn-ui/src/reader/canvas.rs`) uses it only between frames, and keeps the widths and the font metrics itself. In a frame, the measure uses `layout_line`: the paint of the same frame then finds the lines of the page in the cache.

The changed files:

- `src/text_system.rs`: `WindowTextSystem::layout_line_uncached`, and `WindowTextSystem::with_font_runs`, which `layout_line` and `layout_line_uncached` share.
- `src/text_system/line_layout.rs`: `LineLayoutCache::layout_line_uncached`.

## The change: glyphs in the atlas before their paint

GPUI 0.2.2 rasterizes a glyph into the sprite atlas only in `Window::paint_glyph`, so the first paint of a page with new glyphs rasterizes them in its frame. The patch adds `Window::prepare_glyphs`: it puts the glyphs of a shaped line into the atlas in each subpixel position (4 × 4 on macOS, 4 × 1 on Linux and Windows), and it paints nothing. A glyph that the atlas has costs one lookup. The reader prepares the pages next to its spread between frames.

The changed file: `src/window.rs`.

## The change: only the image formats that GPUI decodes

GPUI 0.2.2 takes `image` with its default features. These features add every format of `image`, also AVIF with the AV1 encoder `rav1e`, OpenEXR, HDR, QOI, TGA, and DDS. GPUI decodes only PNG, JPEG, WebP, GIF, BMP, and TIFF (`ImageFormat` of `src/platform.rs`). The other formats added about 5 MB of code to the app binary.

The patch takes `image` without its default features and with the six formats of `ImageFormat` (`Cargo.toml`). Each crate of Readwyn names the formats that it reads itself.

## The change: core-foundation 0.10 without a fixed patch version

GPUI 0.2.2 takes `core-foundation` as `=0.10.0` on macOS. `nusb` 0.2.5, the USB library of `mtp-rs` (`crates/ryn-mtp`, the MTP e-readers), needs `^0.10.1`. Cargo resolves the dependencies of every system in one `Cargo.lock`, so no version satisfied both. The patch takes `0.10` (`Cargo.toml`), and the workspace builds `core-foundation` 0.10.1. Version 0.10.1 is a patch release of 0.10.0 with the same API.

## The change: one build of naga

On Linux, the build script of GPUI checks the WGSL shaders with `naga` (the feature `wgsl-in`). The app also takes `naga` through wgpu of `ryn-render3d`, whose Vulkan backend adds the feature `spv-out`. Cargo builds a crate once only if the build script and the program take it with the same features, so a build of the app built `naga` twice (2026-12-04). The patch gives the build dependency `spv-out` too (`Cargo.toml`). The build script does not use it.

## The change: the shaders without debug line tables

GPUI 0.2.2 compiles `src/platform/mac/shaders.metal` with `-gline-tables-only`, and the app embeds the metallib. The patch removes the flag in `build.rs`: the metallib has no debug line tables. On 2026-11-16 the code of the shaders was the same with and without the flag (`metal-opt -strip-debug -S` of both `.air` files gave the same instructions), and the `.air` file was 108,512 bytes instead of 129,648 bytes. A GPU capture in Xcode then shows no source lines of these shaders.

## The change: the shaders of Windows in a build on Linux

GPUI 0.2.2 compiles the HLSL shaders of Windows with `fxc.exe` in `build.rs`, for a build without debug assertions, and the renderer includes the bytes (`shaders_bytes.rs` in `OUT_DIR`). The build script does this only when it runs on Windows: `#[cfg(target_os = "windows")]` in a build script tests the system that builds, not the target. A release build for Windows on Linux then found no `shaders_bytes.rs` and did not compile, and `fxc.exe` does not run on Linux.

The patch keeps the output of `fxc.exe` in `src/platform/windows/shaders_dxbc.rs`. Its first line holds the FNV-1a hash of 64 bits of `shaders.hlsl`, `color_text_raster.hlsl`, and `alpha_correction.hlsl`, without carriage returns. For the target Windows (`CARGO_CFG_TARGET_OS`), `build.rs` does this:

- If `GPUI_FXC_HEADERS` names a folder, on any system, it calls no `fxc.exe`. It takes the header that `fxc.exe /Fh` wrote for each entry point from that folder (`quad_vs.h`, `quad_ps.h`, and so on to `emoji_rasterization_ps.h`), makes `shaders_bytes.rs` from them with `generate_rust_binding` of GPUI, puts the hash line first, and fails if the result is not `shaders_dxbc.rs`. Its error names the result in `OUT_DIR`. If a header is missing, the error names it.
- Else, on Windows, it compiles with `fxc.exe` as before, into the headers in `OUT_DIR`, and goes on as with `GPUI_FXC_HEADERS`.
- Else, on another system, it fails if the hash line of `shaders_dxbc.rs` is not the hash of the HLSL files of the tree. Otherwise it writes the file to `OUT_DIR/shaders_bytes.rs`.

`build_fxc.rs` holds the HLSL files, the entry points of each module, the arguments of `fxc.exe` for each entry point (those of `compile_shader_impl` of GPUI 0.2.2), and the text of the error that names the file to copy. `build.rs` includes it, and so does the driver of the Windows VMs (`tools/windows-driver`): the two make the same calls of `fxc.exe`.

After a change of an HLSL file, run `tools/readwyn-windows shaders`. The Windows VMs have no Windows SDK. The work container downloads `fxc.exe` and `d3dcompiler_47.dll` from the NuGet package `Microsoft.Windows.SDK.CPP`, pinned by SHA-256. A Windows VM checks that Microsoft signed the two files, and runs `fxc.exe` for each entry point on the HLSL files of the tree. The release build of GPUI in the container takes the headers through `GPUI_FXC_HEADERS`, and the driver copies the file that its error names to `src/platform/windows/shaders_dxbc.rs`. Then `tools/readwyn-windows build --release -p gpui` builds without an error. On 2026-12-01, two release builds in the build VM gave the same bytes, and `readwyn.exe` of a release build on Linux drew the library window in a test VM.

The changed files: `build.rs`, `build_fxc.rs` (new), `src/platform/windows/shaders_dxbc.rs` (new).

## The change: a tree for screen readers

GPUI 0.2.2 gives a screen reader nothing: VoiceOver and Orca find only the window. The patch builds an accessibility tree with AccessKit (`accesskit` 0.25, MIT or Apache-2.0) and gives it to the adapter of the platform: `accesskit_macos` on macOS, `accesskit_unix` (AT-SPI over D-Bus) on Linux, `accesskit_windows` (UI Automation) on Windows. `docs/information/accessibility.md`, "Each new control: role, name, and state", gives the rules of Readwyn for a node.

- An element tells a screen reader what it is with `InteractiveElement::a11y(A11y)`: its role, its name, its value, and its state (`src/a11y.rs`). `a11y_hidden()` hides an element and everything in it.
- Each text element (`StyledText`, `&str`, `SharedString`) is a label node with its text, without the hair spaces of the letter spacing.
- A label node (`Role::Label`) with a name and no value gives its name as its value too. AccessKit and AT-SPI name a label node from its value, not from its label, so a label node made with `A11y::labeled(Role::Label, text)` was silent for Orca. The test `a_label_gives_its_text_as_its_value` checks it.
- An element with an id and a click listener and no `a11y` is a button. A button, a check box, a link, and a menu item without a name take the text in them as their name.
- After the paint, a pass names the controls (`src/a11y_names.rs`): a button whose only control is a toggle becomes that toggle, and a control without a name takes its own text, else the text before it (at most 4 levels up).
- The same pass gives each item of a menu (`MenuItem`, `MenuItemCheckBox`, `MenuItemRadio`) without a place its place among the items of its menu, and the menu the count of its items. A menu without a name takes its first text outside its items: its heading. Orca counted the children of the parent of an item, also the heading and the rules, and said "2 of 5" for the first of 4 items. The test `a_menu_takes_its_heading_and_its_items_their_place` checks it.
- A focusable element is a node, so that the screen reader follows the focus. The id of a node comes from the key of its element, else from its focus handle, else from its place under its parent. A node of a focus handle therefore keeps its id when the nodes before it change: a new id of the focused node makes VoiceOver speak that element again.
- A custom element adds its nodes with `Window::a11y_begin`, `Window::a11y_end`, `Window::a11y_text`, and `Window::a11y_text_run`. A text run is one line of a document, with the place of each character, so that a screen reader reads it by line, word, and character.
- `Window::a11y_begin_focused` starts the node of a custom element that a focus handle names: while the handle has the focus, the screen reader is on that node (the page of the reader).
- A custom element can group the lines of a document under nodes of their own: a heading, a list and its items, a table with its rows and cells, a passage in another language (the page of the reader). A text run finds its document through the nodes that hold it, so the caret and the selection stay those of the document. The test `a_run_in_a_heading_of_a_document_gives_the_document_its_caret` checks it.
- `A11y::language` gives a node a language (a BCP 47 tag). AccessKit gives it to the nodes in it. `A11y::table_size` gives a table its rows and columns, and `A11y::table_cell` gives a row or a cell its place (from 0). `A11y::plain` gives an element no click action: a heading, a list item, or a cell of a document. `A11y::position` counts from 1, and AccessKit from 0: GPUI gives AccessKit the index minus 1.
- A document gives its caret and its selection to the screen reader. `A11yTextRun::selected` gives the selected characters of a run, and the document selects from the first selected run to the last. A document without a selected run has its caret at the start of its first run: Orca reads on from the caret (Say All).
- Each text run has a text direction (`TextDirection::LeftToRight`, or `RightToLeft` if its first strong character is of a right-to-left script; then each character is measured from the right edge of the run). AccessKit gives no box of a character without a direction: before this, `Text.GetCharacterExtents` of a page gave -1 on Linux, and the flat review of Orca saw only the name "Page". The test `a_text_run_has_its_direction_its_words_and_the_places_of_its_characters` checks it.
- On macOS, each text run of a document is in a label of its own line: VoiceOver reads the children of a group, and `accesskit_macos` shows a document as a group and hides its text runs. The document finds its runs through the labels, so its text, its caret, and its selection stay the same. A text field is no group: `accesskit_macos` gives VoiceOver its text from its runs, so the runs of a text field stay its children on macOS too. The test `a_run_of_a_text_field_is_its_child` and the test `a_text_field_gives_its_text_and_its_caret` of `crates/ryn-ui-layout/tests/checks/accessibility.rs` check it.
- The paint of a frame collects the tree only while an assistive technology uses it (`Window::a11y_collecting`). Without one, the paint does no more work than before. The window sends the adapter only the nodes that changed (`A11ySent`).
- On macOS, the view of the window answers `accessibilityChildren`, `accessibilityFocusedUIElement`, and `accessibilityHitTest:` with the adapter. The first question activates the tree and draws a frame. The adapter of macOS never deactivates.
- On Linux, the adapter activates the tree while the accessibility bus is on, and deactivates it after. The adapter runs on a thread of its own, and an X11 window gets no frame request while nothing changes or while it is hidden. So a request of the adapter wakes a task of the main thread (`A11yShared::set_waker`), which answers it and draws one frame.
- On Windows, the window answers `WM_GETOBJECT` with the adapter (`accesskit_windows::Adapter::handle_wm_getobject`). The adapter ignores a question for an object other than the client area, and that question goes to `DefWindowProcW`. The first question for the client area activates the tree: the adapter gives UI Automation a placeholder root, and the window sends the whole tree with its next frame. The adapter of Windows never deactivates.
- On Windows, `WM_GETOBJECT` runs on the main thread, but UI Automation calls the providers of the nodes, and so the action handler, on threads of its own. An idle window gets no frame request ("The change: pause the frame requests of an idle window"). So Windows uses the waker of Linux: a request wakes a task of the main thread, which answers it and draws one frame.
- On Windows, the adapter is in a cell of its own (`a11y` of `WindowsWindowInner`), not in `state`. The adapter answers `WM_GETOBJECT` and raises the events of an update (`QueuedEvents::raise`) after the borrow of the cell ends: UI Automation can send a nested `WM_GETOBJECT` during each of the two calls. The adapter takes `HWND`, `WPARAM`, and `LPARAM` of the `windows` crate 0.62, and GPUI uses 0.61: the values go through their raw values.
- On Windows, the window tells the adapter whether it has the focus of the system from the change of its active state (`WM_ACTIVATE`), as on the other systems.
- On X11, a key grab of another client sends the focused window FocusOut and FocusIn with the modes Grab and Ungrab. Orca grabs its own keys (the number pad, the Orca key), so each of them made the window inactive for a moment: Orca then had no active window, said nothing for the focus changes of the app, and let its own keys through to the app (`KP_Enter` pressed the focused button). The window ignores a FocusIn or FocusOut of a grab, and one with the detail Pointer, as GTK does (`focus_changes_window` in `src/platform/linux/x11/event.rs`, with its test).
- On X11, the AT-SPI device of Orca (`libatspi`) sets its key grabs on the window that has the input focus, and it looks for that window again only at an AT-SPI `window:activate` or `window:deactivate`, at a FocusIn of the root window, and at the Orca key. A move of the focus from one top-level window to another sends the root window no FocusIn. AccessKit sends `window:activate` only when the focus changes while the tree is active, and the first window of the app has the focus before Orca asks for its tree. So the grabs stayed on the window that had the focus before the app, Orca saw its keys but did not hold them, and `KP_Enter` (where am I) also pressed the focused button, until the first Orca key or the first other window. The adapter now gets the first tree without the focus and the focus after it, and so sends `window:activate` (`WindowFocus` in `src/platform/linux/a11y.rs`, with its tests). The logs of Orca of the robot users show it: no task had a `window:activate` of the library window at its start, and `KP_Enter` reached the app only before the first `window:activate` or Orca key of the task (run 4: details-07, first-run-08, other-devices-02, other-devices-03).
- On X11, the window gives the adapter its place on the screen at each ConfigureNotify (`window_place` in `src/platform/linux/a11y.rs`, with its test, and `place_on_screen` in `src/platform/linux/x11/window.rs`). Before this, `Component.GetExtents` answered with positions in the window when a tool asked for positions on the screen. A click of a tool on a small control then missed it. Wayland does not tell a window its place.
- On X11, libxcb reads each event that arrives while the client waits for a reply into its own queue, and the socket of the connection is then not readable. GPUI 0.2.2 handles the X events only when the socket is readable, so such an event waited for the next X event. In some tasks of the robot users, the FocusIn of the library window came during a frame at the start: the window became active, and Orca said "Readwyn frame", only at the first key of the robot, more than a minute later (run 5: devices-06 and devices-10). After each dispatch of its event loop, the X11 client now handles the events of the queue (`X11Client::run` in `src/platform/linux/x11/client.rs`). No unit test checks it: it needs an X server. The check is the start of the tasks of the robot users: Orca says "Readwyn frame" before the first key.
- An action of the screen reader runs at the next frame: a click is a mouse move, a mouse down, and a mouse up at a point of the node (the next item); focus focuses its handle; increment and decrement press → and ←, or ← and → on a slider whose greater values are at the left (`A11y::grows_left`); scroll up and down scroll the wheel by 3 lines.
- A click of the screen reader does what a click of the mouse on the control does. A control is an element with a node that takes a click, a mouse down, or a mouse up. A custom element (not a `div`) that takes the mouse itself records its hitbox as a control (`Window::a11y_control_hitbox`, `A11yFrame::custom_control`): the resize edges of a window without a frame (`edges` in `crates/ryn-ui/src/chrome.rs`). Before, a press clicked through such an element, or clicked a resize edge over the middle of a control behind a sheet and resized the window. The paint gives each node with a hitbox its hitbox, the hitboxes of the scroll containers around it, and whether it is a control (`A11yFrame::set_hitbox`, `A11yFrame::enter_scroll`), and each node its parent (`A11yFrame::is_inside`). The click goes to a point of the node, from the middle to the edges (`Window::a11y_click_point`): first a point where the hit test of the frame reaches the hitbox of the node before the hitbox of any other control. If no point is such, a point where it reaches the hitbox of the node before the hitbox of a control in the node: a control over the node that is not in it does not stop a click of the mouse, and the click there does what a click of the mouse does (in the Notebook, the page link of a row at rest is over its clear "Delete highlight"). A point on a control in the node (a button of a card), out of sight, or under an element that blocks the mouse (`occlude`) never counts. A node without a hitbox of its own takes the click at its middle. If no point counts, and the mouse reaches a scroll container of the node at a point of its part in sight (`Window::a11y_scroll_reached`), each scroll container that holds the node scrolls it into sight, as for the focus after Tab, and the click comes when a frame scrolls no more (`Window::revealing_click`, `Window::revealing`, `Window::draw`). If no point counts after the scroll, or the mouse reaches no scroll container of the node, the press clicks the middle of the node as a click of the mouse there does, if the middle is in sight and the top element there is a layer that blocks the mouse, has no action of its own in the tree, and is no control in the node (`Window::a11y_blocked_middle`, `A11yFrame::pressable`): a menu backdrop (no node) or the scrim of a sheet (a group) takes the click, and closes the menu or the sheet. With a menu open, a press of the button of the menu thus closes the menu. A control or another element on top at the middle (a menu item, a field of a sheet, a toast with an action, a resize edge) gets no click, because its action is not the action of the node, and a middle out of sight (a control under the edge of the page behind a sheet) gets none either: then the press does nothing. The points of the node are in the space of the hitboxes, for the hit test and for the click: the bounds of a node add the move of a moved part of the tree (`Window::a11y_begin_moved`), and its hitbox does not. The focus does not move before the click. The presses wait in the order that the screen reader sent them (`Window::reveal_click`, `Window::a11y_run_presses`): a later press never clicks before an earlier one that waits for its scroll, because a press can depend on the one before it. Before, the click went to the middle. The press did nothing if the middle was out of sight or under an element that blocks the mouse, and it did the action of a control in the node if the middle was on it. `AXPress` on "Add to shelf" under the lower edge of the book page in the macOS window of the journeys (974 × 680) left the menu closed and the focus on "Continue reading" (the journey `kindle-sync`, 2026-12-20). A click at the middle of that control in sight goes to the toast "Applied 2 changes from Kindle." over it. `AXPress` on the tile "The Quiet Harbour", with its middle under the lower edge of the library grid, did not open the book (the journey `home-seed`, 2026-12-20). These tests check it: `a_press_of_its_open_menu_button_closes_the_menu` of `crates/ryn-ui-layout/tests/checks/menus.rs`, `a_press_of_the_screen_reader_on_a_control_out_of_sight_presses_it` and `a_press_of_the_screen_reader_on_a_control_out_of_sight_behind_a_sheet_does_nothing` of `crates/ryn-ui-layout/tests/reading/book.rs`, `a_press_of_the_screen_reader_on_a_tile_half_out_of_sight_opens_the_book` of `crates/ryn-ui-layout/tests/checks/library.rs`, `a_press_of_delete_on_a_row_at_rest_deletes_the_highlight_and_other_presses_do_not` of `crates/ryn-ui-layout/tests/reading/notebook.rs`, and `a_press_clicks_the_control_and_not_a_control_in_it`, `a_press_does_nothing_if_only_a_control_in_the_control_is_in_reach`, `the_presses_of_one_batch_click_in_their_order`, `a_press_never_resizes_the_window_at_an_edge_over_the_control`, and `a_press_does_not_click_through_a_control_of_a_custom_element` of `crates/ryn-ui-layout/tests/checks/screen_reader_press.rs`.
- The root node is the window. Its transform is the scale factor of the window: AccessKit takes physical pixels.
- A deferred element (`deferred`) paints after the rest of the frame. Its nodes are children of the innermost dialog (`Dialog`, `AlertDialog`) that holds the place of its `Deferred`, else of the root. A menu that a control of a dialog opens is thus in the dialog: when the menu of a field of a smart shelf closed at the root, Orca entered the dialog again and read "New smart shelf dialog", its text, and its description before the button (the robot users, finding-08 of run 7). The paint of `Deferred` records the dialog in its deferred draw (`Window::a11y_defer_place`, `A11yFrame::deferred_place`), and the paint of the deferred draws starts there (`A11yFrame::to_place`). The nodes go to the end of the children of the dialog. A dialog in a moved node (`Window::a11y_begin_moved`) or in a part that the frame keeps (`Window::a11y_cached`) gives the root. A deferred element outside a dialog (the panel Filter, the menus of the toolbar) stays at the root. The tests `a_deferred_menu_of_a_dialog_is_in_the_dialog` and `a_deferred_element_of_a_kept_dialog_is_at_the_root`, and `crates/ryn-ui-layout/tests/checks/menus.rs`, check it.
- A menu of a dialog that closes with the focus in it stays in the dialog for the adapter for a while (`A11Y_LINGER`, 1.5 s): the frame no longer has it, but the update that moves the focus to the control keeps the closed menu as the last child of the dialog, and a later update sends the dialog without it. Orca 46 handles the focus event about 90 ms after the frame, and takes a focus that is gone by then as no focus: it then says every ancestor of the new focus, so with the menu gone at once it said "Readwyn" and "New smart shelf dialog" with the text of the dialog before the field button (dialog-menu-outside-dialog of the replays r12, also after the menu was in the dialog). With the item still there, the dialog is the ancestor that the item and the button share, and Orca says only the button. The closed menu leaves earlier if the frame gives one of its nodes again (the menu opens again), if the dialog leaves, or with a full tree. A closed menu at the root does not stay, nor does any other control that leaves with the focus: there Orca says the window before the control, as before. `A11ySent::update_at` keeps it (`Linger`, `closed_menu`, `send_parent`), `Window::draw` asks for a frame when the time is over, and `Window::a11y_lingering` gives it, for tests; `Window::a11y_nodes` gives the frame without it. The tests `a_closed_menu_of_a_dialog_stays_in_the_dialog_after_the_focus_left_it` and `a_closed_menu_leaves_when_it_opens_again_and_a_root_menu_does_not_stay`, and `crates/ryn-ui-layout/tests/checks/menus.rs`, check it.
- On macOS the runs of one line do not name each other: each run is in a label of its own, and when VoiceOver asks a label for its lines (`accessibilityRangeForLine:`), AccessKit follows `next_on_line` into the run of another label and panics in `relative_index_path` of `accesskit_consumer` ("called `Option::unwrap()` on a `None` value"). VoiceOver reads the labels one by one anyway. On 2026-11-20 its read-all ended the app at the first line with a link.
- On macOS a line in a cell of a table (`Cell`, `GridCell`, `ColumnHeader`, `RowHeader`) is a label with its run, as each other line, and the cell has no name. The page of the reader is web content for VoiceOver (`vendor/accesskit_macos/READWYN.md`, "The rotor"), and VoiceOver reads a cell of web content by its children: a cell with the text of its runs as its name and no label said "Day blank". (While the page was a group, a cell with a label read twice, "Day cell" and "Day", so the cell then held its runs with their text as its name.) The test `a_line_in_a_cell_is_a_line_of_the_cell` checks it.
- A line of a document can be more than one run: the run before a link, the run of the link in a node of the role `Link`, and the run after it. `A11yTextRun::next_on_line` tells that the next run goes on with the same line, and the frame gives the two runs `next_on_line` and `previous_on_line` of AccessKit: a screen reader reads them as one line. The test `the_runs_of_one_line_name_each_other` checks it.
- A document can hold the text of a whole chapter (`docs/information/reader.md`, "The page for a screen reader"). These parts make that work:
  - `A11y::key` and `A11yTextRun::key` give a node a stable id from a key: the id does not depend on the place of the node in the tree. A page turn moves a line from a page outside the window to the page that shows, and the screen reader stays on its node. On macOS the label of the line takes its id from the same key.
  - `Window::a11y_cached(key, stamp, give)` gives the nodes of a part of the tree once and keeps them (`A11yCache` of the window). The next frames give the part again without a call of `give` while the stamp stays, and the update of the adapter compares none of its nodes (`A11ySent::update`). A part that a frame does not give leaves the cache. The cache is empty while no assistive technology uses the tree.
  - `Window::a11y_on_reach` gives a document a handler. When a screen reader asks to scroll a run with a key into view (`Action::ScrollIntoView`: VoiceOver while it reads, `ScrollSubstringTo` of AT-SPI), or puts the caret or the selection of the document in such a run (`Action::SetTextSelection`), the handler gets the key of the run, the character, and whether the screen reader moved its caret (`A11yReach`). A run with a key, and its label on macOS, has the action `ScrollIntoView`: AccessKit then gives VoiceOver `AXScrollToVisible`.
  - Each node between a document and a run with a key (a heading, a link, a list, a table and its cells, a formula) takes the key of its first run with a key, and the action `ScrollIntoView`; the document itself does not. `A11y::reach(key)` gives the key and the action to a node in a document without runs of its own (an image of the reader). VoiceOver scrolls into view the item that its rotor, "find next heading", or "find next image" chose, and the handler of the document gets the key, as for a run.
  - `Window::a11y_reads_on_from(key)` gives the document the run with the key as the place where a screen reader reads on (`flow_to` of AccessKit), and the caret stays. Only the AT-SPI adapter reads the property (`vendor/accesskit_atspi_common/READWYN.md`, "Orca reads on from the page that shows").
  - `Window::a11y_cursor_goes_to(key)` gives the document the run, or the node of `A11y::reach` (a picture), with the key as the place for the cursor of VoiceOver (`details` of AccessKit), and the caret stays. Only the macOS adapter reads the property (`vendor/accesskit_macos/READWYN.md`, "The cursor of VoiceOver").
  - The tests `the_place_to_read_on_from_moves_no_caret`, `the_place_for_the_cursor_is_the_node_of_its_key`, `a_run_with_a_key_keeps_its_id_when_the_nodes_around_it_change`, `the_caret_goes_to_the_run_of_its_key`, `a_moved_node_has_a_translation`, and `a_kept_part_is_given_again_and_sends_nothing` check them.

The changed files:

- `Cargo.toml`: `accesskit`, `accesskit_macos` (macOS), `accesskit_unix` (Linux), and `accesskit_windows` 0.35.2 (Windows). Readwyn patches `accesskit_macos` (`vendor/accesskit_macos/READWYN.md`) and `accesskit_atspi_common` (`vendor/accesskit_atspi_common/READWYN.md`).
- `src/a11y.rs` (new): `A11y`, `A11yNumber`, `A11yTextRun`, `A11yShared`, the frame of the tree (`A11yFrame`), and the update of the adapter (`A11ySent`), with the closed menu of a dialog that stays for a while (`Linger`). It has unit tests. The headless tests of `crates/ryn-ui-layout/tests/checks/accessibility.rs` check the same rules through the workspace.
- `src/window/a11y_window.rs` (new): the methods of `Window` for the tree, the actions, the zoom, and the visible focus.
- `src/window.rs`: the fields of the tree, its collection in `Window::draw`, the deferred draws in their dialog or at the root of the tree (`DeferredDraw::a11y_place`), the frame at the end of the time of a closed menu (`A11Y_LINGER`), the work of the adapter at each frame request, and the waker of the main thread (Linux and Windows).
- `src/elements/div.rs`: `a11y`, `a11y_hidden`, and the node of each element in `Interactivity::paint`.
- `src/elements/text.rs`: the label of each text in `TextLayout::paint`.
- `src/elements/deferred.rs`: the prepaint of `Deferred` keeps the index of its deferred draw, and its paint records the dialog of its place in it.
- `src/platform.rs`: `PlatformWindow::a11y_install`, `a11y_update`, and `a11y_window_focus`, with defaults that do nothing.
- `src/platform/mac/a11y.rs` (new) and `src/platform/mac/window.rs`: the adapter and the three methods of the view.
- `src/platform/linux/x11/client.rs`: the events of the queue of libxcb after each dispatch of the event loop (`X11Client::run`).
- `src/platform/linux/a11y.rs` (new), `src/platform/linux/wayland/window.rs`, and `src/platform/linux/x11/window.rs`: the adapter in a cell of its own (`a11y` of the state of the window), not in `Callbacks`. The adapter can call the window back while the window runs a callback, for example when Orca already runs as the window opens: one shared cell panicked with "already borrowed".
- `src/platform/windows/a11y.rs` (new), `src/platform/windows.rs`, `src/platform/windows/window.rs`, and `src/platform/windows/events.rs`: the adapter in a cell of its own (`a11y` of `WindowsWindowInner`), the three methods of `PlatformWindow`, and the answer to `WM_GETOBJECT`.

To run the unit tests: `cargo nextest run -p gpui --lib a11y`.

### The search of the rotor

On macOS, the view of the window (`GPUIView`) and the window (`GPUIWindow`, `GPUIPanel`) also answer `accessibilityParameterizedAttributeNames` and `accessibilityAttributeValue:forParameter:`. They add the search of the rotor of VoiceOver (`AXUIElementsForSearchPredicate`, `AXUIElementCountForSearchPredicate`) to the names of their AppKit class, and answer it with the adapter, over the whole tree (`vendor/accesskit_macos/READWYN.md`, "The search of the rotor"). Each other parameterized attribute goes to `NSView` or `NSWindow`. In a debug build with `RYN_AX_LOG`, the view and the window write each other parameterized attribute that a client asks to the log (`Adapter::log_parameterized`). A window whose state is not set yet gives no answer. The files: `src/platform/mac/a11y.rs` (`parameterized_names`, `is_search`, `search`) and `src/platform/mac/window.rs` (the four functions at the end, and their `add_method`).

## The change: Tab reaches every control

GPUI 0.2.2 moves the focus with Tab only through elements that call `tab_index`, and only if the app binds Tab. A click on a focusable element moves the focus to it.

- An element with an id and a click listener is a tab stop, unless it calls `InteractiveElement::no_tab()`. A click does not move the focus to such an element, as with the buttons of macOS.
- An element with a click listener that tracks a focus handle of the app is a tab stop too, also if the handle is not one: the default button of an alert, the main button of a panel.
- Tab and Shift-Tab move the focus forward and back, unless a key binding or a key listener takes the key (`Window::finish_dispatch_key_event`).
- Return or Space presses the focused control on the key down, after the key bindings: a bound Return, for example the default button of a sheet, wins. The key up presses nothing. GPUI 0.2.2 pressed on the key up, so a bound Return pressed two buttons.
- `InteractiveElement::tab_trap()`: the tab stops that the paint inserted before the element leave the tab order, so Tab stays in a modal sheet (`TabStopMap::trap`).
- A trap that opens takes the focus: a focus handle of the app or a text field in it first, else its first tab stop. A control that the paint draws after the trap (a toast over an alert) gets no first focus and keeps none, but Tab reaches it: with the focus on "Eject device" of a toast, Return ejected the device and did not answer the alert. The frame keeps the tab stops that the paint of the element made (`TabTrap::inside`), so a deferred child of the trap is not in it. The test `return_in_the_remove_alert_under_the_toast_of_a_send_removes_the_book_and_ejects_nothing` of `crates/ryn-ui-layout/tests/checks/toast.rs` checks it. When it closes, the focus goes back to the element that had it before (`Window::settle_traps`), unless the app moved the focus to an element outside the trap as it closed it: that focus stays (the end of the first run gives the focus to the search of the library). `settle_traps` runs at the end of a draw, where `Window::refresh` does nothing: it marks the window dirty itself (`redraw_after_draw`), so the next frame shows the moved focus, its ring, and the focus of the screen reader at once. Before this, they showed only at the next input. The test `the_reference_has_the_focus_of_the_screen_reader_at_once_after_escape` of `crates/ryn-ui-layout/tests/checks/accessibility.rs` checks it. `settle_traps` runs on the frame that the window just drew, before the tree of that frame goes to the adapter, not after the swap of the frames: the frame in which a menu or a sheet closed sent the screen reader the focus on the window, because the focused item was gone, and the focus came back to the control only with the next frame. Orca said "Readwyn frame." before the control after each closed menu, and a sheet that opened sent a node without a name first. The test `a_menu_that_closes_gives_the_focus_back_without_the_window_between` of `crates/ryn-ui-layout/tests/checks/menus.rs` and the test `the_remove_alert_takes_the_focus_in_one_move` of `crates/ryn-ui-layout/tests/checks/widgets.rs` check it.
- If a control with the focus goes away, the focus never goes to another control: the next Return or a typed letter would act on something that the person did not choose. `Window::leave_gone_control`, called by `settle_traps`, does this if the last frame drew the control and this frame does not. If a trap is open, the element of the trap takes the focus (`TabTrap::focus`: the handle that the element tracks, else one that `tab_trap` makes). Else the nearest element around the control that remains takes it, and then the home of the focus applies. A screen reader says the name of the dialog. A focus on an element that no frame drew yet stays.
- After that, Tab goes on from the place of the control: to the next tab stop that remains, and Shift-Tab to the one before (`FocusPlace`). If the control was outside the trap (a toast over an alert), both go to the tab stop of the trap that had the focus last (`OpenTrap::inside`).
- `Window::focus_open_trap()` does the same for the app, before it takes away a focused control over an open trap, for example "Dismiss" of a toast over an alert.
- A row that an action can remove needs an id of its content, not of its place. With the place as the id, the next row takes the id of the removed one, and its button has the focus.
- A focus that the app holds on an item of `list` or `uniform_list` stays while the item is out of sight (`Frame::focus_in_list`). The keys then go to the nearest element around the item (`Window::out_of_sight`), so the arrow keys go on from the item, and the actions of the window work.
- A repeat of a held Return or Space does nothing if the press moved the focus, or if another window got the press (`Window::repeat_does_nothing`). A repeat of Return does nothing at all, except in an element whose key context asks for it (`RETURN_REPEATS`): a text area, where this Return breaks a line, and the find bar of the reader, where it goes to the next match. Without the rule, a held Return in "Add author" added the name and then merged the books. This is also true for a key binding and for the submit of a text field. A repeat of Space on the same element still types a space or turns the page; GPUI presses no button for a repeat. X11 gives `KeyDownEvent::is_held` for this: the client asks for `DETECTABLE_AUTO_REPEAT`, so a repeat has no release, and a press of the key that is down is a repeat (`HeldKey` in `src/platform/linux/x11/event.rs`). `note_held_key` reads each event before the input method gets it: ibus gives a press back later, when its key can be up. GPUI 0.2.2 dropped a release less than 20 ms before the next press of the same key. The client does not: a fast second press was lost. Another app can get the release, for example during the key grab of a screen reader. Thus the client reads the keys that are down from the `KeymapNotify` that follows each `FocusIn`.
- The tests of these rules are in `crates/ryn-ui-layout/tests/checks/focus_after_remove.rs`, `held_return.rs`, `toast_over_alert.rs`, and `library_search.rs`, and in `crates/ryn-ui-layout/tests/reading/reader_highlight_undo.rs`.
- `InteractiveElement::first_focus()`: a trap that opens takes the focus to this element when the trap holds no focus handle of the app and no text field. The chosen item of a menu asks for it (`ui::menu`), so a menu opens on the choice that is on. The frame keeps these stops in `Frame::first_focus_ids`.
- `Window::set_focus_home(home, nowhere)`: the app names the home of the focus as it renders a frame. At the end of the frame (`Window::settle_traps`), while no trap is open, a focus that is nowhere or on a handle of `nowhere` goes to `home`, if `home` is a tab stop of the frame. The library window gives the search of the library, or "Add books" of the welcome, with the root of the window as `nowhere`: a sheet that closed without a control to give the focus back to left the focus on the window alone, Orca said only "Readwyn frame", and the actions of the window (Ctrl+1) did nothing, because a key without a focused element reaches only the root of the window.
- After Tab, Shift-Tab, or an arrow key, Home, or End of a menu moves the focus (`Window::focus_next`, `Window::focus_prev`, `Window::focus_first`, `Window::focus_last`), no hover style shows until the pointer moves (`Window::pointer_rests`): the focused control is the one highlight, also under a pointer that rests on another item of a menu.
- `InteractiveElement::trap_focus_first()`: a tab trap that opens gives the focus to this tab stop before its first one (it is not in `Frame::auto_focus_ids`, which `settle_traps` passes over). The chosen item of a menu uses it.
- After such a move, each scroll container that holds the focused element scrolls it into sight, with 12 px around it for the focus ring (`Window::reveal_focus`, `Interactivity::reveal`). The focused element gives its bounds in the paint (`Frame::focused_bounds`), and the scroll container reads them after the paint of its children. A scroll that moved asks for another frame (`Frame::revealed`), so that an outer scroll container moves it too; the first frame that moves nothing ends the reveal (`Window::revealing`). An element taller than its container shows its top. The test `tab_scrolls_the_focused_control_into_view` of `crates/ryn-ui-layout/tests/checks/settings_tabs.rs` checks it.
- `StatefulInteractiveElement::on_focus_within(listener)` hears true when the focus goes into the element and false when it leaves, as `on_hover` hears the pointer. The listener runs after the paint (`Window::defer`).
- A custom element makes a part of it a tab stop with `Window::insert_tab_stop(handle)` in its paint, and `Window::set_focus_handle(handle, cx)` in its prepaint, so that the keys go to the element while the handle has the focus. `Window::paint_focus_ring(bounds, radius, cx)` paints the ring of such a part as the window paints it for a control: over everything, at the end of the frame, and only while the focus is visible. The page of the reader makes each of its links a stop this way.
- `Window::focus_visible()` is true after Tab or Shift-Tab, until the next click. `Window::set_focus_visible` sets it for a focus that the app moves for the keyboard. The global `FocusRing` gives the colour, the width, and the gap of the focus ring. The window paints the ring of the focused tab stop over everything else, at the end of the frame, within the clip of the control widened by the ring. An element with its own `focus_visible(|style| ...)` gets that style instead of the ring.

The changed files:

- `src/elements/div.rs`: `no_tab`, `tab_trap`, `focus_visible`, the automatic tab stop, the mouse down without focus, the keyboard press on the key down, the request of the ring, `reveal`, `trap_focus_first`, and the hover styles that wait for the pointer.
- `src/window.rs`: `Frame::focus_rings` and their paint, `focus_visible`, `reveal_focus`, `pointer_rests`, `Frame::focused_bounds` and `Frame::revealed`, and Tab in `finish_dispatch_key_event`.
- `src/tab_stop.rs`: `TabStopMap::trap`, `contains`, `contains_in`, `stop`, `beside`, and `first_preferring`, and `TabTrap`, with the unit test `a_trap_keeps_only_the_stops_after_it`.
- `src/window/a11y_window.rs`: `settle_traps` (the first focus of a trap and the home of the focus), `leave_gone_control`, `prepaint_list_item`, `repeat_does_nothing`, `trap_open`, `focus_open_trap`, and `set_focus_home`. `src/window.rs`: `Frame::first_focus_ids`, `Frame::focus_home`, and `Frame::focus_in_list`. `src/elements/list.rs` and `src/elements/uniform_list.rs`: `prepaint_list_item`. `src/elements/div.rs`: `first_focus`. The tests are in `crates/ryn-ui-layout/tests/checks/menus.rs`, `widgets.rs`, `first_run.rs`, and `import.rs`.
- `src/a11y_names.rs` (new): the names of the controls.
- `src/a11y.rs`: `FocusRing`.
- `src/window/a11y_window.rs`: `insert_tab_stop` and `paint_focus_ring` for the parts of a custom element.

## The change: zoom

"Larger text" makes the whole UI bigger, as the zoom of a browser does. `Window::set_zoom(zoom)` lays out the content in a viewport that is smaller by the zoom and draws it larger by the zoom: `Window::scale_factor` is the scale factor of the display times the zoom, and `Window::viewport_size` is the size of the content of the window divided by the zoom.

- The positions of the input of the platform are divided by the zoom (`Window::unzoom_input`).
- The bounds that the input method asks for are multiplied by the zoom, and the point of `character_index_for_point` is divided by it (`PlatformInputHandler`).
- `Window::bounds`, `resize`, and the minimum size of the window keep the units of the platform.
- A change of the zoom draws the next frame again, so that the layout of the new viewport shows at once.
- `Window::set_min_size` sets the least size of the window (`PlatformWindow::set_min_size`): a window at a larger zoom keeps the room of its design.

The changed files: `src/window.rs` (`zoom`, `bounds_changed`, `dispatch_event`), `src/window/a11y_window.rs` (`zoom`, `set_zoom`, `unzoom_input`), and `src/platform.rs`.

## The change: the fallbacks of a family

GPUI 0.2.2 gives a font the fallbacks that its `Font` value holds, and a text style rarely holds any. Readwyn needs the fallbacks of a family: a letter of Tamil, Japanese, Chinese, or Korean that the faces of the UI do not have draws with the font of its script, and the serif text takes the serif face of the script.

- `TextSystem::set_family_fallbacks` sets the fallbacks of each family. `TextSystem::font_id` gives a font of such a family without fallbacks of its own the fallbacks of its family. The call clears the cache of the font ids, so each text lays out again with the new fallbacks.
- `PlatformTextSystem::set_fallbacks` has a default that does nothing. macOS and Windows take the fallbacks of each font.
- Linux: cosmic-text has one list of fallbacks for all fonts, fixed when its font system is made. `set_font_fallbacks` (`src/text_system/fallback_fonts.rs`), which `CosmicTextSystem::set_fallbacks` calls, makes the font system again with the same font database and the fallback `ReadwynFallback`: the families of the app first, then the fallbacks of the platform for the script. The locale of the new font system is the language of the app, for the fallbacks of the Han characters of the platform. It clears the families that it loaded, so the next fonts get new ids. The old ids stay valid. On Linux, the serif text therefore takes the same list as the UI: the faces of the UI of each script come first.
- Linux, the weights: cosmic-text takes a family of its fallbacks only in a face of the weight of the text (`font_weight_diff == 0` in `FontFallbackIter`). The small fonts of the scripts have weight 400 only, so a Tamil text of weight 500 or 600 skipped them, and took the first font of the system with Tamil letters. On 2026-12-14 that font lost the pulli before a closing quotation mark in the Tamil captures of the introduction: "தேடல்”" drew as "தேடல”". `fill_fallback_faces` now gives each family of the fallbacks a face of each weight from 100 to 900: a copy of the face info of its face with the nearest weight, with the same data. A weight that the family has keeps its own face. `set_fallbacks` and `add_fonts` make the copies. The test `readwyn_a_fallback_family_serves_each_weight` checks the text "“தேடல்”" in Geist of weights 400, 500, and 600. To run the tests of the fallbacks in a work container: `cargo nextest run -p gpui --lib readwyn_a_`.
- Linux, the marks after a Latin word: cosmic-text shapes each part between two places of a line break as one word, and looks for a fallback by the scripts of its letters (Latin and the marks of no script do not count). A mark after a Latin word ("Kindle，", "43%。") is in a word without a script, so it took the common fallbacks of the platform, then the first font of the database with the mark. On 2026-12-15 the Traditional Chinese captures drew such a "，", "。", and "、" in the form of Japanese or Simplified Chinese (low at the left of the cell), while the same mark after a Han character took Noto Sans CJK TC. `ReadwynFallback::common_fallback` now gives the families of the app first if the locale is Japanese, Chinese, or Korean (`common_fallbacks`), then the common fallbacks of the platform. In the other languages the marks and the symbols keep the common fallbacks of the platform. The test `readwyn_a_mark_after_a_latin_word_takes_the_font_of_the_language` checks "Kindle。" in the locale `zh-TW`, with the Japanese font first in the database.
- Linux, the styles: cosmic-text also takes a family of its fallbacks only in a face of the style of the text (`Attrs::matches`). The fonts of Japanese, Chinese, and Korean have no italic face, so the italic quote of the stats drew "「" and "」" as empty boxes. `fill_fallback_faces` gives each family of the fallbacks without an italic or an oblique face a copy of each upright face with that style: the letters draw upright in an italic text. The test `readwyn_a_fallback_family_serves_an_italic_text` checks "Kindle。" in Geist Italic.
- Linux, the dash of Japanese and Chinese: Chinese writes its dash as two em dashes ("——《Middlemarch》"). The faces of the UI have the em dash, so the text took it from Geist: a Latin dash, narrower than its cell, and on 2026-12-15 the quote card of the stats in Traditional Chinese drew "——" as two dashes with a gap. In Japanese and Chinese, `CosmicTextSystemState::layout_line` gives two or more dashes in a row (U+2014, U+2015, `mark_runs`) the first family of the fallbacks, the font of the language (`mark_family`), whose dash fills its cell. A single dash keeps the font of its text, and the other languages keep the dash of the UI. Windows has the same rule (see "Windows, the marks of Japanese and Chinese" below); macOS does not have this change. The test `readwyn_the_marks_of_chinese_take_the_font_of_the_language` checks it.
- Linux, the quotation marks of Japanese and Chinese: Simplified Chinese quotes with “ ” and ‘ ’ ("在“详细信息”标签页中"). Geist has these marks, so on 2026-12-15 the Simplified Chinese captures drew them narrow, touching the Han characters beside them. In Japanese and Chinese, `layout_line` also gives a quotation mark (U+2018, U+2019, U+201C, U+201D, `mark_runs`) the font of the language if a character of these languages (`LineWrapper::breaks_between_characters`) or their dash stands next to it, outside or inside. A run of marks counts as one ("“‘书’”"), and the other mark of its pair takes the font too, so that "“Kindle”中" draws both marks alike. A mark between Latin words ("“Kindle”") and an apostrophe ("Sid’s") keep the font of their text. The test `readwyn_the_marks_of_chinese_take_the_font_of_the_language` checks it.
- Linux, the ellipsis of Chinese: Traditional Chinese writes its ellipsis as "⋯" (U+22EF), which the faces of the UI do not have. After a Latin word ("忘記 Sid's iMac⋯", "選取 KOBOeReader⋯") the mark took the font of the language (the common fallbacks above), but rustybuzz shaped the whole word with the script of its first letter, Latin, and under that script Noto Sans CJK TC replaces "⋯" with its proportional form: three dots on the baseline (glyph 63163, 1059 units wide, in place of the glyph 735 of the cmap, 1000 units wide, in the middle of the line). After a Han character the same mark took the form of the language. On 2026-12-15 the Traditional Chinese captures pair-wrong-server and sync-access showed the fault. In Japanese and Chinese, `layout_line` now gives each "⋯" (`mark_runs`) the font of the language in a span of its own, so cosmic-text shapes it apart from the Latin word, without a script. The test `readwyn_the_marks_of_chinese_take_the_font_of_the_language` checks the span; the glyphs came from a run of the test with Noto Sans CJK TC of the desktop VM.
- Linux, a word of two scripts: cosmic-text shapes the part between two places of a line break as one word, and rustybuzz shapes the word in the script of its first letter (`guess_segment_properties`). Commit `3f3dcb09e` joined "→" to its neighbours with no-break spaces, so "Readwyn\u{a0}→\u{a0}சாதனம்" of the sync in Tamil became one word, and its Tamil letters shaped as Latin text: "ம்" lost its form, "ை" stayed after its consonant, and on 2026-12-15 Noto Sans Tamil SemiBold drew "சாதனம்" as "சதனம்" in the Tamil captures of the sync and the book details. `CosmicTextSystemState::script_runs` now finds each range of letters of another script than the first letter of their word (with the marks of no script after them), whose letters the font of the run lacks, and `layout_line` gives the range a span of the family that draws its first letter (`family_of_letter`): the first family of the fallbacks of the script, then of the platform, with a face of the weight, the style, and the stretch of the font that has the letter. That is the family that cosmic-text takes for the letters anyway; the span of another family only makes cosmic-text shape the range in a run of its own, in its own script. A word starts after a space that breaks (not U+00A0, U+202F, U+2007) and after such a range. Japanese, Chinese, and Korean (Han, kana, Bopomofo, Hangul) count as one script, so their words shape as before. Han letters, kana, Bopomofo, and Hangul get no range: they have no forms that depend on the script, and they draw right in a Latin word. On 2026-12-16 a range of its own moved the "、" or "。" after them about 1 px to the right of its place in a text of Han letters and kana only ("Kobo独自の形式です。"), because the mark (`Script::Common`) shaped apart (test `readwyn_a_han_letter_after_a_latin_word_keeps_its_word`). A letter that the font has keeps its word: a Latin word after a Tamil word still shapes in Geist. `letter_families` keeps the family of each letter and face; `set_fallbacks` and `add_fonts` clear it. The test `readwyn_a_tamil_word_after_a_latin_word_shapes_as_tamil` checks that "Readwyn\u{a0}→\u{a0}சாதனம்", "Kobo\u{a0}டைட்டு", and "Koboடைட்டு" draw the Tamil glyphs of the Tamil word alone, in weights 400 and 600.
- Windows: `generate_font_fallbacks` looked for a fallback family only in the fonts of the system. It now looks in the fonts that the app added too, and maps the family with their collection.
- Windows, the styles: in an italic text, DirectWrite gives a fallback family without an italic face an oblique simulation (`DWRITE_FONT_SIMULATIONS_OBLIQUE`): it slants the upright face. The fonts of Japanese, Chinese, Korean, and Tamil of Windows (Yu Gothic UI, Microsoft YaHei UI, Microsoft JhengHei UI, Malgun Gothic, Nirmala UI) have no italic face. On 2026-12-16 the Japanese captures of Windows therefore drew the italic lines of year in review slanted, and the slanted "「" of the quote card read as "/" (fault W17). Linux draws these letters upright (the styles above). `DirectWriteState::upright_fallback` now gives the glyph run of such a face the same face without the oblique simulation (`CreateFontFaceWithSimulations`), so the run takes the font id of the upright face, as in an upright text. Only a fallback draws upright: a face of the family of the text (the font of its run, `RendererContext::text_font`) keeps its simulation, so a Latin word in a family without an italic face (Literata Display) stays italic. The advances do not change, because an oblique simulation only slants the glyphs. The test `a_fallback_without_an_italic_face_draws_upright_in_an_italic_text` (`crates/ryn-ui/tests/checks/text_windows.rs`) checks "Kindle「日本語」한국" in Geist and in Literata Display with the fallbacks Yu Gothic UI and Malgun Gothic. It is a test of `ryn-ui`, because a test binary of GPUI has no manifest and does not start on Windows. The test job of Windows has no desktop, where a window gets no renderer, so the test lays out its lines with a `WindowTextSystem` of its own: `WindowTextSystem::new` is public for it. To run it: `tools/readwyn-windows test -p ryn-ui --test checks -- text_windows::`. On 2026-12-16 the Windows captures of story-3, story-6, story-9, story-9-breath, story-14, story-15, thin-3, thin-4, and thin-5 drew Japanese, Simplified Chinese, Traditional Chinese, Korean, and Tamil upright, and English kept its italic. macOS was not checked.
- Windows, the marks of Japanese and Chinese: the rule of the three Linux items above (the dash, the quotation marks, and the ellipsis) has one home, `src/text_system/marks.rs`: `mark_runs` gives the ranges of the marks, `mark_family` the family of the language (the first family of the fallbacks of `PlatformTextSystem::set_fallbacks` in Japanese and Chinese), and `opens_a_quote` the side of a quotation mark. `CosmicTextSystemState::layout_line` gives each range a span of that family. On 2026-12-16 the Windows captures of Simplified and Traditional Chinese still drew these marks in Geist: "——" as two dashes with a gap (story-15), and “ ” narrow and touching the Han characters beside them on about 40 screens in Simplified Chinese (fault W22). `DirectWriteTextSystem::set_fallbacks` now keeps the family of `mark_family`, and `DirectWriteState::layout_line` gives each range of `mark_runs` that family, in the collection of the system or of the fonts of the app (`DirectWriteState::collection_of_family`, the order of `generate_font_fallbacks`). The weight and the style stay those of the run: an italic run draws the marks upright (the styles below). The fonts of Windows draw "“" and "”" narrow also in their own face: 9 px of an em of 24 px in Microsoft YaHei UI, Microsoft JhengHei UI, and Yu Gothic UI, and the feature `fwid` changes nothing in the Chinese fonts. Noto Sans CJK of Linux draws each of these marks in a cell of one em, at the side next to the text it quotes. `fill_the_cells_of_quotes` therefore gives a quotation mark of a range of `mark_runs` that is narrower than one em the rest of the em as character spacing (`IDWriteTextLayout1::SetCharacterSpacing`), measured from its cluster (`GetClusterMetrics`): before an opening mark, after a closing mark (`opens_a_quote`). The dash of these fonts is wider than an em (25.9 px of 24 px in Microsoft YaHei UI), so "——" draws as one line. The test `the_marks_of_japanese_and_chinese_take_the_font_of_the_language` (`crates/ryn-ui/tests/checks/text_windows.rs`) checks the font of each mark of the Linux test texts in Simplified Chinese, Traditional Chinese, Japanese, and English, and the width of "在“详”‘书’中" (8 em). The unit tests `readwyn_the_marks_of_the_language`, `readwyn_a_quotation_mark_opens_or_closes`, and `readwyn_the_font_of_the_marks_is_the_first_fallback_in_japanese_and_chinese` (`src/text_system/marks.rs`) check the shared rule. macOS does not have this change.
- macOS: `generate_fallback_array` (`src/platform/mac/open_type.rs`) made each entry of the cascade list with `CTFontDescriptorCreateWithNameAndSize`: a family name such as "Noto Sans JP" gave one face of the family for every weight. Each entry is now a descriptor of the family (`kCTFontFamilyNameAttribute`) with the traits of the font (`kCTFontTraitsAttribute`), so Core Text takes the face of the family with the weight and the slant of the font. `append_system_fallbacks` called `map` without a consumer and appended nothing; it now appends the cascade of the system after the fallbacks. The test `a_fallback_family_draws_the_letters_that_the_font_lacks` (`src/platform/mac/text_system.rs`) draws "日本語" in Helvetica with the small font of the Japanese names of Readwyn as its fallback. To run it on macOS: `cargo nextest run -p gpui --lib a_fallback_family`.

- Linux and Windows, the pictures: the page painter of `ryn-ui` (`crates/ryn-ui/src/reader/snapshot/linux.rs`) draws with cosmic-text on both systems and calls `set_font_fallbacks` and `fill_fallback_faces` too, so both functions are public.

The changed files: `src/text_system.rs`, `src/text_system/fallback_fonts.rs`, `src/platform.rs`, `src/platform/mac/open_type.rs`, `src/platform/linux/text_system.rs`, `src/platform/windows/direct_write.rs`, and `Cargo.toml` (`unicode-script`, the crate of the scripts of cosmic-text, and `cosmic-text` on Windows).

## The change: a new face of a family that already loaded

GPUI 0.2.2 keeps the face that it chose for a font until the app ends. If the app added the bold face of a family after a bold text had drawn in the regular face, the text kept the regular face. `TextSystem::add_fonts` and `add_fonts` of each platform now clear the caches of the chosen faces.

The changed files: `src/text_system.rs`, `src/platform/mac/text_system.rs`, `src/platform/windows/direct_write.rs`, and `src/platform/linux/text_system.rs`, with the test `readwyn_a_face_that_comes_later_serves_a_font_that_resolved_before`.

## The change: a shadow without blur on Linux and Windows

The shadow shaders of Linux (`fs_shadow`) and Windows (`shadow_fragment`) sample the blur along y between -3 and 3 times the blur radius. With a blur radius of 0, the range is empty, and the shadow draws nothing. A ring of `0 0 0 Npx` (the ring of a selected segment, of a new tile, of the focus of a field) was therefore invisible on Linux and Windows. The Metal shader has a case for a blur radius of 0: the shape of the shadow is sharp. The shaders of Linux and Windows now have the same case.

The changed files: `src/platform/blade/shaders.wgsl`, `src/platform/windows/shaders.hlsl`.

## The change: a public result of `dispatch_event`

`Window::dispatch_event` is public, and its result `DispatchEventResult` was `pub(crate)`, so no caller outside the crate could call it. The result is public. The capture of `ryn-ui` (`crates/ryn-ui/tests/capture.rs`, `settle_pointer`) sends a mouse move with it, so that the hover of a capture follows the place of the pointer.

The changed file: `src/window.rs`.

## The change: a quit by the system asks the app

On macOS, Quit of the Dock menu, a logout, a restart, and the quit of another app send `terminate:` to the app, without an action of GPUI. The delegate of GPUI 0.2.2 had no `applicationShouldTerminate:`, so AppKit ended the app at once, also in the middle of an import.

- `App::on_should_quit` registers a callback. If it gives false, the delegate answers `NSTerminateCancel`: the app keeps running, and the logout or the restart stops. `App::quit` does not ask the callback.
- On Windows, `WM_QUERYENDSESSION` (a sign-out, a shutdown) asks the callback of `Window::on_window_should_close`, as `WM_CLOSE` does.
- On Linux, each SIGTERM and each SIGHUP asks the callback of `App::on_should_quit`. If it gives true, the event loop stops, and the quit runs its callbacks. If it gives false, the app keeps running, and the next signal asks again. GPUI 0.2.2 handled no signal, so the app ended without the callbacks of its quit. At a shutdown, systemd sends SIGTERM, and the programs of the scope of a login (`session-<n>.scope`) also get SIGHUP. A SIGHUP that is ignored at the start (`nohup`) stays ignored.
- On X11, the end of the connection stops the event loop, and the quit runs its callbacks. Nobody can answer a question then, so the app does not ask. GPUI 0.2.2 logged the error and polled again without an end: after a sign-out of GNOME, which closes the connection and sends no signal for 10 s, the app ran on without a window. On Wayland, the event loop already stopped.
- `TestAppContext::simulate_system_quit` simulates such a quit, and `TestAppContext::quits` counts the calls of `App::quit`.

The changed files: `src/app.rs`, `src/app/test_context.rs`, `src/platform.rs`, `src/platform/test/platform.rs`, `src/platform/mac/platform.rs` (with the tests `readwyn_should_quit_tests`), `src/platform/windows/events.rs`, `src/platform/linux/platform.rs`, `src/platform/linux/x11/client.rs` (with the test `readwyn_end_of_the_connection_tests`), and `Cargo.toml` (`async-signal`, which `smol` brings already).

The tests of the app: `crates/ryn-ui-layout/tests/reading/quit_by_the_system.rs`, and `crates/ryn-ui/src/lib_signal_quits_the_app_tests.rs` for the signals of Linux.

## The change: the X server ends during a frame

`blade-graphics` 0.7.1 panics on `ERROR_SURFACE_LOST_KHR`: in the acquire of a frame, in its present, and in each change of the surface. Its versions 0.8.0 to 0.9.0 only log the error in the acquire, but they still panic in the present and in a change of the surface. If the X server ended during a frame, the panic ended the app before the callbacks of its quit. A check before the frame cannot prevent this, because the acquire waits for the X server.

- Each call of an X11 window that uses the surface goes through `draw_until_end_of_display`. It catches a panic only if the connection to the X server has an error. Each other panic goes on.
- The event loop then sees the same error of the connection, and the quit runs its callbacks ("a quit by the system asks the app").
- After the end, no window calls the renderer: the panic poisons a lock of `blade-graphics`, and its next call would panic. The surface and its device stay until the process ends.
- A panic hook runs before the catch. `is_end_of_display_panic` tells it that the panic is no crash (`report_no_end_of_display` in `crates/ryn-ui/src/lib.rs`).

The changed files: `src/platform/end_of_display.rs` (new), `src/platform.rs`, `src/platform/blade/blade_renderer.rs`, `src/platform/linux/x11/window.rs`, and `src/platform/linux/x11/client.rs` (the test `readwyn_end_of_the_connection_tests` also checks the error of the connection).

The test: `crates/ryn-ui/src/lib_end_of_the_x_server_tests.rs`. It has no X server and no GPU: a closure stands for the frame.

## The change: a hidden window on X11

`Window::new` mapped each new window on Linux, also with `WindowOptions::show` false, and the X11 client stops its event loop when its last window closes. A window with `show` false now stays unmapped on X11, as it stays hidden on macOS. No window of the app has `show` false. The capture binary of `ryn-ui` (`crates/ryn-ui/tests/capture_parts/serve.rs`) keeps one such window, so that one process shows many screens: it closes the windows of a screen before the next screen opens its windows.

The changed file: `src/window.rs`.

## The change: the state of a key on X11

On X11, GPUI sends each key to the input method (IBus, over XIM), and the input method gives it back. GPUI 0.2.2 took the character of the key from the keyboard state of the client, which each `XkbStateNotify` changes at once. In a GNOME session of a VM that draws the window with its CPU, a key came back 200 ms after GPUI sent it (the median, at most 916 ms). A Shift that went down in that time made capitals of the letters before it, and a Shift that went up made small letters of the capitals: "Pip imagines his parents from their tombstones. Funny or sad?" came out as "pip imagines his parents from thEIR TOMbstones. funny or SAd/" (a newcomer test, 2026-12-22).

A key event of X11 carries its own state: the effective modifiers and locks in its low byte, and the effective layout in bits 13 and 14. The input method gives this state back with the key.

- `keystroke_of_event` (`src/platform/linux/x11/event.rs`) makes a new XKB state from the state of the event and the keymap of the client. The character, the symbol for the compose table, and the key of a shortcut come from that state, for a press and for a release.
- The state of the client changes only with `XkbStateNotify` (and with a new keymap). `update_key` for each key is gone: the X server already sends the result of each key.

The changed files: `src/platform/linux/x11/event.rs` (with the tests `readwyn_late_key_tests`: Shift, Caps Lock, Num Lock, AltGr, two layouts, dead keys, and shortcuts) and `src/platform/linux/x11/client.rs`.

To run the tests: `cargo nextest run -p gpui --lib readwyn_late_key`. They need the keymaps of `xkb-data`, which `libxkbcommon0` installs.

## The change: a commit without a text on X11

An input method of X11 commits a text, and GPUI puts it in the place of the selected text. `vendor/xim-ctext` gives an empty text for a commit that it cannot read, so GPUI 0.2.2 would delete the selected text and put nothing in its place. `xim_handle_commit` (`src/platform/linux/x11/client.rs`) ignores an empty commit. No test of GPUI covers it: it needs a window and an input method.

## The change: a drop of many files on X11

GPUI 0.2.2 read at most 4096 bytes of the list of the dragged files, so a drop of many files gave only the first ones. `dropped_files` (`src/platform/linux/x11/client.rs`) reads the whole list. The test: `cargo nextest run -p gpui --lib readwyn_dropped_files`.

GPUI does not read a list that the file manager sends in parts (INCR).

## The change: a drag of files that ends before its list of files comes

On Linux, the list of the files of a drag comes from the other app after the drag entered the window. GPUI 0.2.2 sent `FileDropEvent::Entered` for each list, also if the drag had left the window before. No `Exited` came after it, so the drag never ended. The files of a fast drop came after their drop, with the same result. `FileDrag` (`src/platform/linux/file_drag.rs`) holds the step of the drag:

- The list of a drag that left the window goes away.
- The list of a drag that dropped its files gives `Entered` and then `Submit`.

`ExternalPaths::for_test` (`src/interactive.rs`) makes the paths of a drag in a test.

The changed files: `src/interactive.rs`, `src/platform/linux.rs`, `src/platform/linux/file_drag.rs` (new, with the tests `readwyn_file_drag_tests`), `src/platform/linux/wayland/client.rs`, and `src/platform/linux/x11/client.rs`.

To run the tests: `cargo nextest run -p gpui --lib readwyn_file_drag`.

## The change: a new light or dark setting of a Linux desktop

The portal of a Linux desktop reports its light or dark setting at the start and at each change. GPUI 0.2.2 told the windows while it held the borrow of the client, so an observer that called `App::window_appearance` ended the app with "RefCell already borrowed". `change_appearance` (`src/platform/linux/platform.rs`) ends the borrow before it tells the windows.

The changed files: `src/platform/linux/headless/client.rs` (the tests reach its state), `src/platform/linux/platform.rs` (with the test `readwyn_appearance_tests`), `src/platform/linux/wayland/client.rs`, and `src/platform/linux/x11/client.rs`.

To run the test: `cargo nextest run -p gpui --lib readwyn_appearance`.

## The change: the start of the app again on Linux

`App::restart` on Linux put the path of the app without quotes into a bash script. If the path had a space, the app ended and did not start again. `restart_command` (`src/platform/linux/platform.rs`) gives the path to the script as an argument, as macOS does. The test `readwyn_restart_tests` starts a program in such a folder: `cargo nextest run -p gpui --lib readwyn_restart`.

`TestAppContext::restarted_program` (`src/app/test_context.rs`, `src/platform/test/platform.rs`) gives the program that the last restart starts.

## The change: a press ends a composition on Windows and macOS

GPUI 0.2.2 ends the composition of an input method at a press of a mouse button on X11 and Wayland, but not on Windows and macOS. On Windows, the text after the press went to the place of the old composition. On macOS, only the input method decided if its composition ends. `end_composition` of each platform ends the composition before the app sees the press, and the composed text stays as normal text.

- `src/platform/windows/events.rs`: it completes the composition with `ImmNotifyIME` and clears a waiting dead key.
- `src/platform/mac/window.rs`: the input method gets the press first (`handleEvent:`). If the view still has marked text after that, `end_composition` unmarks the text and calls `discardMarkedText` of the input context. Without that call, the input method sends its whole composition again, and the text is in the field twice.

No test of GPUI covers it: it needs a window and an input method. `crates/ryn-ui/src/input_composition_tests.rs` covers the text field of the app.

## The change: an image on the clipboard of Linux

GPUI 0.2.2 wrote only the text of a clipboard item on Linux, also for an item of an image. "Copy image" of year in review puts a PNG on the clipboard.

- X11: `write_to_clipboard` writes an item of an image alone (an item without text) with `Clipboard::set_image`. `set_image` gave each image the atom of PNG; it now gives the atom of the format of the image.
- Wayland: `write_to_clipboard` offers the MIME type of the image for an item of an image alone, instead of the types of text, and `Clipboard::send` sends the bytes of the image for that type.
- Windows: `write_image_to_clipboard` wrote a PNG twice in the format "PNG". It now writes it once, and a bitmap of `CF_DIB` on white too: some apps, for example Paint, paste only a bitmap.
- `clipboard_image` (`src/platform/linux.rs`) gives the image of an item.

The changed files: `src/platform/linux.rs`, `src/platform/linux/x11/client.rs`, `src/platform/linux/x11/clipboard.rs`, `src/platform/linux/wayland/client.rs`, `src/platform/linux/wayland/clipboard.rs`, `src/platform/windows/clipboard.rs`.

## The change: centre only the lines of a text that wraps

GPUI 0.2.2 aligns each line of a text with `TextAlign` in the width of the box of the text. The box of a text that does not wrap is the width of its line, rounded up to a whole pixel (`TextLayout::layout`), so a new alignment of a line of one line moves it by a part of a pixel. A button of Readwyn whose site gives its width (`ui::button` with `full_width`) wraps a long label, and centres the box of the label. On 2026-12-15 the lines of a wrapped Tamil label showed at the left of the button ("Ask for Read access…" of the guest card), and the label of an alert takes the centre alignment of the alert.

The patch adds `TextStyle::wrapped_text_align` (`Styled::wrapped_text_align`): the alignment of the lines of a text of more than one line. A text of one line keeps `text_align`, which it can take from its parent, so its place does not change. `TextStyle::align_of_lines` gives the alignment of the lines of a text, and the text element (`TextLayout::paint`) takes it from the count of its lines, with the wraps.

The changed files: `src/style.rs` (`TextStyle::wrapped_text_align`, `TextStyle::align_of_lines`, and the tests `readwyn_text_align_tests`), `src/styled.rs`, and `src/elements/text.rs`.

To run the tests: `cargo nextest run -p gpui --lib readwyn_text_align`.

## The change: a line as wide as the origins of its glyphs

The width of a `LineLayout` is the sum of the advances of its glyphs. A mark (a vowel sign or the pulli of Tamil) has no advance, and the shaper gives it an offset from the end of the glyph before it. With Nirmala UI, the Windows captures show the effect of a pulli right of the end of the advances: each faulty word broke before its last letter, a consonant with the pulli. The wrap of a shaped line (`LineLayout::compute_wrap_boundaries`) ends each glyph at the origin of the next glyph. A text element is as wide as its line, rounded up, so on Windows a label of one word broke before its last letter in a box of its own width ("பெய" / "ர்", "தொட" / "ர்", "தயா" / "ர்" in the Tamil captures of 2026-12-16), and a link at the edge of a sheet lost its pulli.

`LineLayout::covering_its_glyphs` makes the width at least the origin of each glyph. `LineLayoutCache::layout_line` and `LineLayoutCache::layout_line_uncached` give each layout of the platform this width. A line without such a mark keeps its width. The test `readwyn_a_box_as_wide_as_the_line_holds_its_last_mark` gives "பெயர்" glyphs in the form of DirectWrite, with the pulli right of the advances.

The changed file: `src/text_system/line_layout.rs`.

To run the tests: `cargo nextest run -p gpui --lib readwyn_glyph_origin`.

## The change: a line with a paragraph separator on Linux

cosmic-text panics on a line of two paragraphs with different directions, for example a Hebrew text, U+2029, and a Latin text. `CosmicTextSystemState::layout_line` gives cosmic-text a space of the same byte length in place of each paragraph separator (`one_paragraph`).

The changed file: `src/platform/linux/text_system.rs`, with the test `readwyn_a_line_with_paragraphs_in_two_directions_has_a_layout`.

## The change: an image too large for a texture on Linux

GPUI 0.2.2 asks the graphics card for a texture as large as the image, and `blade-graphics` panics if the card refuses it. `BladeAtlas::get_or_insert_with` (`src/platform/blade/blade_atlas.rs`) now gives an error for an image with a side over 16,384 pixels, as the atlases of Metal and Direct3D do. No test of GPUI covers it: it needs a graphics card.

## The change: a test answers the file chooser

The test platform of GPUI 0.2.2 panics at `App::prompt_for_paths`, and a test cannot make `App::prompt_for_new_path` fail. `TestAppContext::simulate_paths_answer` gives the files, a cancel, or an error to the open prompt, and `TestAppContext::simulate_new_path_failure` gives an error to the save prompt.

The changed files: `src/app/test_context.rs` and `src/platform/test/platform.rs`.

## The change: a test draws the next frame

The test window of GPUI 0.2.2 drops the callback of `PlatformWindow::on_request_frame`, so a callback of `Window::on_next_frame` never runs in a test. `VisualTestContext::simulate_next_frame` calls it as a refresh of the display does.

The changed files: `src/app/test_context.rs` and `src/platform/test/window.rs`.

## The change: the activation of a minimized window restores it on macOS

`Window::activate_window` of GPUI 0.2.2 on macOS sends only `makeKeyAndOrderFront:`. It now sends `deminiaturize:` first to a minimized window, as the activation on Windows restores a minimized window.

The changed file: `src/platform/mac/window.rs` (`activate`).

## The change: an action with a global handler can be off

GPUI 0.2.2 turns an entry of the menu bar on if its action has a global handler. `App::set_action_condition` gives a condition for an action: while it is false, `App::is_action_available` is false. Readwyn turns Zoom off for a window of a fixed size with it. A handler on the root element of the other window is not enough: with no focused element, GPUI looks only at the root view, above that element.

The changed file: `src/app.rs`.

## The change: a test sees that the window minimizes and zooms

The test window of GPUI 0.2.2 panics at `Window::minimize_window` and `Window::zoom_window`. It now counts the calls, and `VisualTestContext::minimize_count` and `VisualTestContext::zoom_count` give the counts.

The changed files: `src/app/test_context.rs` and `src/platform/test/window.rs`.

## The change: no dev-dependencies, so the gate runs the tests

`cargo test -p gpui` and `cargo nextest run -p gpui` refuse a crate that has dev-dependencies and is not a member of the workspace. The patch removes each `[dev-dependencies.*]` of `Cargo.toml` and `Cargo.lock`: the tests of `src/` and `tests/` use none of them. The step `nextest` of `GATE` (`tools/land-tool/src/land.rs`) runs the tests with `--package=gpui`, with the `Cargo.lock` and the patches of the workspace. The test `each_crate_of_vendor_with_tests_of_readwyn_is_in_the_gate` (`tools/repo-rules/tests/checks/daily.rs`) keeps the crate in that step.

No scheduled run has the two tests that build only on macOS: `a_quit_by_the_system_asks_the_app` (`src/platform/mac/platform.rs`) and `a_fallback_family_draws_the_letters_that_the_font_lacks` (`src/platform/mac/text_system.rs`).

## The change: no examples

GPUI 0.2.2 has 30 examples in `examples/`. The workspace takes GPUI through `[patch.crates-io]`, and GPUI is not a member of the workspace. Cargo resolves the dev-dependencies of a member only, so the examples that take `env_logger`, `unicode-segmentation`, `collections` with `test-support`, or `lyon` with `extra` did not build, and the example `image` takes `reqwest_client`, which the manifest does not name. `cargo clippy -p gpui --all-targets -- -D warnings` failed on them (2026-12-20). Readwyn runs no example of GPUI.

The patch removes the folder `examples/` and each `[[example]]` of `Cargo.toml`. The test `an_example_of_a_vendored_crate_takes_no_dev_dependency` (`tools/repo-rules/tests/checks/manifests.rs`) finds an example of a crate of `vendor/` that takes a dev-dependency.

## The change: the SVG renderer is public

The patch exports `SvgRenderer`, `SvgSize`, and `SMOOTH_SVG_SCALE_FACTOR`, so that the page pictures of the reader (`crates/ryn-ui/src/reader/snapshot.rs`) draw an SVG as `img` draws it, also on a thread without the `App`.

The changed files: `src/gpui.rs`, and `src/svg_renderer.rs` (the documentation that a public item needs).

## The change: a start without a display or a GPU gives an error

`Application::new` of GPUI 0.2.2 panics if the display does not answer or if the system has no GPU for the app, for example on Linux without a Vulkan driver. On Windows it first shows a message box of its own. `Application::try_new` gives the error instead, so that Readwyn shows its own alert of a failed start. On Linux, `WaylandClient::new` gives an error in place of its panics for the connection, the GPU, and a global that the compositor lacks, and `X11Client::new` for an old XInput or a missing XKB. The test `without_a_graphics_driver_the_start_gives_its_alert_and_no_crash_report` is in `crates/ryn-app/tests/checks/server_start.rs`.

The changed files: `src/app.rs`, `src/platform.rs`, `src/platform/linux/wayland/client.rs`, `src/platform/linux/x11/client.rs`, and `src/platform/windows/util.rs` (without `show_error`).

## The change: a change of the contrast on Windows calls the observers of the appearance

GPUI 0.2.2 on Windows calls the callback of `PlatformWindow::on_appearance_changed` only if the system changes between light and dark. A contrast theme can keep that value. The window now also calls the callback at a `WM_SETTINGCHANGE` of `SPI_SETHIGHCONTRAST`, so that Readwyn applies the contrast of the system.

The changed file: `src/platform/windows/events.rs`.

## The change: macOS knows the menus Window and Help in each language

GPUI 0.2.2 gives macOS the menu Window only if its name is the English "Window". In the other languages, the menu had no list of the windows and no items to move and tile a window. In Tamil, it also had no Enter Full Screen. `Menu::role` now names the menu. macOS finds the menu Help by its title, but it has no Tamil, so that menu had no search field: the role also gives macOS the menu Help.

The changed files: `src/platform/app_menu.rs` and `src/platform/mac/platform.rs`.

## The change: a window knows whether the user or the app moved the focus

GPUI 0.2.2 gives the focus of a window, but not who moved it. `Window::focus_by_user` gives a number for the act of the user that gave the focused element its focus: a click, a key, an action, or an act of a screen reader. If the app moved the focus itself, for example in a frame or after a timer, it gives `None`. `Window::focus_for_user` gives the focus for an act of the user that is no event of GPUI, for example the text of an input method. A sheet of Readwyn that waits for its data opens after a move of the focus by the app, but not after the user went to a text field (`crates/ryn-ui/src/window/late.rs`). The tests are in `crates/ryn-ui-layout/tests/checks/edit_late_who_acts.rs`.

The changed files: `src/window.rs` and `src/window/a11y_window.rs`.

## The change: a test draws one frame after the ready tasks

In a test, GPUI 0.2.2 draws a changed window at the end of each update, also after each task of the executor. One window test of Readwyn drew 124 frames, and the draw is almost all of the CPU time of such a test. `run_until_parked` of a test context now runs all ready tasks, then draws one frame of each changed window, and does this again until no task is ready and no window changed. A display does the same: it draws the state between tasks, not each step. An update of the test itself still draws at its end.

`TestAppContext::before_frame` runs an update of the test and draws no frame for it: the next `run_until_parked` runs the ready tasks and then draws one frame. The simulated keys and the simulated events of the mouse use it. A key still draws a frame that waits before GPUI dispatches it (`Window::dispatch_key_event`), so each key of a sequence sees the frame of the key before it.

The change took a window test of `crates/ryn-ui-layout` that opens three windows from 0.45 s to 0.27 s of CPU (2026-12-28).

The changed files: `src/app.rs` and `src/app/test_context.rs`.

## The change: a test sees only the elements of the last frame

In GPUI 0.2.2, `VisualTestContext::debug_bounds` also gave an element that a new frame no longer drew. `Frame::clear` (`src/window.rs`) now clears `debug_bounds`. The test is `crates/ryn-ui-layout/tests/checks/drawn_bounds.rs`.

## The change: a test asks whether a window holds a picture

GPUI 0.2.2 keeps each drawn `RenderImage` in the memory of the graphics device until the app calls `App::drop_image`. `Window::holds_image` tells a test whether a window still holds a picture. The test is `crates/ryn-ui/src/book/share_tests.rs`.

The changed file: `src/window.rs`.

## The change: a test reads the quads of the last frame, at any display scale

`VisualTestContext::painted_quads` gives a test the bounds, the corner radii, and the borders that the last frame painted. `VisualTestContext::simulate_scale_factor` changes the display scale, which GPUI 0.2.2 fixes at 2 in a test: a fault of the rounding shows only at a scale such as 1.25. The test is `crates/ryn-ui-layout/tests/checks/cover_rings.rs`.

The changed files: `src/window.rs`, `src/app/test_context.rs`, and `src/platform/test/window.rs`.

## The change: work on a thread of its own

The pool of GPUI can have no free thread, for example while each thread waits for another computer. `BackgroundExecutor::run_on_own_thread` starts a thread for one piece of work, after a delay if the caller gives one. A quit of Readwyn runs the changes that still wait with it, and the timers of their limits (`crates/ryn-ui/src/window/quit.rs`). With the test dispatcher, the work is a task of the pool, so the order and the clock of the test stay under its control. `BackgroundExecutor::with_a_busy_pool` gives a test an executor whose pool runs nothing: there, the work gets its own thread. To run the unit test: `cargo nextest run -p gpui --lib own_thread`.

The changed file: `src/executor.rs`.
