## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Bibliothèque
library-add-books = Ajouter des livres
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = Autres façons d’ajouter des livres
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Choisir des fichiers…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Importer depuis calibre…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Importer depuis Goodreads…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Ouvrir
library-loading = Chargement…
# The button of the 3D library, for a screen reader.
library-enter-3d = Entrer dans la bibliothèque 3D
library-try-again = Réessayer
library-empty = Aucun livre ne correspond.
library-empty-on-device = Aucun livre de cette liste n’est sur l’appareil.

### The toolbar, the sort, and the layout.

library-filter = Filtrer
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filtrer
    [one] Filtrer, { $count } filtre actif
    [many] Filtrer, { $count } filtres actifs
   *[other] Filtrer, { $count } filtres actifs
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Étagères et étagères intelligentes, genres, étiquettes, auteurs, séries, langues et formats
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Tri : { $key }
library-sort-by = Trier par
library-sort-newest = Plus récents d’abord
library-sort-oldest = Plus anciens d’abord
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Plus avancés d’abord
library-sort-least-read = Moins avancés d’abord
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Mieux évalués d’abord
library-sort-lowest = Moins bien évalués d’abord
library-sort-z-a = De Z à A
library-sort-a-z = De A à Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Tri par date d’ajout, plus récents d’abord
library-group-series = Regrouper les séries
library-group-series-line = Une vignette par série
library-layout-grid = Grille
library-layout-list = Liste
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Statut de lecture
library-tab-all = Tous
library-tab-reading = En cours
library-tab-next-up = À suivre
library-tab-to-read = À lire
library-tab-read = Lus
library-tab-did-not-finish = Abandonnés
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } avec les filtres
# The tabs of the library of another device.
library-offline-all = Tous
library-offline-only = Disponibles hors ligne
# The columns of the list.
library-column-title = Titre
library-column-author = Auteur
library-column-status = Statut
library-column-progress = Progression
library-column-rating = Évaluation
library-column-last-read = Dernière lecture
library-column-added = Ajouté
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = tri : { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = Affichage
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Choisit l’ordre des livres, et si les livres d’une série s’affichent en un seul groupe

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = aucun statut de lecture
# The language of a book: "in Tamil".
library-book-language = langue : { $language }
library-book-comic = Bande dessinée
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = numéro { $number } de la série « { $series } »
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, statut { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = sélectionné
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = position { $index } sur { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $books } de ses { $size ->
    [one] { $size } livre
    [many] { $size } livres
   *[other] { $size } livres
} ici
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, lus : { $read }
# A book of another computer that is kept on this computer, in its description.
library-book-kept = disponible hors ligne
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = uniquement sur { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = livre audio en préparation
library-book-audiobook-ready = livre audio prêt
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Retour ouvre sa page
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Retour ouvre la page de la série
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = Série « { $series } »
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Dernière lecture : { $date }
library-book-not-read = Pas encore lu
library-book-added = Ajouté : { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Effacer la recherche
library-search-books = Livres
library-search-authors = Auteurs
library-search-series = Séries
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ pour se déplacer · Retour pour ouvrir · Échap pour fermer
   *[other] ↑ ↓ pour se déplacer · Entrée pour ouvrir · Échap pour fermer
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Retour
   *[other] Entrée
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] Aucun livre ne correspond
    [one] { $count } livre correspond
    [many] { $shown } livres correspondent
   *[other] { $shown } livres correspondent
} à « { $query } » dans les titres, les auteurs et les séries
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · n’afficher que ceux-ci
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, dans l’onglet « { $tab } ». { $all ->
    [0] Aucun livre ne correspond non plus dans « Tous ».
    [one] { $all } livre correspond dans « Tous ».
    [many] { $shown } livres correspondent dans « Tous ».
   *[other] { $shown } livres correspondent dans « Tous ».
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, résultat { $place } sur { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. Flèche bas et Flèche haut parcourent les résultats, Retour ouvre sa page
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. Flèche bas et Flèche haut parcourent les résultats, Retour n’affiche que ces livres
library-search-spoken-book = { $title }, livre
library-search-spoken-book-sub = { $title }, { $sub }, livre
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] auteur
   *[series] série
}, { $books }

### The Filter panel.

library-filter-title = Filtres
# The count of the filters that are on: "2 on".
library-filters-on = actifs : { $count }
library-clear-all = Tout effacer
library-new-smart-shelf = Nouvelle étagère intelligente
library-filter-shelf = Étagère
library-filter-genre = Genre
library-filter-tag = Étiquette
library-filter-author = Auteur
library-filter-series = Série
library-filter-language = Langue
library-filter-format = Format
library-filter-no-tag = Aucune étiquette ne porte ce nom.
library-filter-no-author = Aucun auteur ne porte ce nom.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. Auteurs affichés : { $shown } sur { $total }. Saisissez du texte pour rechercher les autres.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. Étiquettes affichées : { $shown } sur { $total }. Saisissez du texte pour rechercher les autres.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } sur { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 sur { $count }, Flèche gauche et Flèche droite pour atteindre les autres
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 sur { $count }, Flèche haut et Flèche bas pour atteindre les autres
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = { $kind ->
    [shelf] Étagères cochées
    [tag] Étiquettes cochées
   *[author] Auteurs cochés
} en premier
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = étagère intelligente
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 choisie
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = Aucune choisie
library-filter-any-series = Toutes les séries
library-show-all-shelves = Afficher toutes les { $count } étagères
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Modifier l’étagère intelligente « { $name } »
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] { $shown } sur { $total } étiquette · saisissez du texte pour en voir plus
    [many] { $shown } sur { $total } étiquettes · saisissez du texte pour en voir plus
   *[other] { $shown } sur { $total } étiquettes · saisissez du texte pour en voir plus
}
library-filter-more-authors = { $count ->
    [one] { $shown } sur { $total } auteur · saisissez du texte pour en voir plus
    [many] { $shown } sur { $total } auteurs · saisissez du texte pour en voir plus
   *[other] { $shown } sur { $total } auteurs · saisissez du texte pour en voir plus
}
# The button that shows every genre: "All 14".
library-all-genres = Tous les { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Uniquement les livres sur { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = Sur { $name }
library-on-the-device = Sur l’appareil
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = Envoyer vers { $maker }
library-send-to-device = Envoyer vers l’appareil
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Envoyer
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Étagère : { $value }
library-chip-author = Auteur : { $value }
library-chip-series = Série : { $value }
library-chip-language = Langue : { $value }
library-chip-format = Format : { $value }
library-chip-genre = Genre : { $value }
library-chip-tag = Étiquette : { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = Affichage de { $shown } sur { $books } :
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = Onglet « { $tab } »
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Retire ce filtre

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } sur { $size }
library-with-read = { $count } · lus : { $read }
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } sur { $size } livres ici
library-series-page-here = { $books } ici
library-series-start = Commencer « { $title } »
library-series-continue = Continuer « { $title } »
library-series-read-again = Relire « { $title } »
# The books of a series that the library does not have.
library-series-gap-book = Tome { $number }
library-series-gap-books = Tomes { $from } à { $to }

### The welcome screen.

library-welcome = Bienvenue dans { -brand-name }
library-welcome-lead = Vos livres, vos surlignages et votre liseuse, au même endroit. Commencez par les livres que vous avez déjà.
library-welcome-add = Ajouter des livres
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = Fichiers EPUB, MOBI, AZW3, PDF et OEB, et bandes dessinées CBZ, CB7 et CBT. Les formats plus anciens reçoivent une copie EPUB 3 pour la lecture.
library-welcome-choose = Choisir des fichiers…
library-welcome-import = Importer depuis calibre
library-welcome-import-line = Conserve les couvertures, les séries, les étiquettes, les évaluations, les avis, les étagères Goodreads et vos données Kobo. Une seule fois, et calibre reste tel quel.
library-welcome-remote = Utiliser les bibliothèques d’un autre ordinateur
library-welcome-remote-line = { $system ->
    [mac] Vos livres sont sur un autre ordinateur ; lisez-les aussi sur ce Mac.
   *[other] Vos livres sont sur un autre ordinateur ; lisez-les aussi sur cet ordinateur.
}
library-welcome-drop = Ou déposez des fichiers de livres n’importe où dans cette fenêtre.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = Aucun livre trouvé
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = Résultat : { $books }, { $size }
library-estimate-short = Moins d’une minute pour cette bibliothèque.
library-estimate-minutes = { $minutes ->
    [one] Environ { $minutes } minute pour cette bibliothèque.
    [many] Environ { $minutes } minutes pour cette bibliothèque.
   *[other] Environ { $minutes } minutes pour cette bibliothèque.
}
library-estimate-hours = { $hours ->
    [one] Environ { $hours } heure pour cette bibliothèque.
    [many] Environ { $hours } heures pour cette bibliothèque.
   *[other] Environ { $hours } heures pour cette bibliothèque.
}
library-estimate-hours-minutes = Environ { $hours ->
    [one] { $hours } heure
    [many] { $hours } heures
   *[other] { $hours } heures
} { $minutes ->
    [one] { $minutes } minute
    [many] { $minutes } minutes
   *[other] { $minutes } minutes
} pour cette bibliothèque.
# The button that starts the import from calibre, without a count. A verb.
library-import = Importer
# The same button with the count: "Import 1,204 books".
library-import-books = Importer { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } sur { $total }
library-import-headline = Importation de { $done } sur { $total } { $count ->
    [one] livre
    [many] livres
   *[other] livres
}
# The book that the import copies now.
library-import-now = en cours : « { $title } »
library-import-now-copying = en cours : « { $title } », copie
library-import-now-converting = en cours : « { $title } », conversion du fichier { $format } en EPUB 3
library-import-note = Les livres apparaissent ci-dessous à mesure qu’ils arrivent. Vous pouvez lire et synchroniser pendant l’importation.
library-stop-import = Arrêter l’importation
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Moins d’une minute restante
library-left-about = Temps restant : environ { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · temps restant : { $time }
library-stack-left-short = { $progress } · moins d’une minute restante
# The line of the switcher of the libraries during an import.
library-importing = Importation · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] L’importation depuis calibre s’est arrêtée.
    [compact] La libération d’espace s’est arrêtée.
    [covers] La recherche de couvertures s’est arrêtée.
   *[details] La recherche d’informations s’est arrêtée.
} { $reason }
library-import-stopped = Importation arrêtée. { $done } sur { $books } sont dans « { $library } ».
library-imported = Importation terminée : { $books } dans « { $library } ».
library-import-problems = { $count ->
    [one] { $count } livre a rencontré des problèmes.
    [many] { $count } livres ont rencontré des problèmes.
   *[other] { $count } livres ont rencontré des problèmes.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] { $count } autre livre a rencontré des problèmes.
    [many] { $count } autres livres ont rencontré des problèmes.
   *[other] { $count } autres livres ont rencontré des problèmes.
}
library-compact-stopped = Libération d’espace arrêtée. Rien n’a changé.
library-compacted = Espace de la bibliothèque « { $library } » libéré.
library-covers-stopped = La recherche de couvertures s’est arrêtée.
library-covers-ended = La recherche de couvertures est terminée.
library-details-stopped = La recherche d’informations s’est arrêtée.
library-details-ended = La recherche d’informations est terminée.

### The library of another device and the status card.

library-unreachable = Impossible de joindre { $name }.
library-unreachable-text = Les livres disponibles hors ligne s’ouvrent toujours. Votre progression et vos surlignages sont envoyés à { $name } à son retour. { -brand-name } réessaie toutes les 30 secondes.
# The Sync button while the other device cannot be reached.
library-sync-needs = La synchronisation nécessite { $name }
library-sending-to = Envoi vers { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } sur { $count ->
    [one] { $count } modification
    [many] { $shown } modifications
   *[other] { $shown } modifications
} hors ligne
# The levels are names of server-level-*.
library-access-request = Demande l’accès { $level }. Niveau actuel : { $current }.
library-pair-request = Demande à ouvrir vos bibliothèques. Il obtiendra le niveau { $level } ; vous pouvez le changer dans les Réglages.
library-libraries-on = Bibliothèques sur { $name }
library-connection-to = Connexion à { $name }…
library-libraries = { $count ->
    [0] Aucune bibliothèque pour l’instant
    [one] { $count } bibliothèque
    [many] { $shown } bibliothèques
   *[other] { $shown } bibliothèques
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } hors ligne
