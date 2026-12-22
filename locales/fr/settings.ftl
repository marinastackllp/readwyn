## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Texte
settings-accessibility-seeing = Vision
settings-accessibility-motion = Animations
settings-accessibility-sound = Son
settings-larger-text = Texte plus grand
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Un texte plus grand dans l’app et dans les livres. Aussi dans le menu Présentation.
   *[other] Un texte plus grand dans l’app et dans les livres. { $larger } et { $smaller } le modifient aussi.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Désactivé
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent } %
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } sur { $count }
settings-easy-books = Livres faciles à lire
settings-easy-books-explanation = Les livres s’ouvrent dans le style de lecture Lisible : une police claire, avec plus d’espace. Une autre police, un autre espacement ou une autre marge le désactive.
settings-stronger-contrast = Contraste renforcé
settings-stronger-contrast-explanation = Des bords et des lignes plus marqués, et la page Contraste élevé dans le lecteur.
settings-shapes = Des formes, pas seulement des couleurs
settings-shapes-explanation = Le statut de lecture et les erreurs affichent une forme ou un mot.
settings-less-motion = Moins d’animations
settings-less-motion-explanation = Ni enroulement de page ni glissement. La bibliothèque 3D utilise un fondu au lieu d’un glissement.
settings-sound-cues = Repères sonores dans la bibliothèque 3D
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Vous entendez le bord d’un rayon, la fin d’une rangée et une porte, depuis l’endroit où ils se trouvent.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] Au départ, suit le réglage « Augmenter le contraste » de ce Mac.
    [windows] Au départ, suit le réglage « Thèmes de contraste » de cet ordinateur.
   *[other] Au départ, suit le réglage « Contraste élevé » de cet ordinateur.
}
settings-motion-system = { $system ->
    [mac] Au départ, suit le réglage « Réduire les animations » de ce Mac.
    [windows] Au départ, suit le réglage « Effets d’animation » de cet ordinateur.
   *[other] Au départ, suit le réglage des animations du bureau.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = Au départ, suit le réglage « Différencier sans couleur » de ce Mac.
# The line at the foot of the tab.
settings-accessibility-foot = Les modifications s’appliquent immédiatement.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Naturelle
settings-voice-standard = Standard

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Nom
settings-mod-save = Enregistrer
settings-mod-cancel = Annuler
settings-mod-settings = Réglages
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Ouvre un menu de choix.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Enregistré. Une modification dans les Réglages s’applique immédiatement.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Thème
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = Les couleurs des fenêtres. Un livre les prend aussi, sauf si vous l’ouvrez et choisissez une autre couleur de page dans Texte.
settings-appearance-accent-colour = Couleur d’accentuation
settings-appearance-show-progress-under-covers = Afficher la progression sous les couvertures
settings-appearance-bar-under-each-book-you = Une barre sous chaque livre que vous lisez.
settings-appearance-show-counts-sidebar = Afficher les nombres dans la barre latérale
settings-appearance-show-covers-larger = Afficher les couvertures en plus grand
settings-appearance-fewer-books-row-more-each = Moins de livres par ligne, des couvertures plus grandes.
settings-appearance-library = Bibliothèque
settings-appearance-changes-apply-right-away = Les modifications s’appliquent immédiatement.
settings-appearance-about-app = À propos de { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Raccourcis clavier
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = Aide de { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = Introduction à { -brand-name }

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = ouverte
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Ouvrir
settings-libraries-rename = Renommer…
settings-libraries-stop = Arrêter
settings-libraries-compact = Libérer de l’espace
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Supprimer…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Afficher dans le Finder
    [windows] Afficher dans l’Explorateur de fichiers
   *[other] Afficher dans le dossier
}
settings-libraries-create = Créer
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Nom de la nouvelle bibliothèque
settings-libraries-new-name-hint-spoken = Saisissez le nom, puis appuyez sur Retour pour créer la bibliothèque.
settings-libraries-cancel = Annuler
settings-libraries-create-library = Créer une bibliothèque…
settings-libraries-import-from-calibre = Importer depuis calibre…
settings-libraries-libraries = Bibliothèques
settings-libraries-storage = Stockage
settings-libraries-app-keeps-every-change-log = { -brand-name } conserve chaque modification dans un journal, pour que les autres appareils puissent se mettre à jour. Un livre retiré reste dans le journal, avec ses fichiers, jusqu’à ce que vous libériez l’espace de sa bibliothèque.
settings-libraries-compact-deletes-removed-books = Cliquez sur « Libérer de l’espace » dans la ligne d’une bibliothèque ci-dessus. Cela supprime définitivement les livres retirés. Les autres livres, les surlignages et les notes restent.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Services de lecture
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = La synchronisation avec un service de lecture se lance depuis l’écran Synchronisation, dans Services de lecture.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Ligne de commande
settings-command-line-intro = Utilisez vos bibliothèques depuis Terminal, ou laissez un agent IA les utiliser, avec readwyn-cli.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Installer…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = Installer readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = Installation…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = Installer place readwyn-cli dans { $folder }, pour que Terminal le trouve par son nom. macOS demande votre mot de passe.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } est un autre programme. Installer le remplace.
# The line of the group when the link leads to this app.
settings-command-line-installed = Installé. Tapez readwyn-cli help dans Terminal pour voir les commandes.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Copier la commande
settings-command-line-copied = Copiée
settings-command-line-copy-note = Exécutez cette commande dans Terminal, pour que Terminal trouve readwyn-cli par son nom.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli lit les livres de votre dossier Téléchargements. Ajoutez un dossier pour qu’il puisse lire et écrire les fichiers qu’il contient.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Ajouter un dossier…
settings-command-line-allow-folder = Autoriser
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Retirer
settings-command-line-remove-folder-spoken = Retirer { $folder }
settings-libraries-disconnect = Se déconnecter…
settings-libraries-allow-access-browser-then-click = Autorisez l’accès dans le navigateur, puis cliquez sur « Terminer la connexion ».
settings-libraries-finish-connecting = Terminer la connexion
settings-libraries-not-connected = Non connecté
settings-libraries-connect = Se connecter…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Nécessite une clé de développeur
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Ajouter une clé…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Clé de développeur…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = Clé de développeur { $service }
settings-service-key-intro = { $service } ne donne plus de nouvelles clés de développeur. Si vous avez une clé et son secret, { -brand-name } synchronise votre compte { $service } avec eux.
# The label of the field of the key.
settings-service-key-key = Clé
# The label of the field of the secret of the key.
settings-service-key-secret = Secret
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } vérifie la clé avec { $service } et la conserve dans le trousseau de ce Mac.
   *[other] { -brand-name } vérifie la clé avec { $service } et la conserve dans le stockage sécurisé de cet ordinateur.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } vérifie la clé avec { $service } et la conserve sur { $name }.
# The note of a connected account.
settings-service-key-disconnects = Votre compte { $service } est connecté avec la clé actuelle. Une autre clé le déconnecte : reconnectez-vous après l’enregistrement.
settings-service-key-remove = Retirer la clé
settings-service-key-cancel = Annuler
settings-service-key-save = Enregistrer
# The button Save while the app checks the key with the service.
settings-service-key-checking = Vérification…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Espace
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = L’espace de chaque bibliothèque
settings-library3d-look-speed = Vitesse du regard
settings-library3d-slower = Plus lent
settings-library3d-faster = Plus rapide
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Déplacements
settings-library3d-materials = Matériaux
settings-library3d-changes-apply-right-away = Les modifications s’appliquent immédiatement.
settings-library3d-remove = Retirer…
settings-library3d-stop = Arrêter
settings-library3d-automatic-chooses-space-from-number = Le mode Automatique choisit l’espace selon le nombre de livres. Vous pouvez choisir un espace plus grand, mais pas plus petit : chaque livre a toujours sa place.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …car le bien croissant du monde dépend en partie d’actes qui n’entrent pas dans l’histoire ; et si les choses ne vont pas aussi mal pour vous et pour moi qu’elles auraient pu aller, nous le devons pour moitié au nombre de ceux qui ont vécu fidèlement une vie cachée, et qui reposent dans des tombes que personne ne visite.
settings-reading-text = Texte
settings-reading-two-pages-when-window-wide = Deux pages quand la fenêtre est large
settings-reading-side-by-side-from-1000 = Côte à côte à partir de 1 000 px, comme un livre ouvert.
settings-reading-always-one-page = Toujours une page
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Pages
settings-reading-turning-pages = Tourner les pages
settings-reading-animation = Transition de page
settings-reading-slide-cover-fade-curl-flip = Glissement, Recouvrement, Fondu, Enroulement, Bascule ou Aucune
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = « Moins d’animations » est activé : les pages tournent en fondu.
settings-reading-turn-page-click-its-left = Tourner la page d’un clic sur son côté gauche ou droit
settings-reading-look-up = Chercher
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = Le premier qui contient le mot
settings-reading-speak = Écouter
settings-reading-one-voice-each-language = Une voix pour chaque langue
settings-reading-font = Police
settings-reading-size = Taille
settings-reading-line-spacing = Interligne
settings-reading-margins = Marges
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Taille du texte en points
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } sur { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Couleur de la page
settings-reading-look-speed = Vitesse du regard
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Cran { $stop } sur { $count }, du plus lent au plus rapide
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Prêt
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = Les touches Flèche haut et Flèche bas le déplacent dans la liste
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Prêt
settings-reading-remove = Retirer…
settings-reading-stop = Arrêter

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Changer…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Voix…
settings-speak-another-language = Autre langue…
settings-speak-open-spoken-content-settings = Ouvrir les réglages Contenu énoncé
settings-speak-stop = Arrêter
settings-speak-remove = Retirer…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = les voix naturelles

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = Aucune liseuse ne s’est encore synchronisée. Branchez une liseuse Kobo ou Kindle avec un câble USB pour la synchroniser.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = La liseuse { $name } est connectée. Elle s’affichera ici après sa première synchronisation ou son premier envoi.
settings-ereaders-connected = ● Connectée
settings-ereaders-rename = Renommer…
settings-ereaders-forget = Oublier…
settings-ereaders-your-e-readers = Vos liseuses
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = Afficher « Synchronisation » avec le nombre de modifications
settings-ereaders-stay-where-i-am = Rester où je suis
settings-ereaders-sidebar-still-shows-device-its = La barre latérale continue d’afficher l’appareil et ses modifications.
settings-ereaders-when-e-reader-connects = Quand une liseuse se connecte
settings-ereaders-sending-books = Envoi des livres
settings-ereaders-convert-epub-kepub-kobo-e = Convertir les EPUB en KEPUB à l’envoi
settings-ereaders-same-text-kobos-page-numbers = Le même texte, avec les numéros de page et les statistiques de lecture de Kobo.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Envoyer les livres Kindle comme
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Livres
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Le Kindle les range dans Livres.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Le Kindle affiche la couverture du fichier du livre.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Documents personnels
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Le Kindle les range dans Documents.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Le Kindle affiche la couverture du fichier du livre.
settings-ereaders-syncing = Synchronisation
settings-ereaders-defaults-each-review-can-change = Valeurs par défaut ; chaque vérification peut les changer
settings-ereaders-merge-highlights-notes-words-instead = Fusionner les surlignages, les notes et les mots
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Si l’option est désactivée, ils sont remplacés : chaque livre de la cible devient exactement identique à la source.
settings-ereaders-keep-finished-books = Conserver le statut des livres terminés
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = Le sens Appareil → { -brand-name } ne modifie pas le statut, la progression ni le temps de lecture d’un livre lu à 100 % dans { -brand-name }.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Si l’option est désactivée, ils sont remplacés : chaque livre de la cible devient exactement identique à la source.
settings-ereaders-backups = Sauvegardes
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Avant qu’une synchronisation écrive sur une liseuse, ou qu’un envoi change la base de données d’une liseuse Kobo, { -brand-name } enregistre sur ce Mac une copie de chaque fichier que l’écriture change.
   *[other] Avant qu’une synchronisation écrive sur une liseuse, ou qu’un envoi change la base de données d’une liseuse Kobo, { -brand-name } enregistre sur cet ordinateur une copie de chaque fichier que l’écriture change.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Afficher les sauvegardes dans le Finder
    [windows] Afficher les sauvegardes dans l’Explorateur de fichiers
   *[other] Afficher le dossier des sauvegardes
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = Non connectée. Branchez-la pour restaurer une sauvegarde.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Autres sauvegardes { $maker }
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = La base de données Kobo
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] { $count } fichier : { $names }
    [many] { $count } de fichiers : { $names }
   *[other] { $count } fichiers : { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } et { $more } autres
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Afficher les { $count } sauvegardes
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Restaurer…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Restaurer la sauvegarde ({ $time }) sur { $device }…
# The button while its restore runs.
settings-ereaders-restoring = Restauration…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Branchez la liseuse { $device } pour restaurer cette sauvegarde.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Pour restaurer cette sauvegarde, branchez la liseuse { $maker } dont elle provient.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Branchez une seule liseuse { $maker } pour restaurer cette sauvegarde.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = La liseuse { $device } est connectée, mais { -brand-name } ne peut pas la lire pour l’instant. Ouvrez Synchronisation pour voir pourquoi.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = Restaurer la sauvegarde ({ $time }) sur { $device } ?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = La base de données de la sauvegarde remplace celle de { $device } : la liseuse Kobo perd la progression, les surlignages et les notes qu’elle a reçus après la sauvegarde. { -brand-name } enregistre d’abord la base de données de la liseuse Kobo dans une nouvelle sauvegarde, en haut de cette liste. Pour annuler la restauration, restaurez cette sauvegarde.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = La sauvegarde remet ses fichiers sur { $device } : { $files }. La liseuse { $maker } perd la progression, les surlignages et les notes de ces fichiers qu’elle a reçus après la sauvegarde. { -brand-name } enregistre d’abord les fichiers que la restauration remplace dans une nouvelle sauvegarde, en haut de cette liste. Pour annuler la restauration, restaurez cette sauvegarde.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = Pour garder votre lecture dans { -brand-name }, lancez d’abord la synchronisation Appareil → { -brand-name }.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Synchroniser d’abord, puis restaurer
settings-ereaders-restore-now = Restaurer sans synchroniser
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Restaurer
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = Sauvegarde ({ $time }) restaurée sur { $device }. La sauvegarde ({ $new }) contient ce que la restauration a remplacé : restaurez-la pour annuler la restauration.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = La liseuse { $device } avait déjà les fichiers de la sauvegarde ({ $time }). Rien n’a changé.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = Serveur { -brand-name }
settings-devices-show-libraries-from = Afficher les bibliothèques de
settings-devices-your-access = Votre accès
settings-devices-offline-books = Livres hors ligne
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Désactivé tant que ce Mac affiche les bibliothèques d’un autre appareil.
   *[other] Désactivé tant que cet ordinateur affiche les bibliothèques d’un autre appareil.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] Le serveur partage les bibliothèques de ce Mac. Choisissez « Ce Mac » ci-dessus pour l’activer et associer des appareils.
   *[other] Le serveur partage les bibliothèques de cet ordinateur. Choisissez « Cet ordinateur » ci-dessus pour l’activer et associer des appareils.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] Activé. D’autres appareils peuvent toujours ouvrir les bibliothèques de ce Mac.
   *[other] Activé. D’autres appareils peuvent toujours ouvrir les bibliothèques de cet ordinateur.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] Le serveur partage les bibliothèques de ce Mac. Choisissez « Ce Mac » ci-dessus pour le désactiver ou pour associer des appareils.
   *[other] Le serveur partage les bibliothèques de cet ordinateur. Choisissez « Cet ordinateur » ci-dessus pour le désactiver ou pour associer des appareils.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Réseau
settings-devices-paired-devices = Appareils associés
settings-devices-reader-apps = Apps de lecture
settings-devices-while-server-shows-who-connected = Quand le serveur est activé. Indique qui est connecté et permet d’associer un appareil.
settings-devices-loading = Chargement…
settings-devices-on = Activé
settings-devices-off = Désactivé
settings-devices-no-other-device-can-open = { $system ->
    [mac] Aucun autre appareil ne peut ouvrir les bibliothèques de ce Mac. Activez le serveur pour les partager avec les appareils que vous associez.
   *[other] Aucun autre appareil ne peut ouvrir les bibliothèques de cet ordinateur. Activez le serveur pour les partager avec les appareils que vous associez.
}
settings-devices-this-mac = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}
settings-devices-another-device = Un autre appareil
settings-devices-address = Adresse
settings-devices-connect = Se connecter
settings-devices-pair = Associer
settings-devices-choose-allow-there-notification-settings = Choisissez « Autoriser » sur l’autre appareil, dans la notification ou dans Réglages › Autres appareils.
settings-devices-pairing-number = Numéro d’association
settings-devices-cancel = Annuler
settings-devices-try-again = Réessayer
settings-devices-disconnect = Se déconnecter…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Tout retirer…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Port des appareils
settings-devices-turn-app-server-let-other = Activez le serveur { -brand-name } pour permettre aux autres appareils de se connecter.
settings-devices-devices-below-connect-again-when = Les appareils ci-dessous se reconnectent quand le serveur est activé.
settings-devices-turn-on = Activer
settings-devices-deny = Refuser
settings-devices-allow = Autoriser
settings-devices-no-device-paired-yet = Aucun appareil n’est encore associé.
settings-devices-pair-a-device = Associer un appareil…
settings-devices-remove = Retirer…
settings-devices-copy = Copier
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] Seul ce Mac peut joindre le serveur. Choisissez d’abord un réseau dans « Réseau ».
   *[other] Seul cet ordinateur peut joindre le serveur. Choisissez d’abord un réseau dans « Réseau ».
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Fonctionne une seule fois, pendant les 10 prochaines minutes, même après un clic sur « Terminé ».
settings-devices-new-code = Nouveau code
settings-devices-pair-a-device-2 = Associer un appareil
settings-devices-other-device-connect-then-code = Sur l’autre appareil, ouvrez { -brand-name } › Réglages › Autres appareils, choisissez « Un autre appareil », saisissez l’adresse, puis cliquez sur « Se connecter ». Saisissez ensuite le code.
settings-devices-code = Code
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Accès
settings-devices-done = Terminé

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Chargement…
settings-reader-apps-share-reader-apps-opds = Partager avec les apps de lecture (OPDS)
settings-reader-apps-address = Adresse
settings-reader-apps-copy = Copier
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Port du catalogue
settings-reader-apps-other-names = Autres noms
settings-reader-apps-other-names-example = Par exemple : nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] Pour une app de lecture qui joint ce Mac par un autre nom, par exemple un nom donné par votre routeur. Séparez les noms par des virgules. L’adresse et le nom .local de ce Mac fonctionnent toujours.
   *[other] Pour une app de lecture qui joint cet ordinateur par un autre nom, par exemple un nom donné par votre routeur. Séparez les noms par des virgules. L’adresse et le nom .local de cet ordinateur fonctionnent toujours.
}
settings-reader-apps-no-reader-apps-yet-add = Aucune app de lecture pour l’instant. Ajoutez-en une pour obtenir son nom d’utilisateur et son mot de passe.
settings-reader-apps-add-a-reader-app = Ajouter une app de lecture…
settings-reader-apps-currently-reading = Lectures en cours
settings-reader-apps-remove = Retirer…
settings-reader-apps-name = Nom
settings-reader-apps-name-helps-you-tell-reader = Le nom vous aide à distinguer les apps de lecture.
settings-reader-apps-show-currently-reading = Afficher « Lectures en cours »
settings-reader-apps-reader-app-also-lists-books = L’app de lecture affiche aussi les livres que vous lisez en ce moment. Elle ne reçoit jamais votre progression, vos évaluations ni vos avis.
settings-reader-apps-add = Ajouter
settings-reader-apps-cancel = Annuler
settings-reader-apps-add-a-reader-app-2 = Ajouter une app de lecture
settings-reader-apps-app-makes-user-name-password = { -brand-name } crée un nom d’utilisateur et un mot de passe pour une seule app de lecture. Retirez l’app ici pour lui couper l’accès immédiatement.
settings-reader-apps-catalogue-off-turn-share-reader = Le catalogue est désactivé. Activez d’abord « Partager avec les apps de lecture ».
settings-reader-apps-user-name = Nom d’utilisateur
settings-reader-apps-password = Mot de passe
settings-reader-apps-shows-only-now-if-you = Ne s’affiche que maintenant. Si vous le perdez, retirez l’app de lecture et ajoutez-la de nouveau.
settings-reader-apps-done = Terminé
settings-reader-apps-reader-app-add-opds-catalogue = Dans l’app de lecture, ajoutez un catalogue OPDS et saisissez :

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Apparence
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = La langue de l’app, et les polices des langues de vos livres.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = Thème, couleur d’accentuation et bibliothèque : progression sous les couvertures, nombres dans la barre latérale et couvertures plus grandes.
settings-state-reading = Lecture
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Texte, pages, tourner les pages, chercher et « Écouter », avec les voix qui lisent les livres à voix haute. Pour une autre couleur de page, ouvrez un livre et choisissez-la dans Texte.
settings-state-accessibility = Accessibilité
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Texte plus grand, livres faciles à lire, contraste renforcé, formes, moins d’animations et repères sonores de la bibliothèque 3D.
settings-state-libraries = Bibliothèques
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Renommer et ouvrir des bibliothèques, libérer leur espace sur le disque, créer et supprimer des bibliothèques, afficher leurs dossiers et importer depuis calibre.
settings-state-3d-library = Bibliothèque 3D
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = L’espace de chaque bibliothèque, vitesse du regard, déplacements et matériaux. Les repères sonores sont dans Accessibilité.
settings-state-e-readers = Liseuses
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = Renommer ou oublier une liseuse, ce qui se passe quand une liseuse se connecte, l’envoi des livres, les valeurs par défaut de la synchronisation et les sauvegardes.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Services de lecture
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Connecter ou déconnecter Goodreads, et sa clé de développeur. La synchronisation se lance depuis l’écran Synchronisation.
settings-state-other-devices = Autres appareils
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = Les bibliothèques d’un autre ordinateur, l’association, le serveur { -brand-name } de cet ordinateur et les apps de lecture.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Barre des menus
    [windows] Zone de notification
   *[other] Barre d’état système
}
settings-state-tray-option = { $system ->
    [mac] Afficher l’icône de { -brand-name } dans la barre des menus
    [windows] Afficher l’icône de { -brand-name } dans la zone de notification
   *[other] Afficher l’icône de { -brand-name } dans la barre d’état système
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] L’icône de la barre des menus est masquée. Pour l’afficher de nouveau, activez « Afficher l’icône de { -brand-name } dans la barre des menus ».
    [windows] L’icône de la zone de notification est masquée. Pour l’afficher de nouveau, activez « Afficher l’icône de { -brand-name } dans la zone de notification ».
   *[other] L’icône de la barre d’état système est masquée. Pour l’afficher de nouveau, activez « Afficher l’icône de { -brand-name } dans la barre d’état système ».
}
settings-state-colours-main-button-current-place = Colore le bouton principal, l’emplacement actuel et la progression.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Colore le bouton principal, l’emplacement actuel, la progression et l’icône de l’app dans le Dock.
settings-state-how-far-view-turns-when = L’ampleur de la rotation de la vue quand vous déplacez la souris, ou un doigt sur le pavé tactile, pendant que le pointeur est verrouillé.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = L’ampleur de la rotation de la vue quand vous déplacez la souris, ou un doigt sur le trackpad, pendant que le pointeur est verrouillé.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] Si « Réduire les animations » est activé dans Réglages Système › Accessibilité › Écran, le glissement vers un livre devient un bref fondu.
    [windows] Si « Effets d’animation » est désactivé dans Paramètres, le glissement vers un livre devient un bref fondu.
   *[other] Si les animations sont désactivées dans les réglages du bureau, le glissement vers un livre devient un bref fondu.
}
settings-state-nothing-to-free = Rien à libérer
settings-state-never-compacted = aucune libération
settings-state-on-this-mac-2 = { $system ->
    [mac] Sur ce Mac
   *[other] Sur cet ordinateur
}
settings-state-not-on-this-mac = { $system ->
    [mac] Pas sur ce Mac
   *[other] Pas sur cet ordinateur
}
settings-state-off = Désactivé
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] D’autres appareils peuvent ouvrir les bibliothèques de ce Mac. Le serveur continue de fonctionner quand vous quittez { -brand-name }, et il démarre à l’ouverture de session.
   *[other] D’autres appareils peuvent ouvrir les bibliothèques de cet ordinateur. Le serveur continue de fonctionner quand vous quittez { -brand-name }, et il démarre à l’ouverture de session.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] D’autres appareils peuvent ouvrir les bibliothèques de ce Mac pendant que { -brand-name } est ouvert. Désactivez puis réactivez le serveur { -brand-name } pour qu’il continue de fonctionner quand vous quittez l’app.
   *[other] D’autres appareils peuvent ouvrir les bibliothèques de cet ordinateur pendant que { -brand-name } est ouvert. Désactivez puis réactivez le serveur { -brand-name } pour qu’il continue de fonctionner quand vous quittez l’app.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Seul ce Mac peut joindre le serveur pour l’instant. Pour partager les bibliothèques avec un autre appareil, choisissez le réseau de ce Mac dans « Réseau ».
   *[other] Seul cet ordinateur peut joindre le serveur pour l’instant. Pour partager les bibliothèques avec un autre appareil, choisissez le réseau de cet ordinateur dans « Réseau ».
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] Le partage est en pause : ce Mac est sur un réseau où vous n’avez pas activé le partage. Les autres appareils de ce réseau ne peuvent pas le joindre.
   *[other] Le partage est en pause : cet ordinateur est sur un réseau où vous n’avez pas activé le partage. Les autres appareils de ce réseau ne peuvent pas le joindre.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = Partager sur ce réseau
settings-state-connected = Connecté
settings-state-never-connected = Jamais connecté
settings-state-1-week-ago = il y a 1 semaine
settings-state-just-now = À l’instant
settings-state-no-code-is-open = Aucun code n’est actif.
settings-state-waiting-other-device = En attente de l’autre appareil…
settings-state-no-libraries-yet = Aucune bibliothèque pour l’instant
settings-state-shelves-ratings-reviews-progress-dates = étagères, évaluations, avis et dates de lecture
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = Il ne pourra plus ouvrir ces bibliothèques tant qu’il ne sera pas de nouveau associé. Ce qu’il a enregistré reste ici.
settings-state-remove-device = Retirer l’appareil
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = Elle ne peut plus ouvrir le catalogue. Les livres qu’elle a téléchargés restent sur l’appareil.
settings-state-remove-reader-app = Retirer l’app de lecture
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = Ses synchronisations et ses options disparaissent. Ses livres, ses surlignages et ses données de lecture restent dans vos bibliothèques. Sa prochaine synchronisation l’ajoute de nouveau.
settings-state-forget-e-reader = Oublier la liseuse
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] Il sera supprimé de ce Mac. Vous pourrez le télécharger de nouveau.
   *[other] Il sera supprimé de cet ordinateur. Vous pourrez le télécharger de nouveau.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Retirer
settings-state-disconnect = Se déconnecter
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] Ce Mac affiche de nouveau ses propres bibliothèques. Pour vous reconnecter, saisissez l’adresse de l’appareil.
   *[other] Cet ordinateur affiche de nouveau ses propres bibliothèques. Pour vous reconnecter, saisissez l’adresse de l’appareil.
}
settings-state-forget = Oublier
settings-state-remove-all-offline-books = Retirer tous les livres hors ligne ?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Tout retirer
settings-state-remove-materials-3d-library = Retirer les matériaux de la bibliothèque 3D ?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Supprimer la bibliothèque
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = Elle ne contient aucun livre. Cette action est irréversible.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = Impossible de supprimer la seule bibliothèque. Créez d’abord une autre bibliothèque.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Attendez la fin de la tâche de cette bibliothèque.
settings-state-this-mac = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}
settings-state-wood-plaster-furniture-3d-libraries = Le bois, le plâtre et le mobilier de vos bibliothèques 3D. Une bibliothèque plus grande ne télécharge que ce qu’elle ajoute.
settings-state-not-downloaded-3d-library-asks = Non téléchargés. La bibliothèque 3D les demande quand vous l’ouvrez.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] Ce Mac uniquement
   *[other] Cet ordinateur uniquement
}
settings-devices-all-networks = Tous les réseaux
settings-devices-port-number-from-1-65535 = Le port est un nombre de 1 à 65535.
settings-devices-read-from-device-that-keeps = Lire depuis un appareil qui conserve vos bibliothèques. Les bibliothèques d’ici restent telles quelles.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Lire depuis un appareil qui conserve vos bibliothèques. Le serveur { -brand-name } n’a pas besoin d’être activé.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Démarrage…
settings-devices-stopping = Arrêt…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] Les apps de lecture comme KOReader, Thorium ou Moon+ Reader peuvent parcourir les bibliothèques de ce Mac et télécharger des livres. Elles ne changent rien.
   *[other] Les apps de lecture comme KOReader, Thorium ou Moon+ Reader peuvent parcourir les bibliothèques de cet ordinateur et télécharger des livres. Elles ne changent rien.
}
settings-reader-apps-turn-app-server-share-reader = Activez le serveur { -brand-name } pour partager avec les apps de lecture.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Télécharger
settings-reading-try-again = Réessayer

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = Déplacer { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Police : { $font }
settings-reading-page-turn-spoken = Transition de page : { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = L’animation d’une page qui tourne, et une page tournée d’un clic sur un côté de la page.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = La valeur par défaut pour chaque liseuse. « Options de cet appareil », sur la page Synchronisation d’une liseuse, la change pour cette liseuse.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } sur { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } sur { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = Pour une seule colonne qui défile, ouvrez un livre et choisissez Défilement dans Texte, Personnaliser, Mise en page.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Côte à côte, comme un livre ouvert.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = Une voix pour chaque langue.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } cherche un mot dans le premier dictionnaire de la liste qui le contient.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Ouverte. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Ouverte. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, liseuse connectée. { $line }.
settings-reading-remove-spoken = Retirer { $name }…
settings-reading-stop-spoken = Arrêter le téléchargement : { $name }
settings-reading-download-spoken = Télécharger { $name }
settings-reading-try-again-spoken = Réessayer le téléchargement : { $name }
settings-speak-change-spoken = Changer la voix ({ $language })…
settings-speak-play-sample = Lire un extrait de la voix ({ $language })
settings-speak-stop-sample = Arrêter l’extrait de la voix ({ $language })
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language } : { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language } : { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = Ouvrir « { $name } »
settings-libraries-rename-spoken = Renommer « { $name } »…
settings-libraries-compact-spoken = Libérer de l’espace dans « { $name } »
settings-libraries-delete-spoken = Supprimer « { $name } »…
settings-libraries-stop-spoken = Arrêter de libérer de l’espace dans « { $name } »
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Afficher « { $name } » dans le Finder
   *[other] Afficher le dossier de « { $name } »
}
settings-libraries-disconnect-spoken = Se déconnecter du service { $name }…
settings-libraries-connect-spoken = Se connecter à { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = Espace 3D de « { $name } » : { $tier }
settings-ereaders-rename-spoken = Renommer { $name }…
settings-ereaders-forget-spoken = Oublier { $name }…
settings-devices-listen-on-spoken = Réseau : { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Accès de l’appareil { $name } : { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Accès de l’appareil { $name }
settings-devices-deny-spoken = Refuser { $name }
settings-devices-allow-spoken = Autoriser { $name }
settings-devices-remove-spoken = Retirer { $name }…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Se déconnecter de l’appareil { $name }…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Code d’association
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Six chiffres. L’association commence après le sixième chiffre.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Vide. Par exemple : { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = Si l’autre appareil le demande, le code d’association vient ensuite.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Connecté
settings-devices-unreachable-spoken = Injoignable

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] Ce Mac :{ " " }
   *[other] Cet ordinateur :{ " " }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { " " }demande à se connecter

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] { $shown } bibliothèque
    [many] { $shown } bibliothèques
   *[other] { $shown } bibliothèques
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · sur « { $volume } »
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } à libérer
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = dernière libération : { $date }
settings-state-compacting = Libération d’espace · { $percent } %
# A day in a line, in lower case.
settings-state-today = aujourd’hui
settings-state-yesterday = hier
settings-state-days-ago = il y a { $days } jours
settings-state-weeks-ago = il y a { $weeks } semaines
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Dernière connexion : { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · dernière synchronisation le { $date }
settings-state-ereader-since = { $books } · synchronisation depuis le { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } sur ce Mac
   *[other] { $size } sur cet ordinateur
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = mise à jour : { $date }
settings-state-kept = { $size } conservés. Le téléchargement reprend à partir de là.
settings-state-offline-size = Environ { $size } pour une utilisation hors ligne
settings-state-getting-ready = Préparation en cours · { $percent } %
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Nouvelle tentative…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } Les { $size } déjà téléchargés sont conservés.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } sur { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = Actif · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = Actif. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = Sur { $name }
settings-state-connected-scope = Connecté · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = Retirer « { $name } » ?
settings-state-forget-quoted-title = Oublier « { $name } » ?
settings-state-remove-title = Retirer { $name } ?
settings-state-dictionary-leaves = { $system ->
    [mac] Ses { $size } seront supprimés de ce Mac. Vous pourrez le télécharger de nouveau.
   *[other] Ses { $size } seront supprimés de cet ordinateur. Vous pourrez le télécharger de nouveau.
}
settings-state-voices-leave = { $system ->
    [mac] Leurs { $size } seront supprimés de ce Mac. Vous pourrez les télécharger de nouveau.
   *[other] Leurs { $size } seront supprimés de cet ordinateur. Vous pourrez les télécharger de nouveau.
}
settings-state-disconnect-service-title = Se déconnecter du service { $name } ?
settings-state-disconnect-service = { -brand-name } arrête la synchronisation avec { $name }. Vos livres et leurs données de lecture restent.
settings-state-disconnect-title = Se déconnecter de « { $name } » ?
settings-state-forget-server = { $system ->
    [mac] Ce Mac oublie la clé de l’appareil { $name }. Refaites l’association pour utiliser ses bibliothèques. Ne le faites que si l’appareil { $name } a reçu une nouvelle clé, par exemple après une réinstallation.
   *[other] Cet ordinateur oublie la clé de l’appareil { $name }. Refaites l’association pour utiliser ses bibliothèques. Ne le faites que si l’appareil { $name } a reçu une nouvelle clé, par exemple après une réinstallation.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. Les modifications faites hors ligne sont quand même envoyées à { $name } à son retour.
settings-state-materials-leave = { $system ->
    [mac] Leurs { $size } seront supprimés de ce Mac. La bibliothèque 3D les redemande quand elle en a besoin.
   *[other] Leurs { $size } seront supprimés de cet ordinateur. La bibliothèque 3D les redemande quand elle en a besoin.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Réinitialiser…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Réinitialiser
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = Réinitialiser les réglages du serveur { -brand-name } ?
settings-state-reset-server-settings = Le serveur { -brand-name } reprend les réglages par défaut : il est désactivé, et les autres appareils ne peuvent pas se connecter tant que vous ne l’activez pas. Les appareils associés et les apps de lecture restent. { -brand-name } garde l’ancien fichier sous un nouveau nom dans le même dossier.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = Réinitialiser la clé de ce serveur ?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } crée une nouvelle clé pour ce Mac. Chaque appareil associé refuse alors ce Mac : sur chacun, choisissez « Oublier », puis associez-le de nouveau. Les apps de lecture restent. { -brand-name } garde l’ancienne clé sous un nouveau nom.
   *[other] { -brand-name } crée une nouvelle clé pour cet ordinateur. Chaque appareil associé refuse alors cet ordinateur : sur chacun, choisissez « Oublier », puis associez-le de nouveau. Les apps de lecture restent. { -brand-name } garde l’ancienne clé sous un nouveau nom.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = Réinitialiser l’accès à vos dossiers ?
settings-state-reset-folder-access = { -brand-name } oublie les dossiers, les bibliothèques calibre et les liseuses que vous avez autorisés. Sélectionnez chacun d’eux de nouveau quand { -brand-name } le demande. { -brand-name } garde l’ancien fichier sous un nouveau nom dans le même dossier.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = Supprimer « { $name } » ?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] { $books } disparaît définitivement, avec ses surlignages, ses notes et sa progression, sur chaque appareil. Cela libère { $size }. Cette action est irréversible.
    [many] { $books } disparaissent définitivement, avec leurs surlignages, leurs notes et leur progression, sur chaque appareil. Cela libère { $size }. Cette action est irréversible.
   *[other] { $books } disparaissent définitivement, avec leurs surlignages, leurs notes et leur progression, sur chaque appareil. Cela libère { $size }. Cette action est irréversible.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = Déplacer « { $name } »

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Défini depuis { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] Appareil trouvé : { $name }. Il doit d’abord connaître ce Mac.
   *[other] Appareil trouvé : { $name }. Il doit d’abord connaître cet ordinateur.
}
settings-devices-forget-device = Oublier { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] Demander plutôt à { $name } d’autoriser ce Mac
   *[other] Demander plutôt à { $name } d’autoriser cet ordinateur
}
settings-devices-waiting-for = En attente de l’appareil { $name }
settings-devices-unreachable-at = Injoignable · { $address }
settings-devices-connected-at = Connecté · { $address }
settings-devices-asked = Vous avez demandé { $access } à { $name }. La réponse sera donnée sur l’autre appareil.
settings-devices-offline-note = Activez « Disponible hors ligne » dans le menu … d’un livre. La progression, les surlignages et les notes faits hors ligne sont envoyés à { $name } à son retour.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { " " }demande { $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = Actuellement : { $level } · { $when }
settings-devices-paired = L’appareil { $name } est associé.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } demande à se connecter. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Numéro d’association { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } demande { $access }. { $when }. Accès actuel : { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Votre accès : { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = L’appareil { $name } est associé, avec { $access }.
settings-devices-answer-not-paired-spoken = L’appareil { $name } n’est pas associé.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } a désormais { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } conserve { $access }.
