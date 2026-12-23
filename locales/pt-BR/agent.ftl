## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = Servidor do { -brand-name }
# The first line of the menu, with a green dot.
agent-running = O servidor do { -brand-name } está em execução
agent-open-app = Abrir { -brand-name }
agent-pair-device = Parear um dispositivo…
agent-connected-devices = Dispositivos conectados…
agent-turn-off = Desativar o servidor do { -brand-name }
agent-hide-icon = Não mostrar este ícone
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } pede para se conectar.
agent-pair-body = Número de pareamento: { $number }. { $check } O dispositivo recebe o nível { $level }. Você pode alterar isso em Ajustes.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } pede { $access }.
agent-access-body = Se você permitir, o dispositivo recebe o nível { $level }. Você pode alterar isso em Ajustes.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] O ícone da barra de menus está oculto
    [windows] O ícone da área de notificação está oculto
   *[other] O ícone da bandeja do sistema está oculto
}
agent-hidden-body = Para mostrá-⁠lo novamente, abra Ajustes › Outros dispositivos.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = O servidor do { -brand-name } não foi desativado
agent-not-off-body = Ele ainda compartilha suas bibliotecas. { $reason }
# The buttons of the notification of a request.
agent-allow = Permitir
agent-deny = Negar
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
