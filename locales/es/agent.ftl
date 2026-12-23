## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = Servidor de { -brand-name }
# The first line of the menu, with a green dot.
agent-running = El servidor de { -brand-name } está en marcha
agent-open-app = Abrir { -brand-name }
agent-pair-device = Vincular un dispositivo…
agent-connected-devices = Dispositivos conectados…
agent-turn-off = Desactivar el servidor de { -brand-name }
agent-hide-icon = No mostrar este icono
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } solicita conectarse.
agent-pair-body = Número de vinculación: { $number }. { $check } Recibe el nivel { $level }. Puedes cambiarlo en Ajustes.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } solicita { $access }.
agent-access-body = Si lo permites, recibe el nivel { $level }. Puedes cambiarlo en Ajustes.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] El icono de la barra de menús está oculto
    [windows] El icono del área de notificación está oculto
   *[other] El icono de la bandeja del sistema está oculto
}
agent-hidden-body = Para volver a mostrarlo, abre Ajustes › Otros dispositivos.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = No se desactivó el servidor de { -brand-name }
agent-not-off-body = Sigue compartiendo tus bibliotecas. { $reason }
# The buttons of the notification of a request.
agent-allow = Permitir
agent-deny = Denegar
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
