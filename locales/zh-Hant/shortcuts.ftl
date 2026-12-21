## The window "Keyboard shortcuts" of Linux and Windows: crates/ryn-ui/src/shortcuts.rs, and
## the boards LinuxKeyboardShortcuts.dc.html and WindowsKeyboardShortcuts.dc.html of
## design/quire/.

# The title of the window. The window draws no title bar, but the system shows the title
# to a screen reader and in the list of the windows.
shortcuts-window-title = 鍵盤快速鍵
# The heading of the window.
shortcuts-title = 鍵盤快速鍵
# The button at the right of the title (LinuxKeyboardShortcuts.dc.html): it opens the user
# manual on readwyn.com in the browser. The same words as settings-appearance-help.
shortcuts-help = { -brand-name } 輔助說明
# The line under the heading. $help and $open are the keys that open the window: "F1" and
# "Ctrl+?".
shortcuts-lead = { -brand-name } 各項指令的按鍵。按 { $help } 或 { $open } 可打開此列表。
# A command of a submenu: "Larger Text › Larger".
shortcuts-in-submenu = { $submenu } › { $command }
# What a screen reader hears for a row: "Larger Text › Larger, Ctrl+Alt+=".
shortcuts-spoken = { $command }，{ $key }
