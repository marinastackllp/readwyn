## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Bibliothek
library-add-books = Bücher hinzufügen
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = Weitere Möglichkeiten, Bücher hinzuzufügen
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Dateien wählen …
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Aus calibre importieren …
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Aus Goodreads importieren …
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Öffnen
library-loading = Wird geladen …
# The button of the 3D library, for a screen reader.
library-enter-3d = 3D-Bibliothek betreten
library-try-again = Erneut versuchen
library-empty = Keine passenden Bücher.
library-empty-on-device = Kein Buch dieser Liste ist auf dem Gerät.

### The toolbar, the sort, and the layout.

library-filter = Filter
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filter
    [one] Filter, 1 Filter aktiv
   *[other] Filter, { $count } Filter aktiv
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Regale und intelligente Regale, Genres, Tags, Autoren, Reihen, Sprachen und Formate
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Sortierung: { $key }
library-sort-by = Sortieren nach
library-sort-newest = Neueste zuerst
library-sort-oldest = Älteste zuerst
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Am weitesten gelesene zuerst
library-sort-least-read = Am wenigsten gelesene zuerst
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Höchste zuerst
library-sort-lowest = Niedrigste zuerst
library-sort-z-a = Z bis A
library-sort-a-z = A bis Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Sortiert nach „Hinzugefügt am“, neueste zuerst
library-group-series = Reihen gruppieren
library-group-series-line = Eine Kachel für jede Reihe
library-layout-grid = Raster
library-layout-list = Liste
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Lesestatus
library-tab-all = Alle
library-tab-reading = Wird gelesen
library-tab-next-up = Als Nächstes
library-tab-to-read = Zu lesen
library-tab-read = Gelesen
library-tab-did-not-finish = Abgebrochen
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } mit den Filtern
# The tabs of the library of another device.
library-offline-all = Alle
library-offline-only = Offline verfügbar
# The columns of the list.
library-column-title = Titel
library-column-author = Autor
library-column-status = Status
library-column-progress = Fortschritt
library-column-rating = Bewertung
library-column-last-read = Zuletzt gelesen
library-column-added = Hinzugefügt
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = sortiert, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = Ansicht
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Wählt die Reihenfolge der Bücher und ob die Bücher einer Reihe als eine Gruppe erscheinen

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = kein Lesestatus
# The language of a book: "in Tamil".
library-book-language = auf { $language }
library-book-comic = Comic
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = Nummer { $number } in der Reihe { $series }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, Status { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = ausgewählt
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = Position { $index } von { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $books } von { $size ->
    [one] { $size } Buch
   *[other] { $size } Büchern
} hier
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, { $read } gelesen
# A book of another computer that is kept on this computer, in its description.
library-book-kept = offline verfügbar
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = nur auf { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = Hörbuch wird erstellt
library-book-audiobook-ready = Hörbuch bereit
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = Die Eingabetaste öffnet die Buchansicht
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = Die Eingabetaste öffnet die Reihenansicht
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = Reihe { $series }
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Zuletzt gelesen: { $date }
library-book-not-read = Noch nicht gelesen
library-book-added = Hinzugefügt: { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Suche zurücksetzen
library-search-books = Bücher
library-search-authors = Autoren
library-search-series = Reihen
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ zum Bewegen · Eingabe zum Öffnen · Esc zum Schließen
   *[other] ↑ ↓ zum Bewegen · Eingabe zum Öffnen · Esc zum Schließen
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] Eingabe
   *[other] Eingabe
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] Keine Bücher passen
    [one] 1 Buch passt
   *[other] { $shown } Bücher passen
} zu „{ $query }“ in Titeln, Autoren und Reihen
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · nur diese anzeigen
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, im Tab „{ $tab }“. { $all ->
    [0] Auch in „Alle“ keine passenden Bücher.
    [one] In „Alle“: 1 passendes Buch.
   *[other] In „Alle“: { $shown } passende Bücher.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, Ergebnis { $place } von { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. Die Pfeiltasten nach unten und oben führen durch die Ergebnisse, die Eingabetaste öffnet die Buchansicht
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. Die Pfeiltasten nach unten und oben führen durch die Ergebnisse, die Eingabetaste zeigt nur diese Bücher
library-search-spoken-book = { $title }, Buch
library-search-spoken-book-sub = { $title }, { $sub }, Buch
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] Autor
   *[series] Reihe
}, { $books }

### The Filter panel.

library-filter-title = Filter
# The count of the filters that are on: "2 on".
library-filters-on = { $count } aktiv
library-clear-all = Alle zurücksetzen
library-new-smart-shelf = Neues intelligentes Regal
library-filter-shelf = Regal
library-filter-genre = Genre
library-filter-tag = Tag
library-filter-author = Autor
library-filter-series = Reihe
library-filter-language = Sprache
library-filter-format = Format
library-filter-no-tag = Kein Tag hat diesen Namen.
library-filter-no-author = Kein Autor hat diesen Namen.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. { $shown } von { $total } Autoren werden angezeigt. Gib etwas ein, um die anderen zu finden.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. { $shown } von { $total } Tags werden angezeigt. Gib etwas ein, um die anderen zu finden.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } von { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 von { $count }, die Pfeiltasten nach links und rechts führen zu den anderen
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 von { $count }, die Pfeiltasten nach oben und unten führen zu den anderen
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = Abgehakte { $kind ->
    [shelf] Regale
    [tag] Tags
   *[author] Autoren
} stehen oben
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = intelligentes Regal
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 gewählt
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = Keine gewählt
library-filter-any-series = Alle Reihen
library-show-all-shelves = Alle { $count } Regale anzeigen
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Intelligentes Regal „{ $name }“ bearbeiten
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] { $shown } von 1 Tag · eingeben, um weitere zu finden
   *[other] { $shown } von { $total } Tags · eingeben, um weitere zu finden
}
library-filter-more-authors = { $count ->
    [one] { $shown } von 1 Autor · eingeben, um weitere zu finden
   *[other] { $shown } von { $total } Autoren · eingeben, um weitere zu finden
}
# The button that shows every genre: "All 14".
library-all-genres = Alle { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Nur Bücher auf { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = Auf { $name }
library-on-the-device = Auf dem Gerät
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = An { $maker } senden
library-send-to-device = An Gerät senden
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Senden
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Regal: { $value }
library-chip-author = Autor: { $value }
library-chip-series = Reihe: { $value }
library-chip-language = Sprache: { $value }
library-chip-format = Format: { $value }
library-chip-genre = Genre: { $value }
library-chip-tag = Tag: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = { $shown } angezeigt, { $books } insgesamt:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = Tab „{ $tab }“
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Entfernt diesen Filter

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } von { $size }
library-with-read = { $count } · { $read } gelesen
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } von { $size } Büchern hier
library-series-page-here = { $books } hier
library-series-start = Mit { $title } beginnen
library-series-continue = { $title } weiterlesen
library-series-read-again = { $title } erneut lesen
# The books of a series that the library does not have.
library-series-gap-book = Band { $number }
library-series-gap-books = Bände { $from } bis { $to }

### The welcome screen.

library-welcome = Willkommen bei { -brand-name }
library-welcome-lead = Deine Bücher, deine Markierungen und dein E-⁠Reader an einem Ort. Beginne mit den Büchern, die du schon hast.
library-welcome-add = Bücher hinzufügen
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = EPUB-, MOBI-, AZW3-, PDF- und OEB-Dateien sowie CBZ-, CB7- und CBT-Comics. Ältere Formate erhalten zum Lesen eine Kopie in EPUB 3.
library-welcome-choose = Dateien wählen …
library-welcome-import = Aus calibre importieren
library-welcome-import-line = Übernimmt Cover, Reihen, Tags, Bewertungen, Rezensionen, Goodreads-Regale und deine Kobo-Daten. Einmalig, und calibre bleibt, wie es ist.
library-welcome-remote = Bibliotheken auf einem anderen Computer verwenden
library-welcome-remote-line = { $system ->
    [mac] Deine Bücher liegen auf einem anderen Computer; lies sie auch auf diesem Mac.
   *[other] Deine Bücher liegen auf einem anderen Computer; lies sie auch auf diesem Computer.
}
library-welcome-drop = Oder lege Buchdateien irgendwo in diesem Fenster ab.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = Keine Bücher gefunden
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = Gefunden: { $books }, { $size }
library-estimate-short = Weniger als eine Minute für diese Bibliothek.
library-estimate-minutes = { $minutes ->
    [one] Etwa 1 Minute für diese Bibliothek.
   *[other] Etwa { $minutes } Minuten für diese Bibliothek.
}
library-estimate-hours = { $hours ->
    [one] Etwa 1 Stunde für diese Bibliothek.
   *[other] Etwa { $hours } Stunden für diese Bibliothek.
}
library-estimate-hours-minutes = Etwa { $hours ->
    [one] 1 Stunde
   *[other] { $hours } Stunden
} { $minutes ->
    [one] 1 Minute
   *[other] { $minutes } Minuten
} für diese Bibliothek.
# The button that starts the import from calibre, without a count. A verb.
library-import = Importieren
# The same button with the count: "Import 1,204 books".
library-import-books = { $books } importieren
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } von { $total }
library-import-headline = Wird importiert: { $done } von { $total } { $count ->
    [one] Buch
   *[other] Büchern
}
# The book that the import copies now.
library-import-now = jetzt: { $title }
library-import-now-copying = jetzt: { $title }, wird kopiert
library-import-now-converting = jetzt: { $title }, { $format } wird in EPUB 3 konvertiert
library-import-note = Bücher erscheinen unten, sobald sie ankommen. Du kannst lesen und synchronisieren, während der Import läuft.
library-stop-import = Import stoppen
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Weniger als eine Minute übrig
library-left-about = Etwa { $time } übrig
library-time-minutes = { $minutes } Min.
library-time-hours = { $hours } Std.
library-time-hours-minutes = { $hours } Std. { $minutes } Min.
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · { $time } übrig
library-stack-left-short = { $progress } · weniger als eine Minute übrig
# The line of the switcher of the libraries during an import.
library-importing = Wird importiert · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] Der Import aus calibre wurde gestoppt.
    [compact] Das Freigeben von Platz wurde gestoppt.
    [covers] Die Suche nach Covern wurde gestoppt.
   *[details] Die Suche nach Details wurde gestoppt.
} { $reason }
library-import-stopped = Import gestoppt. In der Bibliothek „{ $library }“: { $done } importiert, { $books } insgesamt.
library-imported = { $books } in die Bibliothek „{ $library }“ importiert.
library-import-problems = { $count ->
    [one] Bei 1 Buch gab es Probleme.
   *[other] Bei { $count } Büchern gab es Probleme.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] Bei 1 weiteren Buch gab es Probleme.
   *[other] Bei { $count } weiteren Büchern gab es Probleme.
}
library-compact-stopped = Freigabe von Speicherplatz gestoppt. Nichts geändert.
library-compacted = Speicherplatz von „{ $library }“ freigegeben.
library-covers-stopped = Die Suche nach Covern wurde gestoppt.
library-covers-ended = Die Suche nach Covern ist beendet.
library-details-stopped = Die Suche nach Details wurde gestoppt.
library-details-ended = Die Suche nach Details ist beendet.

### The library of another device and the status card.

library-unreachable = { $name } ist nicht erreichbar.
library-unreachable-text = Die offline verfügbaren Bücher lassen sich weiter öffnen. Dein Fortschritt und deine Markierungen gehen an { $name }, sobald die Verbindung wieder besteht. { -brand-name } versucht es alle 30 Sekunden erneut.
# The Sync button while the other device cannot be reached.
library-sync-needs = Synchronisierung braucht { $name }
library-sending-to = Wird an { $name } gesendet
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } von { $count ->
    [one] 1 Offline-Änderung
   *[other] { $shown } Offline-Änderungen
}
# The levels are names of server-level-*.
library-access-request = Fordert Zugriff „{ $level }“ an. Hat jetzt die Stufe „{ $current }“.
library-pair-request = Möchte deine Bibliotheken öffnen. Erhält die Stufe „{ $level }“; du kannst sie in den Einstellungen ändern.
library-libraries-on = Bibliotheken auf { $name }
library-connection-to = Verbindung zu { $name } …
library-libraries = { $count ->
    [0] Noch keine Bibliotheken
    [one] 1 Bibliothek
   *[other] { $shown } Bibliotheken
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } offline
