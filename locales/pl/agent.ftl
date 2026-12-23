## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = Serwer { -brand-name }
# The first line of the menu, with a green dot.
agent-running = Serwer { -brand-name } działa
agent-open-app = Otwórz { -brand-name }
agent-pair-device = Sparuj urządzenie…
agent-connected-devices = Połączone urządzenia…
agent-turn-off = Wyłącz serwer { -brand-name }
agent-hide-icon = Nie pokazuj tej ikony
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = Urządzenie { $name } prosi o połączenie.
agent-pair-body = Numer parowania: { $number }. { $check } Urządzenie otrzyma poziom dostępu „{ $level }”. Możesz go zmienić w Ustawieniach.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = Urządzenie { $name } prosi o { $access }.
agent-access-body = „Zezwól” nada urządzeniu poziom dostępu „{ $level }”. Możesz go zmienić w Ustawieniach.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] Ikona na pasku menu jest ukryta
    [windows] Ikona w obszarze powiadomień jest ukryta
   *[other] Ikona w zasobniku systemowym jest ukryta
}
agent-hidden-body = Aby znów ją pokazać, otwórz Ustawienia › Inne urządzenia.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = Serwer { -brand-name } nie został wyłączony
agent-not-off-body = Nadal udostępnia Twoje biblioteki. { $reason }
# The buttons of the notification of a request.
agent-allow = Zezwól
agent-deny = Odmów
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
