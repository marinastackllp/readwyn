## The window "Keyboard shortcuts" of Linux and Windows: crates/ryn-ui/src/shortcuts.rs, and
## the boards LinuxKeyboardShortcuts.dc.html and WindowsKeyboardShortcuts.dc.html of
## design/quire/.

# The title of the window. The window draws no title bar, but the system shows the title
# to a screen reader and in the list of the windows.
shortcuts-window-title = 키보드 단축키
# The heading of the window.
shortcuts-title = 키보드 단축키
# The button at the right of the title (LinuxKeyboardShortcuts.dc.html): it opens the user
# manual on readwyn.com in the browser. The same words as settings-appearance-help.
shortcuts-help = { -brand-name } 도움말
# The line under the heading. $help and $open are the keys that open the window: "F1" and
# "Ctrl+?".
shortcuts-lead = { -brand-name } 명령의 단축키입니다. { $help } 또는 { $open } 키를 누르면 이 목록이 열립니다.
# A command of a submenu: "Larger Text › Larger".
shortcuts-in-submenu = { $submenu } › { $command }
# What a screen reader hears for a row: "Larger Text › Larger, Ctrl+Alt+=".
shortcuts-spoken = { $command }, { $key }
