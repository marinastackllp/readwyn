## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = Server di { -brand-name }
# The first line of the menu, with a green dot.
agent-running = Il server di { -brand-name } è attivo
agent-open-app = Apri { -brand-name }
agent-pair-device = Abbina un dispositivo…
agent-connected-devices = Dispositivi collegati…
agent-turn-off = Disattiva il server di { -brand-name }
agent-hide-icon = Non mostrare questa icona
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } chiede di collegarsi.
agent-pair-body = Numero di abbinamento: { $number }. { $check } Riceverà il livello { $level }. Puoi cambiarlo nelle Impostazioni.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } chiede { $access }.
agent-access-body = Se consenti, riceverà il livello { $level }. Puoi cambiarlo nelle Impostazioni.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] L’icona della barra dei menu è nascosta
    [windows] L’icona dell’area di notifica è nascosta
   *[other] L’icona dell’area di notifica è nascosta
}
agent-hidden-body = Per mostrarla di nuovo, apri Impostazioni › Altri dispositivi.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = Il server di { -brand-name } non è stato disattivato
agent-not-off-body = Continua a condividere le tue biblioteche. { $reason }
# The buttons of the notification of a request.
agent-allow = Consenti
agent-deny = Rifiuta
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
