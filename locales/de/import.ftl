## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Hinzufügen
# The status while the app adds the books.
import-adding-books = Bücher werden hinzugefügt
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Buch { $current } von { $total } wird hinzugefügt
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Buch { $current } von { $total } wird in EPUB 3 konvertiert
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Buch { $current } von { $total } wird hochgeladen
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] Keine Bücher hinzugefügt.
    [one] 1 Buch hinzugefügt.
   *[other] { $count } Bücher hinzugefügt.
}
import-added-to = { $count ->
    [0] Keine Bücher hinzugefügt.
    [one] 1 Buch zur Bibliothek „{ $library }“ hinzugefügt.
   *[other] { $count } Bücher zur Bibliothek „{ $library }“ hinzugefügt.
}
import-files-skipped = { $count ->
    [one] 1 Datei übersprungen.
   *[other] { $count } Dateien übersprungen.
}
import-already = { $count } bereits in der Bibliothek.
# A comic archive without a page image.
import-no-pages = „{ $name }“ übersprungen: Das Archiv enthält keine Seitenbilder.
# The reason is a sentence of the importer.
import-failed = { $name } konnte nicht hinzugefügt werden: { $reason }
import-more-failed = { $count } weitere fehlgeschlagen.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = Ohne Namen

### The overlay of a drop.

import-drop-accepted = { -brand-name } fügt EPUB-, MOBI-, AZW3-, PDF- und OEB-Dateien sowie CBZ-, CB7- und CBT-Comics hinzu und konvertiert MOBI, AZW3, PDF und OEB in EPUB 3.
import-drop-unsaved = Speichere oder verwirf zuerst deine Änderungen
import-drop-no-library = Öffne eine Bibliothek, um Bücher hinzuzufügen
import-drop-no-library-note = Erstelle zuerst eine Bibliothek oder importiere eine aus calibre.
import-drop-cant-add = { -brand-name } kann diese Dateien nicht hinzufügen
import-drop-cant-add-books = { $system ->
    [mac] Dieser Mac kann keine Bücher hinzufügen
   *[other] Dieser Computer kann keine Bücher hinzufügen
}
# The name is the name of the other device.
import-drop-needs-admin = Zum Hinzufügen von Büchern ist die Stufe „Admin“ auf { $name } nötig.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Ablegen, um { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
} zur Bibliothek „{ $library }“ hinzuzufügen
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] 1 Datei wird übersprungen.
   *[other] { $count } Dateien werden übersprungen.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } liest die Details der Datei.
   *[other] { -brand-name } liest die Details der Dateien.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } liest die Details der Datei und konvertiert { $formats } in EPUB 3.
   *[other] { -brand-name } liest die Details der Dateien und konvertiert { $formats } in EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } und { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Übersprungen
import-drop-folder = Ordner
import-drop-file = Datei
# The files after the first rows of the list: "and 7 more".
import-drop-more = und { $count } weitere

### Import from calibre.

import-title = Aus calibre importieren
import-subtitle = { -brand-name } kopiert deine calibre-Bibliothek einmal. calibre bleibt genau so, wie es ist.
# The labels of the fields.
import-field-source = calibre-Bibliothek
import-field-into = Importieren in
import-field-keeps = Was übernommen wird
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = Was übernommen wird: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Titel, Autoren, Reihen und Tags
import-keep-files = Buchdateien und Cover
import-keep-ids = Buch-IDs und Kennungen
import-keep-ratings = Bewertungen und Rezensionen
import-keep-kobo = Kobo-Lesedaten
import-keep-goodreads = Goodreads-Regale und -⁠Datumsangaben
import-keep-converted = MOBI, AZW3 und PDF in EPUB 3 konvertiert
import-choose = Wählen …
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Andere calibre-Bibliothek wählen …
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = Aktuelle calibre-Bibliothek: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } in { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. Die neue Bibliothek heißt jetzt { $name }.
# The button of the folder dialog.
import-choose-prompt = Wählen
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = Bibliothek wird gelesen …
import-new-library = Neue Bibliothek
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = In eine neue Bibliothek importieren
import-name-placeholder = Name der Bibliothek
# A library without books, in the list of the libraries.
import-empty = Leer
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, leer
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } von { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Kennungen
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Bücher
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Es wird geprüft, welche Bücher die Bibliothek „{ $library }“ schon hat …
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] Die Bibliothek „{ $library }“ hat jedes Buch dieser calibre-Bibliothek.
    [one] 1 Buch ist noch nicht in der Bibliothek „{ $library }“.
   *[other] { $new } Bücher sind noch nicht in der Bibliothek „{ $library }“.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Hake ein Buch am Ende ab, um eine weitere Kopie zu importieren.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Bereits in „{ $library }“ · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = Die Dauer wird angezeigt, sobald du die Bibliothek gewählt hast.
import-keep-using = Du kannst { -brand-name } weiter verwenden, während der Import läuft. Bücher erscheinen, sobald sie ankommen.
import-cancel = Abbrechen
# The status while the app starts the import.
import-starting = Import wird gestartet
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = Das Fenster zeigt jetzt die Bibliothek, in die die Bücher kommen.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Wähle den Ordner deiner calibre-Bibliothek.
import-sandbox-note = { $system ->
    [mac] { -brand-name } kann nur einen Ordner öffnen, den du auswählst. Der Finder öffnet sich in { $default }.
   *[other] { -brand-name } kann nur einen Ordner öffnen, den du auswählst. Das Fenster zum Wählen des Ordners öffnet sich in { $default }.
}
import-sandbox-button = calibre-Bibliothek wählen …

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = Von { $device } importieren
# The item of the menu of "Add books".
import-device-menu = Von { $device } importieren …
# The line under import-device-title on the welcome page.
import-device-welcome-line = Kopiert die Bücher in diese Bibliothek. Der E-⁠Reader bleibt, wie er ist.
import-device-subtitle = { -brand-name } kopiert die Bücher. Der E-⁠Reader bleibt, wie er ist.
# The label of the list.
import-device-books = Bücher
# While the app reads the list of the books from the e-reader.
import-device-reading = E-⁠Reader wird gelesen …
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] 1 Buch auf dem E-⁠Reader ist nicht in der Bibliothek „{ $library }“.
   *[other] { $count } Bücher auf dem E-⁠Reader sind nicht in der Bibliothek „{ $library }“.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] 1 weiteres ist schon darin.
   *[other] { $count } weitere sind schon darin.
}
# The check box that ticks every book, or none.
import-device-all = Alle Bücher
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $chosen } von { $total } ausgewählt
# The heading over the books that cannot come in, with their count.
import-device-cannot = Diese Bücher können nicht importiert werden · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = Hat einen Kopierschutz
import-device-cloud = Nur in der Cloud, nicht auf dem E-⁠Reader
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } liest keine { $format }-Dateien
import-device-gone = Die Datei fehlt auf dem E-⁠Reader
import-device-damaged = Die Datei ist beschädigt
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent } gelesen
import-device-finished = fertig gelesen
import-device-not-opened = nicht geöffnet
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = von { $author }. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = Fortschritt, Markierungen und Notizen kommen mit einer Synchronisierung.
import-device-sync-offer = Sobald die Bücher da sind, bietet { -brand-name } sie an.
# The sheet when the library has every book of the e-reader.
import-device-none = Jedes Buch auf { $device } ist schon in der Bibliothek „{ $library }“.
# The sheet when the e-reader has no book.
import-device-no-books = Auf { $device } sind keine Bücher.
import-device-cancel = Abbrechen
import-device-done = Fertig
# The title of the import in the sidebar while it runs.
import-device-running = Wird von { $device } importiert
# The notice in the library while the import runs, under its bar.
import-device-note = Lass { $device } verbunden. Du kannst lesen, während der Import läuft.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = { $books } von { $device } in die Bibliothek „{ $library }“ importiert.
import-device-imported-none = Von { $device } kamen keine neuen Bücher.
import-device-left-out = { $count ->
    [one] 1 Buch wurde nicht importiert.
   *[other] { $count } Bücher wurden nicht importiert.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: hat einen Kopierschutz
import-device-why-cloud = { $title }: nur in der Cloud, nicht auf dem E-⁠Reader
import-device-why-format = { $title }: { -brand-name } liest keine { $format }-Dateien
import-device-why-gone = { $title }: die Datei fehlt auf dem E-⁠Reader
import-device-why-damaged = { $title }: die Datei ist beschädigt
import-device-more = { $count ->
    [one] 1 weiteres Buch wurde nicht importiert.
   *[other] { $count } weitere Bücher wurden nicht importiert.
}
# The buttons of the notice.
import-device-show = Neue Bücher anzeigen
import-device-bring = Fortschritt und Markierungen holen …
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = Der Import wurde gestoppt: Die Verbindung zum E-⁠Reader wurde getrennt.
import-device-stopped = Der Import wurde gestoppt.
import-device-connect-again = In der Bibliothek „{ $library }“: { $done } importiert, { $books } insgesamt. Verbinde den E-⁠Reader und importiere noch einmal, um den Rest zu holen.
import-device-again = In der Bibliothek „{ $library }“: { $done } importiert, { $books } insgesamt. Importiere noch einmal, um den Rest zu holen.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Aus Goodreads importieren
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Deine Regale, Bewertungen, Rezensionen und Lesezeiträume aus einem Goodreads-Export.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = Öffne auf goodreads.com { $books } und dann { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Klicke auf { $button }. Lade den Export herunter, sobald er bereit ist.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Wähle hier die Datei. Sie heißt { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Es ändern sich nur Bücher, die schon in „{ $library }“ sind.
import-goodreads-notice-note = Du siehst jede Änderung vorher. Rezensionen werden vollständig übernommen, auch die langen.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Datei wählen …
import-goodreads-prompt = Wählen
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } konnte diese Datei nicht lesen. Wähle die Datei, die „Export Library“ liefert.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = Diese Datei ist zu groß für einen Import: { -brand-name } liest bis zu { $size } MB. Es wurde nichts importiert. Teile die Datei und importiere dann jeden Teil.
# The chosen file is not text.
import-goodreads-not-text = Diese Datei ist kein Goodreads-Bibliotheksexport: Es ist keine Textdatei. Wähle die Datei, die „Export Library“ liefert.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = Export wird gelesen …
import-goodreads-reading-note = { -brand-name } sucht jedes Buch des Exports in „{ $library }“.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · hake die Änderungen ab, die importiert werden sollen. Erst beim Import ändert sich etwas.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = gefunden über die Goodreads-ID
import-goodreads-found-by-isbn = gefunden über die ISBN
import-goodreads-found-by-title = gefunden über Titel und Autor
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = Die ganze Rezension, { $length } Zeichen. „{ $library }“ hat die ersten { $start }: Mehr liefert eine Synchronisierung mit Goodreads nicht.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = Diese werden gemeinsam übernommen.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] 1 Änderung importieren
   *[other] { $count } Änderungen importieren
}
# The button of the review while the app reads the export.
import-goodreads-import = Importieren
# The button of the review while the import runs.
import-goodreads-importing = Wird importiert …
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = Nicht importiert
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 Buch des Exports
   *[other] { $count } Bücher des Exports
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = Nicht in „{ $library }“
import-goodreads-several-books = Passt zu { $count } Büchern in „{ $library }“
import-goodreads-another-edition = Eine andere Ausgabe im Export passt schon zu diesem Buch
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] 1 weiteres Buch des Exports stimmt mit „{ $library }“ überein.
   *[other] { $count } weitere Bücher des Exports stimmen mit „{ $library }“ überein.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Nichts zu importieren
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] Das andere Buch des Exports stimmt mit „{ $library }“ überein.
   *[other] Die anderen { $count } Bücher des Exports stimmen mit „{ $library }“ überein.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] Das Buch des Exports stimmt mit „{ $library }“ überein.
   *[other] Die { $count } Bücher des Exports stimmen mit „{ $library }“ überein.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = Kein Buch des Exports ist in „{ $library }“.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Aus Goodreads importiert
import-goodreads-done-changed = { $count ->
    [one] 1 Buch in „{ $library }“ geändert
   *[other] { $count } Bücher in „{ $library }“ geändert
}
import-goodreads-done-nothing = In „{ $library }“ hat sich nichts geändert.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· diese wurden nicht übernommen
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Nicht abgehakt.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Die Änderungen von 1 Buch wurden aus Goodreads importiert.
   *[other] Die Änderungen von { $count } Büchern wurden aus Goodreads importiert.
}
