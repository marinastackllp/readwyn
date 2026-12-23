## The background server: the menu bar icon of macOS and the tray icon of Linux, and the
## notifications of the server (crates/ryn-app/src/agent.rs and agent_linux.rs, the boards
## SettingsMacs.dc.html, LibraryPairRequest.dc.html, and LinuxTray.dc.html of
## design/quire/).

# The name of the icon and of its menu, and its tooltip.
agent-name = Serveur { -brand-name }
# The first line of the menu, with a green dot.
agent-running = Le serveur { -brand-name } est actif
agent-open-app = Ouvrir { -brand-name }
agent-pair-device = Associer un appareil…
agent-connected-devices = Appareils connectés…
agent-turn-off = Désactiver le serveur { -brand-name }
agent-hide-icon = Ne plus afficher cette icône
# The notification of a request to pair: the title, and the body with the pairing number
# ("123 456"), the check of the number (server-same-number), and the level that Allow
# gives.
agent-pair-title = { $name } demande à se connecter.
agent-pair-body = Numéro d’association : { $number }. { $check } Cet appareil obtient le niveau { $level }. Vous pouvez le changer dans les Réglages.
# The notification of a request for more access: "Living room iMac asks for Read access."
agent-access-title = { $name } demande { $access }.
agent-access-body = « Autoriser » lui donne le niveau { $level }. Vous pouvez le changer dans les Réglages.
# The notification after "Don’t show this icon".
agent-hidden-title = { $system ->
    [mac] L’icône de la barre des menus est masquée
    [windows] L’icône de la zone de notification est masquée
   *[other] L’icône de la barre d’état système est masquée
}
agent-hidden-body = Pour l’afficher de nouveau, ouvrez Réglages › Autres appareils.
# The notification after "Turn off Readwyn server" failed: the server runs on. `$reason` is
# the error, in whole sentences (fault.ftl, core-file-unreadable).
agent-not-off-title = Le serveur { -brand-name } n’a pas été désactivé
agent-not-off-body = Il partage toujours vos bibliothèques. { $reason }
# The buttons of the notification of a request.
agent-allow = Autoriser
agent-deny = Refuser
# The name of the app that sends the notifications on Linux.
agent-app-name = { -brand-name }
