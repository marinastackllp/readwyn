## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Bibliothèque
window-place-notebook = Carnet
window-place-stats = Statistiques
window-place-health = Nettoyage
window-place-sync = Synchronisation
window-place-settings = Réglages
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
    [one] Bibliothèque, { $count } livre
    [many] Bibliothèque, { $shown } livres
   *[other] Bibliothèque, { $shown } livres
}
window-place-notebook-spoken = { $count ->
    [one] Carnet, { $count } surlignage
    [many] Carnet, { $shown } surlignages
   *[other] Carnet, { $shown } surlignages
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] { $count } mot
    [many] { $shown } mots
   *[other] { $shown } mots
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = Mes mots et vos notes sur les livres
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] { $count } livre terminé. Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
    [many] { $count } livres terminés. Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
   *[other] { $count } livres terminés. Un bref récit de votre année, carte par carte. Chaque année se trouve dans Statistiques.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] { $count } livre · Voir votre année
    [many] { $count } livres · Voir votre année
   *[other] { $count } livres · Voir votre année
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = Voir votre année
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device } : « Éjecter l’appareil », les options de cet appareil et la vérification de ses modifications.
window-place-health-spoken = { $count ->
    [one] Nettoyage, { $count } constat
    [many] Nettoyage, { $shown } constats
   *[other] Nettoyage, { $shown } constats
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Afficher la barre latérale
window-sidebar = Barre latérale
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Rechercher titres, auteurs, séries
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Rechercher titres, auteurs, séries
window-shelf-name-placeholder = Nouvelle étagère
window-find-author-placeholder = Rechercher un auteur
window-find-tag-placeholder = Rechercher une étiquette
window-review-placeholder = Qu’avez-vous pensé du livre ?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 énonce les touches de la fenêtre.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = Aucune bibliothèque
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, une bibliothèque de l’appareil { $device }, accès : { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Passer à une autre, ou en créer une nouvelle
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = Choisir une bibliothèque. Votre accès : { $access }
window-libraries-here = { $system ->
    [mac] Bibliothèques sur ce Mac
   *[other] Bibliothèques sur cet ordinateur
}
window-create-library = Créer une bibliothèque…
window-import-calibre = Importer depuis calibre…
window-use-libraries-here = { $system ->
    [mac] Utiliser les bibliothèques de ce Mac
   *[other] Utiliser les bibliothèques de cet ordinateur
}
window-use-libraries-other = Utiliser les bibliothèques sur un autre ordinateur…
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Gérer les bibliothèques…
# The title of the device card without a device.
window-no-device = Aucun appareil
# The buttons of a request to pair.
window-pair-deny = Refuser
window-pair-allow = Autoriser
window-device-access = Donner l’accès…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Ouvrir la synchronisation
window-device-review = Vérifier les modifications
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = Autres actions pour cet appareil
window-device-more-spoken = Autres actions pour { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Synchronisation
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = Éjecter { $name }
window-importing-calibre = Importation depuis calibre
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = Arrêter l’importation depuis calibre et quitter ?
# The same question for an import from an e-reader.
window-quit-importing-device-title = Arrêter l’importation depuis { $device } et quitter ?
window-quit-importing-text = { $count ->
    [one] L’importation s’arrête après le livre en cours. { $count } livre déjà importé reste dans « { $library } ».
    [many] L’importation s’arrête après le livre en cours. Les { $count } livres déjà importés restent dans « { $library } ».
   *[other] L’importation s’arrête après le livre en cours. Les { $count } livres déjà importés restent dans « { $library } ».
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = Arrêter les importations et quitter ?
window-quit-imports-text = Chaque importation s’arrête après son livre en cours. Les livres déjà importés restent dans leurs bibliothèques.
window-quit-importing-keep = Continuer l’importation
window-quit-importing-quit = Arrêter et quitter
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = Arrêt de l’importation…
window-waiting-to-send = En attente d’envoi

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Lecture privée
# The badge of the card. It shows in capitals.
window-guest-badge = INVITÉ
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Connecté à { $name }
window-guest-unreachable-line = Impossible de joindre { $name }
window-guest-open = Ouvrir et lire tous les livres
window-guest-nothing-saved = Rien n’est enregistré : ni progression, ni surlignages, ni évaluations

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Erreur
window-toast-dismiss = Fermer
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Annuler
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } Annuler se trouve dans la notification.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Ouverture du sélecteur de fichiers…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, bibliothèques sur { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Choisir une bibliothèque. Le niveau Lecture vous permet de définir le statut de lecture d’un livre, de conserver votre position, de surligner, de garder des livres hors ligne et de synchroniser une liseuse Kobo.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Ouvre Autres appareils dans les Réglages : la connexion, votre accès et « Se déconnecter ».
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. « { $action } » se trouve dans la barre latérale : { $back } trois fois depuis la recherche.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } demande à se connecter, avec le numéro d’association { $number }. « Autoriser » et « Refuser » se trouvent dans la barre latérale : { $back } depuis la recherche y mène. Autres appareils, dans les Réglages, permet aussi de choisir son accès.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = Affichage des bibliothèques sur { $name }.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = La fenêtre affiche maintenant { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab va de la barre latérale à la recherche et aux livres, et { $back } revient en arrière. La barre latérale contient la Bibliothèque, le Carnet avec vos surlignages et Mes mots, les Statistiques et la Synchronisation, avec la vérification d’une liseuse et « Éjecter l’appareil ». Les touches fléchées passent d’un livre à l’autre, et Retour ouvre la page d’un livre. { $menu } ouvre le menu d’un livre. { $search } va à la recherche. { $add } ajoute des livres. { $settings } ouvre les Réglages, avec les voix, les liseuses et les autres appareils. Échap revient à la bibliothèque. F1 répète ces touches.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = Flèche gauche et Flèche droite sur les onglets affichent Surlignages ou Mes mots. Tab va à la recherche, aux livres et à la liste. Dans la liste, Flèche haut et Flèche bas passent d’un élément à l’autre. Sur un surlignage, Retour mène à ses actions. Sur un mot, Retour affiche son entrée complète, et Tab mène au bouton Retirer. Échap revient à la bibliothèque. F1 répète ces touches.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab parcourt les actions du livre jusqu’à ses onglets, et { $back } revient en arrière. Flèche gauche et Flèche droite sur les onglets affichent Vue d’ensemble, Surlignages, Avis et Informations. Vue d’ensemble contient les étagères du livre. Échap revient à la bibliothèque. F1 répète ces touches.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab va à la case à cocher ou à la section suivante, et { $back } revient en arrière. Espace coche une case ou choisit une pastille. Dans une section de pastilles, Flèche gauche et Flèche droite passent d’une pastille à l’autre. Échap ferme les filtres. F1 répète ces touches.
# What a screen reader hears after F1 on Stats, Library health, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab parcourt cette page puis la barre latérale, et { $back } revient en arrière. Échap revient à la bibliothèque. { $search } va à la recherche. { $settings } ouvre les Réglages. F1 répète ces touches.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name } n’a pas pu démarrer
window-start-failed-text = { $reason } Quittez { -brand-name } et rouvrez-le.
window-start-failed-quit = Quitter
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = Le système n’a pas ouvert de fenêtre pour { -brand-name }.
