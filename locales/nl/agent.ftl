## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name }-server
# The first line of the menu, with a green dot.
agent-running = { -brand-name }-server is actief
agent-open-app = Open { -brand-name }
agent-pair-device = Koppel apparaat…
agent-connected-devices = Verbonden apparaten…
agent-turn-off = Schakel { -brand-name }-server uit
agent-hide-icon = Toon dit symbool niet
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } vraagt om verbinding.
agent-pair-body = Koppelnummer { $number }. { $check } Het apparaat krijgt het niveau ‘{ $level }’. Je kunt dit wijzigen in Instellingen.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } vraagt om { $access }.
agent-access-body = Als je het toestaat, krijgt het apparaat het niveau ‘{ $level }’. Je kunt dit wijzigen in Instellingen.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] Het menubalksymbool is verborgen
    [windows] Het symbool in het systeemvak is verborgen
   *[other] Het symbool in het systeemvak is verborgen
}
agent-hidden-body = Open Instellingen › Andere apparaten om het symbool weer te tonen.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = De { -brand-name }-server is niet uitgeschakeld
agent-not-off-body = De server deelt je bibliotheken nog steeds. { $reason }
# The buttons of the notification of a request.
agent-allow = Sta toe
agent-deny = Weiger
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
