## The shared widgets of crates/ryn-ui/src: the folder ui/, and the widget files directly in
## the folder (chrome.rs, input.rs, keys.rs, sheet.rs, job_notice.rs). docs/ui/components.md
## gives the widgets, and design/quire/Components.dc.html draws them.

# The window controls of Linux (crates/ryn-ui/src/chrome.rs): the names for a screen reader
# and the tooltips.
ui-window-minimize = Minimize
ui-window-maximize = Maximize
ui-window-close = Close
# The name of a menu item with a second line, for a screen reader (crates/ryn-ui/src/ui/menu.rs):
# its text, then its second line after a comma, so that Orca pauses between them: "Fetch
# metadata, From Open Library and Google Books".
ui-menu-item-lines-spoken = { $text }, { $line }
# The context menu of a text field (crates/ryn-ui/src/input.rs).
ui-input-cut = Cut
ui-input-copy = Copy
ui-input-paste = Paste
ui-input-select-all = Select All
# The names of the keys in a shortcut on Linux (crates/ryn-ui/src/keys.rs): "Ctrl+Shift+F".
ui-key-ctrl = Ctrl
ui-key-alt = Alt
ui-key-shift = Shift
ui-key-enter = Enter
# The names of the other keys in a shortcut of the window "Keyboard shortcuts"
# (keys::label_form): "Shift+Space", "Esc".
ui-key-space = Space
ui-key-escape = Esc
ui-key-tab = Tab
ui-key-home = Home
ui-key-end = End
ui-key-page-up = Page Up
ui-key-page-down = Page Down
ui-key-backspace = Backspace
ui-key-delete = Delete
# The tooltip of the button that closes the notice of a job (crates/ryn-ui/src/job_notice.rs).
ui-job-dismiss = Dismiss
# The button of the foot of a sheet (crates/ryn-ui/src/sheet.rs).
ui-sheet-cancel = Cancel
# The heading of the group of the rows that a sheet leaves as they are.
ui-sheet-kept = Left as they are
# The button that speaks a text (crates/ryn-ui/src/ui/button.rs), and the same button while
# it speaks: the name for a screen reader and the tooltip.
ui-say-speak = Speak
ui-say-stop = Stop
# The name of a tab with a count for a screen reader (crates/ryn-ui/src/ui/tabs.rs): the
# label and the count that the tab shows, "All 21".
ui-tab-count = { $label } { $count }
