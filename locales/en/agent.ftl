## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name } server
# The first line of the menu, with a green dot.
agent-running = { -brand-name } server is running
agent-open-app = Open { -brand-name }
agent-pair-device = Pair a device…
agent-connected-devices = Connected devices…
agent-turn-off = Turn off { -brand-name } server
agent-hide-icon = Don’t show this icon
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } asks to connect.
agent-pair-body = Pairing number { $number }. { $check } It gets the { $level } level. You can change it in Settings.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } asks for { $access }.
agent-access-body = Allow gives it the { $level } level. You can change it in Settings.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] The menu bar icon is hidden
    [windows] The notification area icon is hidden
   *[other] The system tray icon is hidden
}
agent-hidden-body = To show it again, open Settings › Other devices.
# The title of the notification after "Don’t show this icon" failed: the icon stays. The body is
# the error.
agent-not-hidden-title = { $system ->
    [mac] The menu bar icon was not hidden
    [windows] The notification area icon was not hidden
   *[other] The system tray icon was not hidden
}
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = { -brand-name } server was not turned off
agent-not-off-body = It still shares your libraries. { $reason }
# The buttons of the notification of a request.
agent-allow = Allow
agent-deny = Deny
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
