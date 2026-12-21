## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Aggiungi
# The status while the app adds the books.
import-adding-books = Aggiunta dei libri
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Aggiunta del libro { $current } di { $total }
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Conversione del libro { $current } di { $total } in EPUB 3
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Caricamento del libro { $current } di { $total }
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] Nessun libro aggiunto.
    [one] 1 libro aggiunto.
    [many] { $count } di libri aggiunti.
   *[other] { $count } libri aggiunti.
}
import-added-to = { $count ->
    [0] Nessun libro aggiunto.
    [one] 1 libro aggiunto alla biblioteca { $library }.
    [many] { $count } di libri aggiunti alla biblioteca { $library }.
   *[other] { $count } libri aggiunti alla biblioteca { $library }.
}
import-files-skipped = { $count ->
    [one] 1 file saltato.
    [many] { $count } di file saltati.
   *[other] { $count } file saltati.
}
import-already = Già nella biblioteca: { $count }.
# A comic archive without a page image.
import-no-pages = File “{ $name }” saltato: non contiene immagini delle pagine.
# The reason is a sentence of the importer.
import-failed = Impossibile aggiungere { $name }: { $reason }
import-more-failed = Altri file non aggiunti: { $count }.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = senza nome

### The overlay of a drop.

import-drop-accepted = { -brand-name } aggiunge file EPUB, MOBI, AZW3, PDF e OEB e fumetti CBZ, CB7 e CBT, e converte MOBI e AZW3 in EPUB 3.
import-drop-unsaved = Prima salva o annulla le modifiche
import-drop-no-library = Apri una biblioteca per aggiungere libri
import-drop-no-library-note = Prima crea una biblioteca o importane una da calibre.
import-drop-cant-add = { -brand-name } non può aggiungere questi file
import-drop-cant-add-books = { $system ->
    [mac] Questo Mac non può aggiungere libri
   *[other] Questo computer non può aggiungere libri
}
# The name is the name of the other device.
import-drop-needs-admin = Per aggiungere libri serve il livello Amministratore su { $name }.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Rilascia per aggiungere { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
} alla biblioteca { $library }
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] 1 file viene saltato.
    [many] { $count } di file vengono saltati.
   *[other] { $count } file vengono saltati.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } ne legge i dettagli.
    [many] { -brand-name } ne legge i dettagli.
   *[other] { -brand-name } ne legge i dettagli.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } ne legge i dettagli e converte { $formats } in EPUB 3.
    [many] { -brand-name } ne legge i dettagli e converte { $formats } in EPUB 3.
   *[other] { -brand-name } ne legge i dettagli e converte { $formats } in EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } e { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Saltato
import-drop-folder = Cartella
import-drop-file = File
# The files after the first rows of the list: "and 7 more".
import-drop-more = e { $count } in più

### Import from calibre.

import-title = Importa da calibre
import-subtitle = { -brand-name } copia una sola volta la tua biblioteca di calibre. calibre resta esattamente com’è.
# The labels of the fields.
import-field-source = Biblioteca di calibre
import-field-into = Importa in
import-field-keeps = Cosa viene copiato
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = Cosa viene copiato: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Titoli, autori, serie e tag
import-keep-files = File dei libri e copertine
import-keep-ids = ID dei libri e identificativi
import-keep-ratings = Valutazioni e recensioni
import-keep-kobo = Dati di lettura del Kobo
import-keep-goodreads = Scaffali e date di Goodreads
import-keep-converted = MOBI e AZW3 convertiti in EPUB 3
import-choose = Scegli…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Scegli un’altra biblioteca di calibre…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = La biblioteca di calibre attuale: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } in { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. Ora la nuova biblioteca si chiama { $name }.
# The button of the folder dialog.
import-choose-prompt = Scegli
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = Lettura della biblioteca…
import-new-library = Una nuova biblioteca
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = Importa in una nuova biblioteca
import-name-placeholder = Nome della biblioteca
# A library without books, in the list of the libraries.
import-empty = Vuota
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, vuota
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } di { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Identificativi
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Libri
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Ricerca dei libri già presenti nella biblioteca { $library }…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] La biblioteca { $library } ha tutti i libri di questa biblioteca di calibre.
    [one] 1 libro non è ancora nella biblioteca { $library }.
    [many] { $new } di libri non sono ancora nella biblioteca { $library }.
   *[other] { $new } libri non sono ancora nella biblioteca { $library }.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Spunta un libro in fondo all’elenco per importarne un’altra copia.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Già nella biblioteca { $library } · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = Il tempo necessario appare dopo la scelta della biblioteca.
import-keep-using = Puoi continuare a usare { -brand-name } durante l’importazione. I libri appaiono man mano che arrivano.
import-cancel = Annulla
# The status while the app starts the import.
import-starting = Avvio dell’importazione
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = Ora la finestra mostra la biblioteca in cui vanno i libri.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Scegli la cartella della tua biblioteca di calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } può aprire solo una cartella che scegli tu. Il Finder si apre in { $default }.
   *[other] { -brand-name } può aprire solo una cartella che scegli tu. La finestra per scegliere la cartella si apre in { $default }.
}
import-sandbox-button = Scegli la biblioteca di calibre…

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Importa da Goodreads
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Scaffali, valutazioni, recensioni e date di lettura da un’esportazione di Goodreads.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = Su goodreads.com, apri { $books }, poi { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Fai clic su { $button }. Quando l’esportazione è pronta, scaricala.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Scegli qui il file. Si chiama { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Cambiano solo i libri già presenti nella biblioteca { $library }.
import-goodreads-notice-note = Vedrai prima ogni modifica. Le recensioni arrivano intere, anche quelle lunghe.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Scegli file…
import-goodreads-prompt = Scegli
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } non è riuscito a leggere questo file. Scegli il file generato da Export Library.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = Questo file è troppo grande per un’importazione: { -brand-name } legge al massimo { $size } MB. Non è stato importato nulla. Dividi il file, poi importa ogni parte.
# The chosen file is not text.
import-goodreads-not-text = Questo file non è un’esportazione della biblioteca di Goodreads: non è un file di testo. Scegli il file generato da Export Library.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = Lettura dell’esportazione…
import-goodreads-reading-note = { -brand-name } cerca ogni libro dell’esportazione nella biblioteca { $library }.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · spunta le modifiche da importare. Non cambia nulla finché non importi.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = trovato tramite ID Goodreads
import-goodreads-found-by-isbn = trovato tramite ISBN
import-goodreads-found-by-title = trovato tramite titolo e autore
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = La recensione intera, { $length } caratteri. La biblioteca { $library } ne ha i primi { $start }: la sincronizzazione con Goodreads non ne fornisce di più.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = Queste modifiche arrivano insieme.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] Importa 1 modifica
    [many] Importa { $count } di modifiche
   *[other] Importa { $count } modifiche
}
# The button of the review while the app reads the export.
import-goodreads-import = Importa
# The button of the review while the import runs.
import-goodreads-importing = Importazione in corso…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = Non importati
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 libro dell’esportazione
    [many] { $count } di libri dell’esportazione
   *[other] { $count } libri dell’esportazione
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = Non presente nella biblioteca { $library }
import-goodreads-several-books = Corrisponde a { $count } libri nella biblioteca { $library }
import-goodreads-another-edition = Un’altra edizione nell’esportazione corrisponde a questo libro
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] 1 altro libro dell’esportazione è uguale nella biblioteca { $library }.
    [many] Altri { $count } di libri dell’esportazione sono uguali nella biblioteca { $library }.
   *[other] Altri { $count } libri dell’esportazione sono uguali nella biblioteca { $library }.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Niente da importare
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] L’altro libro dell’esportazione è uguale nella biblioteca { $library }.
    [many] Gli altri { $count } di libri dell’esportazione sono uguali nella biblioteca { $library }.
   *[other] Gli altri { $count } libri dell’esportazione sono uguali nella biblioteca { $library }.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] Il libro dell’esportazione è uguale nella biblioteca { $library }.
    [many] I { $count } di libri dell’esportazione sono uguali nella biblioteca { $library }.
   *[other] I { $count } libri dell’esportazione sono uguali nella biblioteca { $library }.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = Nessun libro dell’esportazione è nella biblioteca { $library }.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Importazione da Goodreads completata
import-goodreads-done-changed = { $count ->
    [one] 1 libro modificato nella biblioteca { $library }
    [many] { $count } di libri modificati nella biblioteca { $library }
   *[other] { $count } libri modificati nella biblioteca { $library }
}
import-goodreads-done-nothing = Nessuna modifica nella biblioteca { $library }.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· questi elementi non sono stati importati
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Non spuntato.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Hai importato le modifiche di 1 libro da Goodreads.
    [many] Hai importato le modifiche di { $count } di libri da Goodreads.
   *[other] Hai importato le modifiche di { $count } libri da Goodreads.
}
