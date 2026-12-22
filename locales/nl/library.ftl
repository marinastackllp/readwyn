## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Bibliotheek
library-add-books = Voeg boeken toe
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = Meer manieren om boeken toe te voegen
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Kies bestanden…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Importeer uit calibre…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Importeer uit Goodreads…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Open
library-loading = Laden…
# The button of the 3D library, for a screen reader.
library-enter-3d = Betreed de 3D-bibliotheek
library-try-again = Probeer opnieuw
library-empty = Geen boeken komen overeen.
library-empty-on-device = Geen boek van deze lijst staat op het apparaat.

### The toolbar, the sort, and the layout.

library-filter = Filter
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filter
    [one] Filter, 1 filter aan
   *[other] Filter, { $count } filters aan
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Planken en slimme planken, genres, tags, auteurs, series, talen en formaten
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Sortering: { $key }
library-sort-by = Sorteer op
library-sort-newest = Nieuwste eerst
library-sort-oldest = Oudste eerst
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Meeste voortgang eerst
library-sort-least-read = Minste voortgang eerst
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Hoogste eerst
library-sort-lowest = Laagste eerst
library-sort-z-a = Z tot A
library-sort-a-z = A tot Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Gesorteerd op datum toegevoegd, nieuwste eerst
library-group-series = Groepeer series
library-group-series-line = Eén tegel per serie
library-layout-grid = Raster
library-layout-list = Lijst
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Leesstatus
library-tab-all = Alle
library-tab-reading = Aan het lezen
library-tab-next-up = Hierna
library-tab-to-read = Te lezen
library-tab-read = Gelezen
library-tab-did-not-finish = Afgehaakt
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } met de filters
# The tabs of the library of another device.
library-offline-all = Alle
library-offline-only = Offline beschikbaar
# The columns of the list.
library-column-title = Titel
library-column-author = Auteur
library-column-status = Status
library-column-progress = Voortgang
library-column-rating = Beoordeling
library-column-last-read = Laatst gelezen
library-column-added = Toegevoegd
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = gesorteerd, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = Weergave
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Kiest de volgorde van de boeken, en of de boeken van een serie als één groep verschijnen

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = geen leesstatus
# The language of a book: "in Tamil".
library-book-language = in het { $language }
library-book-comic = Strip
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = nummer { $number } in de serie { $series }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, status { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = geselecteerd
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = positie { $index } van { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $books } van { $size ->
    [one] { $size } boek
   *[other] { $size } boeken
} hier
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, { $read } gelezen
# A book of another computer that is kept on this computer, in its description.
library-book-kept = offline beschikbaar
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = alleen op { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = luisterboek wordt gemaakt
library-book-audiobook-ready = luisterboek klaar
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = de Return-toets opent het boekoverzicht
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = de Return-toets opent de pagina van de serie
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = Serie { $series }
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Laatst gelezen: { $date }
library-book-not-read = Nog niet gelezen
library-book-added = Toegevoegd: { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Wis zoekopdracht
library-search-books = Boeken
library-search-authors = Auteurs
library-search-series = Series
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ om te bewegen · Return om te openen · Esc om te sluiten
   *[other] ↑ ↓ om te bewegen · Enter om te openen · Esc om te sluiten
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] Geen boeken komen overeen
    [one] 1 boek komt overeen
   *[other] { $shown } boeken komen overeen
} met ‘{ $query }’ in titels, auteurs en series
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · toon alleen deze
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, op het tabblad ‘{ $tab }’. { $all ->
    [0] Ook in ‘Alle’ komen geen boeken overeen.
    [one] In ‘Alle’ komt 1 boek overeen.
   *[other] In ‘Alle’ komen { $shown } boeken overeen.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, resultaat { $place } van { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. Met de pijltoetsen omlaag en omhoog ga je door de resultaten, en de Return-toets opent het boekoverzicht
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. Met de pijltoetsen omlaag en omhoog ga je door de resultaten, en de Return-toets toont alleen deze boeken
library-search-spoken-book = { $title }, boek
library-search-spoken-book-sub = { $title }, { $sub }, boek
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] auteur
   *[series] serie
}, { $books }

### The Filter panel.

library-filter-title = Filter
# The count of the filters that are on: "2 on".
library-filters-on = { $count } aan
library-clear-all = Wis alles
library-new-smart-shelf = Nieuwe slimme plank
library-filter-shelf = Plank
library-filter-genre = Genre
library-filter-tag = Tag
library-filter-author = Auteur
library-filter-series = Serie
library-filter-language = Taal
library-filter-format = Formaat
library-filter-no-tag = Er is geen tag met deze naam.
library-filter-no-author = Er is geen auteur met deze naam.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. { $shown } van { $total } auteurs zichtbaar. Typ om de andere te vinden.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. { $shown } van { $total } tags zichtbaar. Typ om de andere te vinden.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } van { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 van { $count }, met de pijltoetsen links en rechts ga je naar de andere
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 van { $count }, met de pijltoetsen omhoog en omlaag ga je naar de andere
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = Aangevinkte { $kind ->
    [shelf] planken
    [tag] tags
   *[author] auteurs
} staan bovenaan
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = slimme plank
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 gekozen
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = Niets gekozen
library-filter-any-series = Elke serie
library-show-all-shelves = Toon alle { $count } planken
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Wijzig de slimme plank ‘{ $name }’
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] { $shown } van 1 tag · typ om meer te vinden
   *[other] { $shown } van { $total } tags · typ om meer te vinden
}
library-filter-more-authors = { $count ->
    [one] { $shown } van 1 auteur · typ om meer te vinden
   *[other] { $shown } van { $total } auteurs · typ om meer te vinden
}
# The button that shows every genre: "All 14".
library-all-genres = Alle { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Alleen boeken op { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = Op { $name }
library-on-the-device = Op het apparaat
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = Stuur naar { $maker }
library-send-to-device = Stuur naar apparaat
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Stuur
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Plank: { $value }
library-chip-author = Auteur: { $value }
library-chip-series = Serie: { $value }
library-chip-language = Taal: { $value }
library-chip-format = Formaat: { $value }
library-chip-genre = Genre: { $value }
library-chip-tag = Tag: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = { $shown } van { $books } getoond:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = tabblad ‘{ $tab }’
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Haalt dit filter weg

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } van { $size }
library-with-read = { $count } · { $read } gelezen
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } van { $size } boeken hier
library-series-page-here = { $books } hier
library-series-start = Begin aan { $title }
library-series-continue = Lees verder in { $title }
library-series-read-again = Lees { $title } opnieuw
# The books of a series that the library does not have.
library-series-gap-book = Deel { $number }
library-series-gap-books = Delen { $from } tot en met { $to }

### The welcome screen.

library-welcome = Welkom bij { -brand-name }
library-welcome-lead = Je boeken, je markeringen en je e-⁠reader op één plek. Begin met de boeken die je al hebt.
library-welcome-add = Voeg boeken toe
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = EPUB-, MOBI-, AZW3-, PDF- en OEB-bestanden en CBZ-, CB7- en CBT-strips. Oudere formaten krijgen een kopie in EPUB 3 om te lezen.
library-welcome-choose = Kies bestanden…
library-welcome-import = Importeer uit calibre
library-welcome-import-line = Behoudt omslagen, series, tags, beoordelingen, recensies, Goodreads-planken en je Kobo-gegevens. Eenmalig, en calibre blijft zoals het is.
library-welcome-remote = Gebruik de bibliotheken op een andere computer
library-welcome-remote-line = { $system ->
    [mac] Je boeken staan op een andere computer; lees ze ook op deze Mac.
   *[other] Je boeken staan op een andere computer; lees ze ook op deze computer.
}
library-welcome-drop = Of zet boekbestanden ergens in dit venster neer.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = Geen boeken gevonden
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = { $books } gevonden, { $size }
library-estimate-short = Minder dan een minuut voor deze bibliotheek.
library-estimate-minutes = { $minutes ->
    [one] Ongeveer 1 minuut voor deze bibliotheek.
   *[other] Ongeveer { $minutes } minuten voor deze bibliotheek.
}
library-estimate-hours = { $hours ->
    [one] Ongeveer 1 uur voor deze bibliotheek.
   *[other] Ongeveer { $hours } uur voor deze bibliotheek.
}
library-estimate-hours-minutes = Ongeveer { $hours ->
    [one] 1 uur
   *[other] { $hours } uur
} { $minutes ->
    [one] 1 minuut
   *[other] { $minutes } minuten
} voor deze bibliotheek.
# The button that starts the import from calibre, without a count. A verb.
library-import = Importeer
# The same button with the count: "Import 1,204 books".
library-import-books = Importeer { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } van { $total }
library-import-headline = Importeren: { $done } van { $total } { $count ->
    [one] boek
   *[other] boeken
}
# The book that the import copies now.
library-import-now = nu: { $title }
library-import-now-copying = nu: { $title }, kopiëren
library-import-now-converting = nu: { $title }, { $format } naar EPUB 3 converteren
library-import-note = Boeken verschijnen hieronder zodra ze binnenkomen. Je kunt lezen en synchroniseren terwijl de import loopt.
library-stop-import = Stop import
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Nog minder dan een minuut
library-left-about = Nog ongeveer { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } u
library-time-hours-minutes = { $hours } u { $minutes } min
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · nog { $time }
library-stack-left-short = { $progress } · nog minder dan een minuut
# The line of the switcher of the libraries during an import.
library-importing = Importeren · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] De import uit calibre is gestopt.
    [compact] Het vrijmaken van ruimte is gestopt.
    [covers] De zoekopdracht naar omslagen is gestopt.
   *[details] De zoekopdracht naar gegevens is gestopt.
} { $reason }
library-import-stopped = Import gestopt. { $done } van { $books } staan in { $library }.
library-imported = { $books } geïmporteerd in { $library }.
library-import-problems = { $count ->
    [one] 1 boek had problemen.
   *[other] { $count } boeken hadden problemen.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] Nog 1 boek had problemen.
   *[other] Nog { $count } boeken hadden problemen.
}
library-compact-stopped = Vrijmaken van ruimte gestopt. Er is niets gewijzigd.
library-compacted = Ruimte van { $library } vrijgemaakt.
library-covers-stopped = De zoekopdracht naar omslagen is gestopt.
library-covers-ended = De zoekopdracht naar omslagen is voltooid.
library-details-stopped = De zoekopdracht naar gegevens is gestopt.
library-details-ended = De zoekopdracht naar gegevens is voltooid.

### The library of another device and the status card.

library-unreachable = Kan { $name } niet bereiken.
library-unreachable-text = De boeken die offline beschikbaar zijn, openen nog steeds. Je voortgang en markeringen gaan naar { $name } zodra het apparaat weer bereikbaar is. { -brand-name } probeert het elke 30 seconden opnieuw.
# The Sync button while the other device cannot be reached.
library-sync-needs = Synchronisatie heeft { $name } nodig
library-sending-to = Sturen naar { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } van { $count ->
    [one] 1 offline wijziging
   *[other] { $shown } offline wijzigingen
}
# The levels are names of server-level-*.
library-access-request = Vraagt om toegang ‘{ $level }’. Heeft nu toegang ‘{ $current }’.
library-pair-request = Vraagt of het je bibliotheken mag openen. Krijgt toegang ‘{ $level }’; je kunt dit wijzigen in Instellingen.
library-libraries-on = Bibliotheken op { $name }
library-connection-to = Verbinding met { $name }…
library-libraries = { $count ->
    [0] Nog geen bibliotheken
    [one] 1 bibliotheek
   *[other] { $shown } bibliotheken
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } offline
