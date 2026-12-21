## The library: crates/ryn-view/src/library/, crates/ryn-ui/src/library/, the line of the
## filter of crates/ryn-view/src/state.rs, and the boards Library*.dc.html of
## design/quire/. "shown" is a count with a group separator.

library-title = Biblioteca
library-add-books = Aggiungi libri
# The tooltip and the name for a screen reader of the small arrow beside "Add books": it
# opens a menu with the two ways to add books (LibraryAddMenu.dc.html).
library-add-books-more = Altri modi per aggiungere libri
# The first item of the menu of the arrow of "Add books": the dialog to choose book files.
library-add-choose-files = Scegli file…
# The second item of the menu of the arrow of "Add books": the sheet "Import from calibre".
library-add-import-calibre = Importa da calibre…
# The third item of the menu of the arrow of "Add books": the sheet "Import from Goodreads".
library-add-import-goodreads = Importa da Goodreads…
# The first item of the menu of a book that a right click opens in the library: it opens
# the page of the book (LibraryBookMenu.dc.html). The other items are the main button of
# the page and the items of its "…" menu.
library-menu-open = Apri
library-loading = Caricamento…
# The button of the 3D library, for a screen reader.
library-enter-3d = Entra nella biblioteca 3D
library-try-again = Riprova
library-empty = Nessun libro corrisponde.
library-empty-on-device = Nessun libro di questo elenco è sul dispositivo.

### The toolbar, the sort, and the layout.

library-filter = Filtro
# The Filter button for a screen reader, with the count of its badge: "Filter, 1 filter
# on". The bare badge, "Filter 1", did not say what it counted.
library-filter-spoken = { $count ->
    [0] Filtro
    [one] Filtro, 1 filtro attivo
    [many] Filtro, { $count } di filtri attivi
   *[other] Filtro, { $count } filtri attivi
}
# The description of the Filter button, for a screen reader: what its panel holds. The
# shelves and the smart shelves are listed and made only there.
library-filter-description = Scaffali e scaffali smart, generi, tag, autori, serie, lingue e formati
# The button of the sort: "Sort: Date added". The key is a name of the sort.
library-sort-button = Ordina: { $key }
library-sort-by = Ordina per
library-sort-newest = Prima i più recenti
library-sort-oldest = Prima i meno recenti
# The two orders of the sort Percent read: the books with the highest percent read come
# first, or the books with the lowest. Not how many times a book was read.
library-sort-most-read = Prima la percentuale più alta
library-sort-least-read = Prima la percentuale più bassa
# The two orders of the sort Rating: the books with the highest rating come first, or the
# books with the lowest.
library-sort-highest = Prima la più alta
library-sort-lowest = Prima la più bassa
library-sort-z-a = Dalla Z alla A
library-sort-a-z = Dalla A alla Z
# The line beside Filter, Sort, and the view buttons right after an add: the new books
# show first (LibraryAdded.dc.html).
library-sorted-default = Ordinati per data di aggiunta, prima i più recenti
library-group-series = Raggruppa le serie
library-group-series-line = Un riquadro per ogni serie
library-layout-grid = Griglia
library-layout-list = Elenco
# The status tabs, and the name of their row for a screen reader.
library-status-tabs = Stato di lettura
library-tab-all = Tutti
library-tab-reading = In lettura
library-tab-next-up = Prossime letture
library-tab-to-read = Da leggere
library-tab-read = Letti
library-tab-did-not-finish = Abbandonati
# A status tab for a screen reader, with the count of its books: "All, 21 books". A bare
# count after the name sounded like a page ("All 1 page tab"). With filters on, the tab
# counts only the books of the filters: "All, 5 books with the filters".
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } con i filtri
# The tabs of the library of another device.
library-offline-all = Tutti
library-offline-only = Disponibili offline
# The columns of the list.
library-column-title = Titolo
library-column-author = Autore
library-column-status = Stato
library-column-progress = Avanzamento
library-column-rating = Valutazione
library-column-last-read = Ultima lettura
library-column-added = Aggiunto
# The description of a column that sorts, for a screen reader: the column "Rating" with
# "sorted, highest first".
library-column-sorted = ordinata, { $order }
# The name of the row of Grid and List, for a screen reader.
library-layout-tabs = Vista
# The description of the sort button: its menu also holds Group series. One sentence: two
# parts joined with "and" did not read as a sentence.
library-sort-description = Sceglie l’ordine dei libri e se i libri di una serie appaiono come un unico gruppo

### What a screen reader says of a book of the grid and of the list, after its name
### (ryn_view::library::book_description): "4 of 5 stars, Comic, in Tamil".

# The status of a book without a status, in its name: "Emma, by Jane Austen, no reading
# status". A bare "No status" did not say which status, and sounded like the name of
# another button.
library-book-no-status = nessuno stato di lettura
# The language of a book: "in Tamil".
library-book-language = in { $language }
library-book-comic = Fumetto
# The series of a book and its number in it: "number 2 in the series Dickens Novels".
# "Dune, book 3" sounded like the book Dune, and "book" also counted the books shown.
library-book-series = numero { $number } nella serie { $series }
# The facts of a book one after the other: "No status, Comic".
library-book-facts-and = { $facts }, { $fact }
# The status of a book in its name, after its authors, with the word that says that it
# is a status: "Walden, by Henry David Thoreau, status Next up". A status alone after the
# authors sounded like a part of the title.
library-book-spoken-status = { $book }, stato { $status }
# A book of the grid or of the list that is in the selection, first in its description.
# Orca says no selected state for a push button.
library-book-selected = selezionato
# The place of a book among the items that show, in its description: "position 1 of
# 21". Orca says the place of a push button only on Where Am I. "1 of 21 books shown"
# sounded like a count of the filters, and with "Group series" a series is one item of
# several books.
library-book-place = posizione { $index } di { $count }
# A series of the grid or of the list, in its description: the books of the series that
# show, and how many the series has: "2 of its 3 books here". Its name says that it is a
# series.
library-book-series-group = { $books } { $size ->
    [one] del suo unico libro
    [many] dei suoi { $size } di libri
   *[other] dei suoi { $size } libri
} qui
# A series whose numbers say no size: "2 books".
library-book-series-group-books = { $books }
# The books of a series that the reader finished, after its count: "2 of its 3 books
# here, 1 read".
library-book-series-group-read = { $group }, letti: { $read }
# A book of another computer that is kept on this computer, in its description.
library-book-kept = disponibile offline
# A book of another computer that this computer does not keep, in its description: the
# name of that computer, "only on readwyn-robots".
library-book-only-on = solo su { $device }
# The audiobook of a book, in its description: while it is being made, and once it is
# ready.
library-book-audiobook-making = audiolibro in preparazione
library-book-audiobook-ready = audiolibro pronto
# What Return does on a book of the grid or of the list, last in its description: it opens
# the page of the book.
library-book-opens-page = A capo apre la sua pagina
# The same for a series of the grid or of the list: it opens the page of the series.
library-series-opens-page = A capo apre la pagina della serie
# The name of a series of the grid or of the list for a screen reader, before its authors:
# "Dune series, by Frank Herbert".
library-series-item = Serie { $series }
# The dates of a row of the list, as its columns Last read and Added show them:
# "Last read Today", "Added 9 Oct".
library-book-last-read = Ultima lettura: { $date }
library-book-not-read = Non ancora letto
library-book-added = Aggiunto: { $date }
# A filter of the Filter panel, for a screen reader: "Poetry, 3 books".
library-filter-option-spoken = { $name }, { $books }
# The name of a language for a screen reader: its name in the language of the app, then
# its name in its own script, "Tamil, தமிழ்". The chips show the name in its own script.
library-filter-language-spoken = { $name }, { $own }

### The search.

library-clear-search = Cancella ricerca
library-search-books = Libri
library-search-authors = Autori
library-search-series = Serie
# The foot of the results. The key that opens the chosen result is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library-search-hint = { $system ->
    [mac] ↑ ↓ per spostarti · A capo per aprire · Esc per chiudere
   *[other] ↑ ↓ per spostarti · Invio per aprire · Esc per chiudere
}
# The key cap of the chosen result: "Return" on a Mac, the name of ui-key-enter on Windows and
# Linux.
library-key-return = { $system ->
    [mac] A capo
   *[other] Invio
}
# The line over the results: "3 books match “eliot” in titles, authors and series".
library-search-line = { $count ->
    [0] Nessun libro corrisponde
    [one] 1 libro corrisponde
    [many] { $shown } di libri corrispondono
   *[other] { $shown } libri corrispondono
} a “{ $query }” nei titoli, negli autori e nelle serie
# The second line of an author or a series: "4 books · show only these".
library-search-name-line = { $books } · mostra solo questi
# A search that matches no book, for a screen reader, while a status tab other than All is
# chosen: the line, the tab, and the books that match in All. "No books match “Meditations”
# in titles, authors and series, in the tab Did not finish. 1 book matches in All."
library-search-none-tab = { $line }, nella scheda { $tab }. { $all ->
    [0] Nessun libro corrisponde nemmeno in Tutti.
    [one] 1 libro corrisponde in Tutti.
    [many] { $shown } di libri corrispondono in Tutti.
   *[other] { $shown } libri corrispondono in Tutti.
}
# What a screen reader says of a result: "Middlemarch, George Eliot, book, result 1 of 4".
library-search-spoken = { $words }, risultato { $place } di { $count }
# The first result, for a screen reader, with the keys that the foot of the results shows
# and what Return does: a book opens its page. "Middlemarch, George Eliot, book, result 1
# of 4. Down and Up move through the results, Return opens its page".
library-search-spoken-keys-book = { $result }. Freccia giù e freccia su passano da un risultato all’altro, A capo apre la sua pagina
# The same for an author or a series: Return shows only its books.
library-search-spoken-keys-name = { $result }. Freccia giù e freccia su passano da un risultato all’altro, A capo mostra solo questi libri
library-search-spoken-book = { $title }, libro
library-search-spoken-book-sub = { $title }, { $sub }, libro
# An author or a series. "kind" is author or series.
library-search-spoken-name = { $name }, { $kind ->
    [author] autore
   *[series] serie
}, { $books }

### The Filter panel.

library-filter-title = Filtro
# The count of the filters that are on: "2 on".
library-filters-on = Attivi: { $count }
library-clear-all = Cancella tutto
library-new-smart-shelf = Nuovo scaffale smart
library-filter-shelf = Scaffale
library-filter-genre = Genere
library-filter-tag = Tag
library-filter-author = Autore
library-filter-series = Serie
library-filter-language = Lingua
library-filter-format = Formato
library-filter-no-tag = Nessun tag ha questo nome.
library-filter-no-author = Nessun autore ha questo nome.
# The name of the find field of the Author section, for a screen reader, while the section
# shows only the authors with the most books: "Find an author. 3 of 9 authors show. Type
# to find the others." "find" is the placeholder of the field.
library-filter-find-author-cut = { $find }. Autori visibili: { $shown } su { $total }. Digita per trovare gli altri.
# The same for the Tag section: "Find a tag. 3 of 7 tags show. Type to find the others."
library-filter-find-tag-cut = { $find }. Tag visibili: { $shown } su { $total }. Digita per trovare gli altri.
# The place of a chip of the Genre, Language, or Format section, or of a check box of the
# Shelf, Tag, or Author section, for a screen reader: "2 of 4". The chips of a section are
# one stop of Tab, and Left and Right move between them; Up and Down move between the
# check boxes.
library-filter-chip-place = { $index } di { $count }
# The place of the first chip of a section, with the keys that reach the other chips.
library-filter-chip-first = 1 di { $count }, freccia sinistra e freccia destra portano alle altre
# The place of the first check box of the Shelf, Tag, or Author section, with the keys that
# reach the others: the check boxes of a section are one stop of Tab. The others say
# library-filter-chip-place.
library-filter-check-first = 1 di { $count }, freccia su e freccia giù portano alle altre
# The first check box of the Shelf, Tag, or Author section while it is checked: the
# checked values move to the top of their section. "kind" is shelf, tag, or author.
library-filter-checked-first = { $kind ->
    [shelf] Gli scaffali spuntati
    [tag] I tag spuntati
   *[author] Gli autori spuntati
} vengono per primi
# The check box of a smart shelf in the Shelf section, for a screen reader, after its name
# and its books: a plain shelf says no such words.
library-filter-smart-shelf = scaffale smart
# The note beside the heading Series of the Filter panel: one series is chosen.
library-filter-one-chosen = 1 selezionata
# The note beside the heading Series of the Filter panel: no series is chosen.
library-filter-none-chosen = Nessuna selezionata
library-filter-any-series = Qualsiasi serie
library-show-all-shelves = Mostra tutti gli scaffali ({ $count })
# The pencil of a smart shelf in the Filter panel, for a screen reader: "Edit the smart
# shelf Short books".
library-edit-smart-shelf = Modifica lo scaffale smart { $name }
# The line under the rows of the Tag and the Author sections while others stay hidden:
# "3 of 41 tags · type to find more". "total" is the count with a group separator.
library-filter-more-tags = { $count ->
    [one] { $shown } su 1 tag · digita per trovarne altri
    [many] { $shown } su { $total } di tag · digita per trovarne altri
   *[other] { $shown } su { $total } tag · digita per trovarne altri
}
library-filter-more-authors = { $count ->
    [one] { $shown } su 1 autore · digita per trovarne altri
    [many] { $shown } su { $total } di autori · digita per trovarne altri
   *[other] { $shown } su { $total } autori · digita per trovarne altri
}
# The button that shows every genre: "All 14".
library-all-genres = Tutti e { $count }
# The switch of the books on a device: "Only books on Kobo Libra 2".
library-only-on-device = Solo i libri su { $name }
# The chip of that filter, the mark on the cover of a book on the device ("On Kobo Clara
# 2E", LibraryOnDevice.dc.html), and the title of the column of the device in the list
# ("On Kobo", LibraryListOnDevice.dc.html).
library-on-device = Su { $name }
library-on-the-device = Sul dispositivo
# The button over the cover of a book that is not on the device, while the pointer is on
# the book: "Send to Kobo" (LibraryOnDevice.dc.html).
library-send-to = Invia al { $maker }
library-send-to-device = Invia al dispositivo
# The button in the column of the device in the list, on the row under the pointer
# (LibraryListOnDevice.dc.html).
library-send-short = Invia
# The chips of the filters: "Author: George Eliot".
library-chip-shelf = Scaffale: { $value }
library-chip-author = Autore: { $value }
library-chip-series = Serie: { $value }
library-chip-language = Lingua: { $value }
library-chip-format = Formato: { $value }
library-chip-genre = Genere: { $value }
library-chip-tag = Tag: { $value }
# The line of the chips: "Showing 12 of 1,204 books:".
library-showing = Ne vedi { $shown } su { $books }:
# The line of the chips for a screen reader: the line, then the filters, "Showing 12 of
# 1,204 books: Tamil, Comics".
library-showing-spoken = { $line } { $filters }
# The chosen status tab among the filters of that line, first: "Showing 0 of 21 books:
# Reading tab, Shelf: favorites". With All chosen, the line does not name the tab.
library-showing-tab = scheda { $tab }
# What a chip of a filter does, for a screen reader.
library-filter-chip-description = Rimuove questo filtro

### The series.

# The tile of a series: "5 of 6 · 2 read".
library-series-of = { $books } di { $size }
library-with-read = { $count } · letti: { $read }
# The line of the page of a series: "5 of 6 books here".
library-series-page-of = { $books } di { $size } libri qui
library-series-page-here = { $books } qui
library-series-start = Inizia { $title }
library-series-continue = Continua { $title }
library-series-read-again = Rileggi { $title }
# The books of a series that the library does not have.
library-series-gap-book = Libro { $number }
library-series-gap-books = Libri da { $from } a { $to }

### The welcome screen.

library-welcome = Ti diamo il benvenuto in { -brand-name }
library-welcome-lead = I tuoi libri, le tue evidenziazioni e il tuo e-⁠reader, in un unico posto. Inizia dai libri che hai già.
library-welcome-add = Aggiungi libri
# The files that "Add books" takes, as the overlay of a drop names them (import-drop-accepted of
# import.ftl), comics too. The picture of the introduction has a short form
# (intro-picture-add-books-line of intro.ftl).
library-welcome-add-line = File EPUB, MOBI, AZW3, PDF e OEB, e fumetti CBZ, CB7 e CBT. I formati più vecchi ricevono una copia EPUB 3 per la lettura.
library-welcome-choose = Scegli file…
library-welcome-import = Importa da calibre
library-welcome-import-line = Conserva copertine, serie, tag, valutazioni, recensioni, scaffali di Goodreads e i dati di Kobo. Avviene una sola volta e calibre resta com’è.
library-welcome-remote = Usa le biblioteche di un altro dispositivo
library-welcome-remote-line = { $system ->
    [mac] I tuoi libri sono su un altro dispositivo; leggili anche su questo Mac.
   *[other] I tuoi libri sono su un altro dispositivo; leggili anche su questo computer.
}
library-welcome-drop = Oppure rilascia i file dei libri in un punto qualsiasi di questa finestra.
# The place of the welcome page for a screen reader: "My library, No books yet". "line" is
# a text of format-no-books-yet or format-no-books.
library-welcome-spoken = { $name }, { $line }
# The description of "Add books" of the welcome for a screen reader: the place, then the
# line of the formats. The end of the first run gives the focus to "Add books", and Orca
# says no group around a control there: "My library, No books yet. EPUB, MOBI, …".
library-welcome-add-spoken = { $place }. { $line }

### The import from calibre and the jobs.

library-scan-none = Nessun libro trovato
# The scan of a calibre library: "Found 1,204 books, 3.2 GB".
library-scan = La scansione ha trovato { $books }, { $size }
library-estimate-short = Meno di un minuto per questa biblioteca.
library-estimate-minutes = { $minutes ->
    [one] Circa 1 minuto per questa biblioteca.
    [many] Circa { $minutes } di minuti per questa biblioteca.
   *[other] Circa { $minutes } minuti per questa biblioteca.
}
library-estimate-hours = { $hours ->
    [one] Circa 1 ora per questa biblioteca.
    [many] Circa { $hours } di ore per questa biblioteca.
   *[other] Circa { $hours } ore per questa biblioteca.
}
library-estimate-hours-minutes = Circa { $hours ->
    [one] 1 ora
    [many] { $hours } di ore
   *[other] { $hours } ore
} e { $minutes ->
    [one] 1 minuto
    [many] { $minutes } di minuti
   *[other] { $minutes } minuti
} per questa biblioteca.
# The button that starts the import from calibre, without a count. A verb.
library-import = Importa
# The same button with the count: "Import 1,204 books".
library-import-books = Importa { $books }
# The progress of a job: "12 of 1,204".
library-done-of-total = { $done } di { $total }
library-import-headline = Importazione in corso: { $done } di { $total } { $count ->
    [one] libro
    [many] di libri
   *[other] libri
}
# The book that the import copies now.
library-import-now = ora: { $title }
library-import-now-copying = ora: { $title }, copia in corso
library-import-now-converting = ora: { $title }, conversione da { $format } a EPUB 3
library-import-note = I libri compaiono qui sotto man mano che arrivano. Puoi leggere e sincronizzare mentre l’importazione è in corso.
library-stop-import = Interrompi importazione
# The time left: "About 2 h 5 min left". "time" is a text of library-time-*.
library-left-short = Tempo rimanente: meno di un minuto
library-left-about = Tempo rimanente: circa { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
# The line of an import in the status stack of the sidebar: "412 of 1,206 · 10 min left".
# "progress" is a text of library-done-of-total, "time" a text of library-time-*. The time
# left goes on after "·" in small letters.
library-stack-left = { $progress } · tempo rimanente: { $time }
library-stack-left-short = { $progress } · tempo rimanente: meno di un minuto
# The line of the switcher of the libraries during an import.
library-importing = Importazione · { $progress }
# The toast of a step of the background that failed: the step, then $reason, the message of
# the error ("The disk is full. Make space on the disk, then try again.") or
# core-job-stopped-unexpectedly.
library-job-failed = { $kind ->
    [import] L’importazione da calibre si è interrotta.
    [compact] La liberazione di spazio si è interrotta.
    [covers] La ricerca delle copertine si è interrotta.
   *[details] La ricerca dei dettagli si è interrotta.
} { $reason }
library-import-stopped = Importazione interrotta. La biblioteca { $library } contiene { $done } di { $books }.
library-imported = Hai importato { $books } nella biblioteca { $library }.
library-import-problems = { $count ->
    [one] 1 libro ha avuto problemi.
    [many] { $count } di libri hanno avuto problemi.
   *[other] { $count } libri hanno avuto problemi.
}
# The line under the problems that the notice of an import that ended lists
# (ImportDone.dc.html).
library-import-more-problems = { $count ->
    [one] 1 altro libro ha avuto problemi.
    [many] Altri { $count } di libri hanno avuto problemi.
   *[other] Altri { $count } libri hanno avuto problemi.
}
library-compact-stopped = Liberazione dello spazio interrotta. Non è cambiato nulla.
library-compacted = Spazio di { $library } liberato.
library-covers-stopped = La ricerca delle copertine si è interrotta.
library-covers-ended = La ricerca delle copertine è terminata.
library-details-stopped = La ricerca dei dettagli si è interrotta.
library-details-ended = La ricerca dei dettagli è terminata.

### The library of another device and the status card.

library-unreachable = Impossibile raggiungere { $name }.
library-unreachable-text = I libri disponibili offline si aprono ancora. L’avanzamento e le evidenziazioni arrivano a { $name } quando torna raggiungibile. { -brand-name } riprova ogni 30 secondi.
# The Sync button while the other device cannot be reached.
library-sync-needs = Serve { $name } per sincronizzare
library-sending-to = Invio a { $name }
# The changes made offline that go to the other device: "2 of 5 changes from offline".
library-sending = { $sent } di { $count ->
    [one] 1 modifica
    [many] { $shown } di modifiche
   *[other] { $shown } modifiche
} offline
# The levels are names of server-level-*.
library-access-request = Chiede l’accesso { $level }. Ora ha l’accesso { $current }.
library-pair-request = Chiede di aprire le tue biblioteche. Riceve il livello { $level }; puoi cambiarlo nelle Impostazioni.
library-libraries-on = Biblioteche su { $name }
library-connection-to = Connessione a { $name }…
library-libraries = { $count ->
    [0] Ancora nessuna biblioteca
    [one] 1 biblioteca
    [many] { $shown } di biblioteche
   *[other] { $shown } biblioteche
}
# The books of a library that are available offline: "12 offline".
library-offline-count = { $count } offline
