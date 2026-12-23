## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = { -brand-name }-Server
# The first line of the menu, with a green dot.
agent-running = { -brand-name }-Server läuft
agent-open-app = { -brand-name } öffnen
agent-pair-device = Gerät koppeln …
agent-connected-devices = Verbundene Geräte …
agent-turn-off = { -brand-name }-Server deaktivieren
agent-hide-icon = Dieses Symbol nicht anzeigen
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } möchte sich verbinden.
agent-pair-body = Kopplungsnummer { $number }. { $check } Das Gerät erhält die Stufe „{ $level }“. Du kannst sie in den Einstellungen ändern.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } fordert { $access } an.
agent-access-body = „Erlauben“ gibt dem Gerät die Stufe „{ $level }“. Du kannst sie in den Einstellungen ändern.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] Das Symbol in der Menüleiste ist ausgeblendet
    [windows] Das Symbol im Infobereich ist ausgeblendet
   *[other] Das Symbol im Systemabschnitt ist ausgeblendet
}
agent-hidden-body = Um es wieder anzuzeigen, öffne „Einstellungen › Andere Geräte“.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = Der { -brand-name }-Server wurde nicht deaktiviert
agent-not-off-body = Er teilt deine Bibliotheken weiterhin. { $reason }
# The buttons of the notification of a request.
agent-allow = Erlauben
agent-deny = Ablehnen
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
