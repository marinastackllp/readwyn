## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Statut
sync-field-progress = Progression
sync-field-rating = Évaluation
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Temps de lecture
# What a row of the preview does.
sync-action-add = Ajouter
sync-action-update = Mettre à jour
sync-action-delete = Supprimer
sync-action-keep = Conserver
sync-action-set = Définir
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Ajout
sync-change-update = Mise à jour
sync-change-delete = Suppression
sync-change-keep = Conservation
# The thing that a change changes: "Add · Note".
sync-item-note = Note
sync-item-highlight = Surlignage
sync-item-colour = Couleur
sync-item-date = Date
sync-item-word = Mot
sync-item-shelf = Étagère

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Modèle
sync-feature-firmware = Version du micrologiciel
sync-feature-progress = Progression
sync-feature-status = Statut de lecture
sync-feature-rating = Évaluation
sync-feature-time-read = Temps de lecture
sync-feature-progress-to-device = Progression vers l’appareil
sync-feature-reading-to-device = Statut de lecture, évaluation et temps de lecture vers l’appareil
sync-feature-highlight-colours = Couleurs de surlignage
sync-feature-highlight-deletions = Suppressions de surlignages
sync-feature-highlights-to-device = Surlignages et notes vers l’appareil
sync-feature-my-words = Mes mots
sync-feature-my-words-to-device = Mes mots vers l’appareil
sync-feature-collections = Étagères comme collections
sync-feature-collections-to-device = Étagères vers l’appareil
# The title of a sync in the history.
sync-record-from-device = Appareil → { -brand-name }
sync-record-to-device = { -brand-name } → Appareil
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = Fichier
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = la progression
sync-carries-highlights = les surlignages
sync-carries-notes = les notes
sync-carries-status = le statut
sync-carries-rating = l’évaluation
# How long the reader read the book.
sync-carries-time-read = le temps de lecture
sync-carries-shelves = les étagères
sync-carries-my-words = Mes mots

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Appareil → { -brand-name }
sync-rules-app-device = { -brand-name } → Appareil
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Vérifier à nouveau
sync-rules-review = Vérifier
sync-rules-counted-again-after-last-sync = Modifications recomptées après la dernière synchronisation.
sync-rules-connected = Connecté
sync-rules-app-can-see-model-books = Une fois l’accès donné, { -brand-name } peut voir le modèle et vos livres.
sync-rules-not-yet-added-by-device = pas encore ajouté par l’appareil
sync-rules-not-opened = non ouvert
sync-rules-on-the-sd-card = sur la carte SD
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Étagères, évaluations, avis et dates de lecture
sync-rules-convert-epub-kepub-when-sending = Convertir les EPUB en KEPUB à l’envoi
sync-rules-kobos-own-format-better-page = Le format propre à Kobo : de meilleurs numéros de page et de meilleures statistiques de lecture. Le texte reste le même.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Envoyer les livres comme documents personnels
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Le Kindle les range dans Documents, pas dans Livres.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Conserver le statut des livres terminés
sync-rules-device-app-leaves-out-status = Le sens Appareil → { -brand-name } ne modifie pas le statut, la progression ni le temps de lecture d’un livre lu à 100 % dans { -brand-name }.
sync-rules-merge-highlights-notes-words = Fusionner les surlignages, les notes et les mots
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Si l’option est désactivée, ils sont remplacés : chaque livre de la cible devient exactement identique à la source.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Autorisez l’accès dans le navigateur, puis terminez la connexion.
sync-rules-not-connected = Non connecté
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Nécessite une clé de développeur · Réglages › Services de lecture
sync-rules-connected-needs-access = Connecté · accès requis
sync-rules-connected-up-to-date = Connecté · à jour
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = Connecté · occupé
sync-rules-connected-in-use = Connecté · utilisé ailleurs
sync-rules-connected-no-permission = Connecté · pas d’autorisation
sync-rules-connect-kobo-kindle-usb-cable = Branchez une liseuse Kobo ou Kindle avec un câble USB
sync-rules-in-app = dans { -brand-name }
sync-rules-on-the-device = sur l’appareil
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = Aucun
sync-rules-no-note = Aucune note
sync-rules-a-shelf-in-app = une étagère dans { -brand-name }
sync-rules-not-device-replacing-deletes-here = Absent de l’appareil. Le remplacement le supprime ici.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = aucune cochée

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Connecté.
sync-state-allow-access-browser-then-click = Autorisez l’accès dans le navigateur, puis cliquez sur « Terminer la connexion ».
sync-state-disconnected = Déconnecté.
sync-state-apply = Appliquer

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Synchronisation
sync-screen-eject-device = Éjecter l’appareil
sync-screen-no-device-connected = Aucun appareil connecté
sync-screen-connect-kobo-kindle-sync-reads = Branchez votre Kobo ou votre Kindle avec un câble USB. Sur une liseuse Kobo, touchez « Connecter » sur son écran. Une synchronisation ne fait que lire l’appareil tant que vous ne l’avez pas vérifiée.
sync-screen-options = Options
sync-screen-your-devices = Vos liseuses
sync-screen-finder-window-opens-at-device = Une fenêtre du Finder s’ouvre sur l’appareil. Cliquez sur « Autoriser ».
sync-screen-choose-what-to-sync = Choisir ce qu’il faut synchroniser
sync-screen-run-either-direction-first-only = Lancez d’abord l’un ou l’autre sens, ou un seul. Vous voyez chaque modification avant que quoi que ce soit ne soit écrit.
sync-screen-where-two-differ-target-takes = Là où les deux diffèrent, la cible prend la valeur de la source.
sync-screen-so-order-matters-after-you = L’ordre compte donc : après l’application d’un sens, l’autre recompte ses modifications.
sync-screen-up-to-date = À jour
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = Aucun livre n’est encore des deux côtés
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Envoyez d’abord un livre vers { $maker }
sync-screen-how-to-send = Une synchronisation ne copie pas de livres. Dans la bibliothèque, placez le pointeur sur une couverture et cliquez sur « { $button } ».
# The button of the notice: it shows the library.
sync-screen-open-library = Ouvrir la bibliothèque
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = Aucune modification
sync-screen-counting-changes = Comptage des modifications…
sync-screen-hide = Masquer
sync-screen-show = Afficher
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] La synchronisation l’ignore. Une synchronisation n’ajoute ni ne retire jamais de livres sur l’appareil : envoyez ou retirez un livre depuis la page du livre.
    [many] La synchronisation les ignore. Une synchronisation n’ajoute ni ne retire jamais de livres sur l’appareil : envoyez ou retirez un livre depuis la page du livre.
   *[other] La synchronisation les ignore. Une synchronisation n’ajoute ni ne retire jamais de livres sur l’appareil : envoyez ou retirez un livre depuis la page du livre.
}
sync-screen-keep-one-app-add-its = Pour en conserver un dans { -brand-name }, ajoutez son fichier avec « Ajouter des livres ». La prochaine synchronisation le prend alors en compte.
sync-screen-app-leaves-these-out-every = { -brand-name } exclut ces éléments de chaque synchronisation avec cet appareil.
sync-screen-options-for-this-device = Options de cet appareil
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Jusqu’à la première synchronisation ou au premier envoi de cet appareil, ces options changent les valeurs par défaut de Réglages › Liseuses, pour chaque liseuse qui n’a pas ses propres options.
sync-screen-reading-services = Services de lecture
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Se déconnecter…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Annuler
sync-screen-recent-syncs = Synchronisations récentes
sync-screen-wait = Attendre
sync-screen-stop-and-eject = Arrêter et éjecter
sync-screen-wait-sync-finish-before-you = Attendez la fin de la synchronisation avant de débrancher l’appareil, sinon il risque de perdre ses surlignages.
sync-screen-ejecting-the-device = Éjection de l’appareil
sync-screen-allow = Autoriser
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Renommer…
sync-screen-rename-spoken = Renommer { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Nom de l’appareil
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Enregistrer

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Fusionner les surlignages, les notes et les mots
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Conserver le statut des livres terminés
sync-review-review-the-sync = Vérifier la synchronisation
sync-review-nothing-change-device-app-agree = Rien à changer : l’appareil et { -brand-name } concordent.
sync-review-left-out = Exclus

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Expérimental

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Lecture de l’appareil
sync-ui-actions-syncing = Synchronisation
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Connexion en cours

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = appareil
sync-not-available = Non disponible sur votre { $maker }
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = Non disponible sur votre appareil
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = Votre { $maker } est occupé
sync-blocked-held = Un autre programme utilise votre { $maker }
sync-blocked-no-permission = { -brand-name } ne peut pas ouvrir votre { $maker }
sync-try-again = Réessayer
sync-changes = { $count ->
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
}
sync-in-books = { $count ->
    [one] dans { $count } livre
    [many] dans { $count } livres
   *[other] dans { $count } livres
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = Vérifier { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Modifications recomptées après la dernière synchronisation : { $books } ne recule plus.
sync-counted-again-many = Modifications recomptées après la dernière synchronisation : { $books } ne reculent plus.
sync-nothing-goes = Rien ne va de la bibliothèque vers votre { $maker }. La liste ci-dessous en donne les raisons.
# The same text for a device without a model name.
sync-nothing-goes-device = Rien ne va de la bibliothèque vers votre appareil. La liste ci-dessous en donne les raisons.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Envoyez et retirez des livres depuis leur page : les fichiers EPUB, PDF et TXT vont dans le dossier Books, et un livre d’une étagère dans un dossier de l’étagère. Rien d’autre ne va vers cette liseuse Tolino. La liste ci-dessous en donne les raisons.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } et { $last }
# $library is the name of the open library.
sync-bring = Ramener { $list } de votre { $maker } dans « { $library } ».
sync-send = Envoyer { $list } de « { $library } » vers votre { $maker }.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = Votre { $maker } ajoute les livres envoyés quand vous l’éjectez. Éjectez-le, laissez-le terminer, puis rebranchez-le pour envoyer ces modifications.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = Synchronisation appliquée { $when } : { $changes }.
sync-applied-unticked = { $applied } Modifications non cochées : { $count }.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] { $count } livre sur l’appareil
    [many] { $count } livres sur l’appareil
   *[other] { $count } livres sur l’appareil
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] { $count } envoyé, ajouté après l’éjection
    [many] { $count } envoyés, ajoutés après l’éjection
   *[other] { $count } envoyés, ajoutés après l’éjection
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Éjectez pour ajouter { $count } livre
    [many] Éjectez pour ajouter { $count } de livres
   *[other] Éjectez pour ajouter { $count } livres
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] { $count } autre liseuse est connectée
    [many] { $count } d’autres liseuses sont connectées
   *[other] { $count } autres liseuses sont connectées
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } libres
sync-firmware = micrologiciel { $version }
sync-since = synchronisé depuis le { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] { $count } livre synchronisé
    [many] { $count } livres synchronisés
   *[other] { $count } livres synchronisés
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Choisir ce qu’il faut synchroniser · { $changes }
sync-menu-sync-up-to-date = Choisir ce qu’il faut synchroniser · à jour
sync-connected-over = Connecté via { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = cette bibliothèque
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } sur { $device } n’est pas dans « { $library } »
    [many] { $books } sur { $device } ne sont pas dans « { $library } »
   *[other] { $books } sur { $device } ne sont pas dans « { $library } »
}
sync-read-on-device = lu à { $percent } sur l’appareil
# A time of a sync: "Today, 14:02".
sync-today-at = Aujourd’hui à { $time }
sync-yesterday-at = Hier à { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = aujourd’hui à { $time }
sync-yesterday-at-in-line = hier à { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date } à { $time }
sync-today = aujourd’hui
sync-yesterday = hier
sync-last-synced = dernière synchronisation : { $when }
sync-service-line = { $what } · dernière synchronisation : { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Terminer la connexion à { $name }
sync-connect = Se connecter à { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Ajouter une clé…
# The result of a sync in the list of recent syncs.
sync-applied = Synchronisation appliquée : { $changes }
sync-applied-left-out = Synchronisation appliquée : { $changes } · éléments exclus : { $left_out }
sync-books-changed = { $count ->
    [one] { $count } livre modifié
    [many] { $count } livres modifiés
   *[other] { $count } livres modifiés
}
sync-connected-changes = Connecté · { $changes } à vérifier
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Connecté · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] { $count } modification depuis votre { $maker }
    [many] { $count } modifications depuis votre { $maker }
   *[other] { $count } modifications depuis votre { $maker }
}
sync-changes-to-maker = { $count ->
    [one] { $count } modification vers votre { $maker }
    [many] { $count } modifications vers votre { $maker }
   *[other] { $count } modifications vers votre { $maker }
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Connecté · { $count } livre absent de cette bibliothèque
    [many] Connecté · { $count } livres absents de cette bibliothèque
   *[other] Connecté · { $count } livres absents de cette bibliothèque
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Dernière synchronisation : { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = « { $word } » reste { $place } ; la fusion ne supprime rien.
sync-on-maker = sur votre { $maker }
sync-shelf-stays = Le livre reste dans « { $shelf } » { $place } ; la fusion ne supprime rien.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = { $place }, que le livre quitte
sync-collection-on = une collection sur votre { $maker }
sync-moves-back = Votre { $maker } est en avance. Cette modification le ramène à { $to }. Lancez d’abord le sens Appareil → { -brand-name } pour conserver { $keep }.
sync-here = ici
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · modifié plus tard { $side }
sync-changed-later-on = · modifié plus tard { $side } ({ $date })
sync-not-in-app = Absent de { -brand-name }. Le remplacement le supprime de votre { $maker }.
sync-highlight-stays = Reste { $place } ; la fusion ne supprime rien.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = cochées : { $on }
sync-kept = conservés par la fusion : { $kept }
sync-ticked-of = { $on } sur { $all ->
    [one] { $all } modification cochée
    [many] { $all } modifications cochées
   *[other] { $all } modifications cochées
}
sync-left-out-word = Mot · « { $word } »
sync-left-out-highlight = Surlignage · { $title }
sync-left-out-shelf = Étagère · « { $shelf } »
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = Synchronisation appliquée depuis { $device } : { $changes }.
sync-applied-to = Synchronisation appliquée sur { $device } : { $changes }.
sync-backed-up-kobo = La base de données de l’appareil est sauvegardée.
sync-backed-up-kindle = Les fichiers de votre Kindle sont sauvegardés.
sync-review-subtitle = { $device } · cochez ce qu’il faut changer. Rien n’est écrit tant que vous n’appliquez pas.
sync-quote-note = Note : « { $note } »
sync-still-writing = { -brand-name } écrit encore sur votre { $maker }
sync-state-sent-received = Livres envoyés : { $sent }, livres reçus : { $received }.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] { $count } livre n’a pas été synchronisé. { $first }
    [many] { $count } livres n’ont pas été synchronisés. Le premier : { $first }
   *[other] { $count } livres n’ont pas été synchronisés. Le premier : { $first }
}
sync-state-ejected = L’appareil { $name } est éjecté. Vous pouvez le débrancher.
sync-state-apply-changes = { $count ->
    [one] Appliquer { $count } modification
    [many] Appliquer { $count } modifications
   *[other] Appliquer { $count } modifications
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Sélectionnez l’appareil { $name } lui-même.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { " " }· ces éléments ne se synchronisent pas
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = Donner à { -brand-name } l’accès à { $name }
sync-screen-pick-once = macOS vous demande de choisir l’appareil une seule fois. { -brand-name } s’en souvient : vous ne verrez plus ce message pour votre { $maker }.
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS vous demande de choisir l’appareil une seule fois. { -brand-name } s’en souvient : vous ne verrez plus ce message pour cet appareil.
sync-screen-select = Sélectionner { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = À jour. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = Aucun livre n’est encore des deux côtés. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = Comptage des modifications. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = Aucune modification. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] { $count } livre sur { $device } n’est pas dans cette bibliothèque
    [many] { $count } livres sur { $device } ne sont pas dans cette bibliothèque
   *[other] { $count } livres sur { $device } ne sont pas dans cette bibliothèque
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Modifications
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label } : { $content }
sync-review-change-spoken-hint = { $label } : { $content }. { $hint }
sync-review-values-spoken = { $old } devient { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, ajout
sync-review-change-changed-spoken = { $field }, modification
sync-review-change-deleted-spoken = { $field }, à supprimer
sync-review-change-kept-spoken = { $field }, à conserver
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = vers la page { $page }
sync-review-page-spoken = page { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] { $count } étoile
    [many] { $count } étoiles
   *[other] { $count } étoiles
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = synchronisé avec { -brand-name } depuis le { $date }
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = Si l’option est activée, les surlignages, les notes et les mots que seul le côté destinataire possède sont conservés. Si elle est désactivée, ils sont remplacés : chaque livre devient identique dans la bibliothèque et sur votre { $maker }.
sync-merge-spoken-from-device = Si l’option est activée, les surlignages, les notes et les mots que seule la bibliothèque possède sont conservés. Si elle est désactivée, ils sont remplacés : chaque livre de la bibliothèque devient exactement identique à celui de votre { $maker }.
sync-merge-spoken-to-device = Si l’option est activée, les surlignages, les notes et les mots que seul votre { $maker } possède sont conservés. Si elle est désactivée, ils sont remplacés : chaque livre de votre { $maker } devient exactement identique à celui de la bibliothèque.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = Si l’option est activée, les livres lus à 100 % dans la bibliothèque restent terminés : une synchronisation depuis votre { $maker } exclut leur statut, leur progression et leur temps de lecture. Si elle est désactivée, ces informations viennent de votre { $maker }, même pour un livre terminé.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Livres absents de cette bibliothèque
sync-device-book-spoken = { $title }, par { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary } : { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] statut
    [many] { $count } modifications du statut
   *[other] { $count } modifications du statut
}
sync-review-kind-progress = { $count ->
    [one] progression
    [many] { $count } modifications de la progression
   *[other] { $count } modifications de la progression
}
sync-review-kind-rating = { $count ->
    [one] évaluation
    [many] { $count } modifications de l’évaluation
   *[other] { $count } modifications de l’évaluation
}
sync-review-kind-time-read = { $count ->
    [one] temps de lecture
    [many] { $count } modifications du temps de lecture
   *[other] { $count } modifications du temps de lecture
}
sync-review-kind-highlight = { $count ->
    [one] { $count } surlignage
    [many] { $count } surlignages
   *[other] { $count } surlignages
}
sync-review-kind-note = { $count ->
    [one] { $count } note
    [many] { $count } notes
   *[other] { $count } notes
}
sync-review-kind-colour = { $count ->
    [one] { $count } couleur
    [many] { $count } couleurs
   *[other] { $count } couleurs
}
sync-review-kind-date = { $count ->
    [one] { $count } date
    [many] { $count } dates
   *[other] { $count } dates
}
sync-review-kind-word = { $count ->
    [one] { $count } mot
    [many] { $count } mots
   *[other] { $count } mots
}
sync-review-kind-shelf = { $count ->
    [one] { $count } étagère
    [many] { $count } étagères
   *[other] { $count } étagères
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · cochez les modifications à synchroniser. Rien n’est envoyé tant que vous ne synchronisez pas.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Pas encore sur { $service }
sync-service-review-removed-on-service = Retiré de { $service }
# $date is a short date: "20 Nov".
sync-service-review-changed-on = modifié sur { $service } le { $date }
sync-service-review-ticked-changes = { $on } sur { $all ->
    [one] { $all } modification cochée
    [many] { $all } modifications cochées
   *[other] { $all } modifications cochées
}
sync-service-review-sync-changes = { $count ->
    [one] Synchroniser { $count } modification
    [many] Synchroniser { $count } modifications
   *[other] Synchroniser { $count } modifications
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } effectue ces modifications ensemble.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Progression
sync-service-review-progress-tail = { "\u00A0" }· hors synchronisation
sync-service-review-progress-note = La synchronisation n’envoie pas la progression. Pour envoyer la progression d’un livre, utilisez « Envoyer la progression à { $service } » dans le menu du livre.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent } % · dernier envoi : { $last } % le { $date }
sync-service-review-progress-never = { $percent } % · jamais envoyée
sync-service-review-review-date = { $service } date un avis nouveau ou modifié du jour de sa réception.
sync-service-review-fetching = Récupération de vos étagères sur { $service }…
sync-service-review-fetching-note = { $service } n’accepte qu’une demande par seconde : une grande bibliothèque prend donc un certain temps.
sync-service-review-nothing = Rien à synchroniser
sync-service-review-nothing-note = Vos étagères, évaluations, avis et dates de lecture sont identiques dans { -brand-name } et sur { $service }.
sync-service-review-nothing-left-out-note = Les autres livres sont identiques dans { -brand-name } et sur { $service }.
sync-service-review-done = Terminé
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = Statut
sync-service-field-shelf = Étagère
sync-service-field-rating = Évaluation
sync-service-field-review = Avis
sync-service-field-spoilers = Spoilers
sync-service-field-date-read = Date de lecture
sync-service-spoilers-yes = Contient des spoilers
sync-service-spoilers-no = Aucun spoiler
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] { $count } livre a changé après la vérification et a été exclu : synchronisez à nouveau pour le voir.
    [many] { $count } livres ont changé après la vérification et ont été exclus : synchronisez à nouveau pour les voir.
   *[other] { $count } livres ont changé après la vérification et ont été exclus : synchronisez à nouveau pour les voir.
}
sync-service-review-sync-plain = Synchroniser
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Synchronisation avec { $service }…
sync-service-syncing-changes = { $count ->
    [one] { $count } modification cochée
    [many] { $count } modifications cochées
   *[other] { $count } modifications cochées
} · rien d’autre ne change.
sync-service-syncing-send-take = Envoi de { $sent ->
    [one] { $sent } livre
    [many] { $sent } livres
   *[other] { $sent } livres
} et réception de { $taken ->
    [one] { $taken } livre
    [many] { $taken } livres
   *[other] { $taken } livres
}
sync-service-syncing-send = Envoi de { $sent ->
    [one] { $sent } livre
    [many] { $sent } livres
   *[other] { $sent } livres
}
sync-service-syncing-take = Réception de { $taken ->
    [one] { $taken } livre
    [many] { $taken } livres
   *[other] { $taken } livres
}
sync-service-syncing-note = { $service } n’accepte qu’une demande par seconde : chaque livre prend donc quelques secondes. Gardez l’app ouverte jusqu’à la fin de la synchronisation.
sync-service-syncing-button = Synchronisation…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Synchronisation avec { $service } terminée
sync-service-done-counts = { $sent ->
    [one] { $sent } livre envoyé
    [many] { $sent } livres envoyés
   *[other] { $sent } livres envoyés
}, { $received ->
    [one] { $received } livre reçu
    [many] { $received } livres reçus
   *[other] { $received } livres reçus
}
sync-service-done-sent-books = { $sent ->
    [one] { $sent } livre envoyé
    [many] { $sent } livres envoyés
   *[other] { $sent } livres envoyés
}
sync-service-done-received-books = { $received ->
    [one] { $received } livre reçu
    [many] { $received } livres reçus
   *[other] { $received } livres reçus
}
sync-service-done-nothing = Rien n’a été envoyé ni reçu.
sync-service-done-sent = Envoi vers { $service }
sync-service-done-received = Réception depuis { $service }
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
}
sync-service-done-didnt-sync = { " " }· ces livres ne se sont pas synchronisés
sync-service-done-added = Ajouté à { $service }
sync-service-left-unticked = Non coché. La prochaine vérification l’affiche à nouveau.
sync-service-left-changed = Modifié après la vérification. Synchronisez à nouveau pour voir la modification.
sync-service-left-while-syncing = Modifié pendant la synchronisation. La prochaine synchronisation envoie la modification.
