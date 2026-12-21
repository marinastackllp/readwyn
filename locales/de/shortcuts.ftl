## The window "Keyboard shortcuts" of Linux and Windows: crates/ryn-ui/src/shortcuts.rs, and
## the boards LinuxKeyboardShortcuts.dc.html and WindowsKeyboardShortcuts.dc.html of
## design/quire/.

# The title of the window. The window draws no title bar, but the system shows the title
# to a screen reader and in the list of the windows.
shortcuts-window-title = Tastenkombinationen
# The heading of the window.
shortcuts-title = Tastenkombinationen
# The button at the right of the title (LinuxKeyboardShortcuts.dc.html): it opens the user
# manual on readwyn.com in the browser. The same words as settings-appearance-help.
shortcuts-help = { -brand-name }-Hilfe
# The line under the heading. $help and $open are the keys that open the window: "F1" and
# "Ctrl+?".
shortcuts-lead = Die Tasten für die Befehle von { -brand-name }. { $help } oder { $open } öffnet diese Liste.
# A command of a submenu: "Larger Text › Larger".
shortcuts-in-submenu = { $submenu } › { $command }
# What a screen reader hears for a row: "Larger Text › Larger, Ctrl+Alt+=".
shortcuts-spoken = { $command }, { $key }
