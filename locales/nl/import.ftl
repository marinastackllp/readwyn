## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Voeg toe
# The status while the app adds the books.
import-adding-books = Boeken worden toegevoegd
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Boek { $current } van { $total } wordt toegevoegd
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Boek { $current } van { $total } wordt naar EPUB 3 geconverteerd
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Boek { $current } van { $total } wordt geüpload
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] Geen boeken toegevoegd.
    [one] 1 boek toegevoegd.
   *[other] { $count } boeken toegevoegd.
}
import-added-to = { $count ->
    [0] Geen boeken toegevoegd.
    [one] 1 boek toegevoegd aan { $library }.
   *[other] { $count } boeken toegevoegd aan { $library }.
}
import-files-skipped = { $count ->
    [one] 1 bestand overgeslagen.
   *[other] { $count } bestanden overgeslagen.
}
import-already = { $count } al in de bibliotheek.
# A comic archive without a page image.
import-no-pages = ‘{ $name }’ overgeslagen: er staan geen pagina-afbeeldingen in.
# The reason is a sentence of the importer.
import-failed = { $name } kon niet worden toegevoegd: { $reason }
import-more-failed = Nog { $count } mislukt.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = de bibliotheek

### The overlay of a drop.

import-drop-accepted = { -brand-name } voegt EPUB-, MOBI-, AZW3-, PDF- en OEB-bestanden en CBZ-, CB7- en CBT-strips toe en converteert MOBI, AZW3, PDF en OEB naar EPUB 3.
import-drop-unsaved = Bewaar of annuleer eerst je wijzigingen
import-drop-no-library = Open een bibliotheek om boeken toe te voegen
import-drop-no-library-note = Maak eerst een bibliotheek aan of importeer er een uit calibre.
import-drop-cant-add = { -brand-name } kan deze bestanden niet toevoegen
import-drop-cant-add-books = { $system ->
    [mac] Deze Mac kan geen boeken toevoegen
   *[other] Deze computer kan geen boeken toevoegen
}
# The name is the name of the other device.
import-drop-needs-admin = Voor het toevoegen van boeken is het niveau ‘Beheerder’ nodig op { $name }.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Zet neer om { $count ->
    [one] 1 boek
   *[other] { $count } boeken
} toe te voegen aan { $library }
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] 1 bestand wordt overgeslagen.
   *[other] { $count } bestanden worden overgeslagen.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } leest de gegevens van het boek.
   *[other] { -brand-name } leest de gegevens van de boeken.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } leest de gegevens van het boek en converteert { $formats } naar EPUB 3.
   *[other] { -brand-name } leest de gegevens van de boeken en converteert { $formats } naar EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } en { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Overgeslagen
import-drop-folder = Map
import-drop-file = Bestand
# The files after the first rows of the list: "and 7 more".
import-drop-more = en nog { $count }

### Import from calibre.

import-title = Importeer uit calibre
import-subtitle = { -brand-name } kopieert je calibre-bibliotheek één keer. calibre blijft precies zoals het is.
# The labels of the fields.
import-field-source = calibre-bibliotheek
import-field-into = Importeer in
import-field-keeps = Wat er meekomt
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = Wat er meekomt: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Titels, auteurs, series en tags
import-keep-files = Boekbestanden en omslagen
import-keep-ids = Boek-ID’s en identificatiecodes
import-keep-ratings = Beoordelingen en recensies
import-keep-kobo = Leesgegevens van Kobo
import-keep-goodreads = Planken en datums van Goodreads
import-keep-converted = MOBI, AZW3 en PDF geconverteerd naar EPUB 3
import-choose = Kies…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Kies andere calibre-bibliotheek…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = Huidige calibre-bibliotheek: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } in { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. De nieuwe bibliotheek heet nu { $name }.
# The button of the folder dialog.
import-choose-prompt = Kies
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = De bibliotheek wordt gelezen…
import-new-library = Nieuwe bibliotheek
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = Importeer in een nieuwe bibliotheek
import-name-placeholder = Naam van bibliotheek
# A library without books, in the list of the libraries.
import-empty = Leeg
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, leeg
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } van { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Identificatiecodes
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Boeken
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Zoeken naar de boeken die { $library } heeft…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library } heeft elk boek van deze calibre-bibliotheek.
    [one] 1 boek staat nog niet in { $library }.
   *[other] { $new } boeken staan nog niet in { $library }.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Vink onderaan een boek aan om nog een kopie te importeren.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Al in { $library } · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = De duur verschijnt zodra je de bibliotheek kiest.
import-keep-using = Je kunt { -brand-name } blijven gebruiken terwijl de import loopt. Boeken verschijnen zodra ze binnenkomen.
import-cancel = Annuleer
# The status while the app starts the import.
import-starting = De import wordt gestart
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = Het venster toont nu de bibliotheek waar de boeken naartoe gaan.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Kies de map van je calibre-bibliotheek.
import-sandbox-note = { $system ->
    [mac] { -brand-name } kan alleen een map openen die je kiest. De Finder opent in { $default }.
   *[other] { -brand-name } kan alleen een map openen die je kiest. Het venster om de map te kiezen opent in { $default }.
}
import-sandbox-button = Kies calibre-bibliotheek…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = Importeer van { $device }
# The item of the menu of "Add books".
import-device-menu = Importeer van { $device }…
# The line under import-device-title on the welcome page.
import-device-welcome-line = Kopieert de boeken naar deze bibliotheek. De e-⁠reader blijft zoals hij is.
import-device-subtitle = { -brand-name } kopieert de boeken. De e-⁠reader blijft zoals hij is.
# The label of the list.
import-device-books = Boeken
# While the app reads the list of the books from the e-reader.
import-device-reading = De e-⁠reader wordt gelezen…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] 1 boek op de e-⁠reader staat niet in { $library }.
   *[other] { $count } boeken op de e-⁠reader staan niet in { $library }.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] Nog 1 boek staat er al in.
   *[other] Nog { $count } boeken staan er al in.
}
# The check box that ticks every book, or none.
import-device-all = Alle boeken
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $chosen } van { $total } gekozen
# The heading over the books that cannot come in, with their count.
import-device-cannot = Deze boeken kunnen niet worden geïmporteerd · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = Heeft een kopieerbeveiliging
import-device-cloud = Alleen in de cloud, niet op de e-⁠reader
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } leest geen { $format }-bestanden
import-device-gone = Het bestand staat niet meer op de e-⁠reader
import-device-damaged = Het bestand is beschadigd
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent } gelezen
import-device-finished = uitgelezen
import-device-not-opened = niet geopend
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = door { $author }. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = Je voortgang, markeringen en notities komen mee met een synchronisatie.
import-device-sync-offer = Als de boeken binnen zijn, biedt { -brand-name } die aan.
# The sheet when the library has every book of the e-reader.
import-device-none = Elk boek op { $device } staat al in { $library }.
# The sheet when the e-reader has no book.
import-device-no-books = Er staan geen boeken op { $device }.
import-device-cancel = Annuleer
import-device-done = Gereed
# The title of the import in the sidebar while it runs.
import-device-running = Importeren van { $device }
# The notice in the library while the import runs, under its bar.
import-device-note = Houd { $device } aangesloten. Je kunt lezen terwijl de import loopt.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = { $books } van { $device } geïmporteerd in { $library }.
import-device-imported-none = Er zijn geen nieuwe boeken van { $device } gekomen.
import-device-left-out = { $count ->
    [one] 1 boek is niet geïmporteerd.
   *[other] { $count } boeken zijn niet geïmporteerd.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: heeft een kopieerbeveiliging
import-device-why-cloud = { $title }: alleen in de cloud, niet op de e-⁠reader
import-device-why-format = { $title }: { -brand-name } leest geen { $format }-bestanden
import-device-why-gone = { $title }: het bestand staat niet meer op de e-⁠reader
import-device-why-damaged = { $title }: het bestand is beschadigd
import-device-more = { $count ->
    [one] Nog 1 boek is niet geïmporteerd.
   *[other] Nog { $count } boeken zijn niet geïmporteerd.
}
# The buttons of the notice.
import-device-show = Toon de nieuwe boeken
import-device-bring = Haal voortgang en markeringen op…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = De import is gestopt: de verbinding met de e-⁠reader is verbroken.
import-device-stopped = De import is gestopt.
import-device-connect-again = { $done } van { $books } staan in { $library }. Sluit de e-⁠reader aan en importeer opnieuw om de rest op te halen.
import-device-again = { $done } van { $books } staan in { $library }. Importeer opnieuw om de rest op te halen.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Importeer uit Goodreads
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Je planken, beoordelingen, recensies en leesdatums, uit een export van Goodreads.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = Open op goodreads.com { $books } en daarna { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Klik op { $button }. Download de export zodra die klaar is.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Kies hier het bestand. Het heet { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Alleen boeken die al in { $library } staan, veranderen.
import-goodreads-notice-note = Je ziet eerst elke wijziging. Recensies komen volledig binnen, ook de lange.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Kies bestand…
import-goodreads-prompt = Kies
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } kon dit bestand niet lezen. Kies het bestand dat je met Export Library krijgt.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = Dit bestand is te groot voor een import: { -brand-name } leest tot { $size } MB. Er is niets geïmporteerd. Splits het bestand en importeer elk deel.
# The chosen file is not text.
import-goodreads-not-text = Dit bestand is geen bibliotheekexport van Goodreads: het is geen tekstbestand. Kies het bestand dat Export Library oplevert.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = De export wordt gelezen…
import-goodreads-reading-note = { -brand-name } zoekt elk boek van de export in { $library }.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · vink de wijzigingen aan die je wilt importeren. Er verandert niets totdat je importeert.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = gevonden via Goodreads-ID
import-goodreads-found-by-isbn = gevonden via ISBN
import-goodreads-found-by-title = gevonden via titel en auteur
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = De hele recensie, { $length } tekens. { $library } heeft de eerste { $start }: meer geeft een synchronisatie met Goodreads niet.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = Deze komen samen binnen.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] Importeer 1 wijziging
   *[other] Importeer { $count } wijzigingen
}
# The button of the review while the app reads the export.
import-goodreads-import = Importeer
# The button of the review while the import runs.
import-goodreads-importing = Importeren…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = Niet geïmporteerd
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 boek van de export
   *[other] { $count } boeken van de export
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = Niet in { $library }
import-goodreads-several-books = Komt overeen met { $count } boeken in { $library }
import-goodreads-another-edition = Een andere editie in de export hoort bij dit boek
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] 1 ander boek van de export is hetzelfde in { $library }.
   *[other] { $count } andere boeken van de export zijn hetzelfde in { $library }.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Niets te importeren
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] Het andere boek van de export is hetzelfde in { $library }.
   *[other] De andere { $count } boeken van de export zijn hetzelfde in { $library }.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] Het boek van de export is hetzelfde in { $library }.
   *[other] De { $count } boeken van de export zijn hetzelfde in { $library }.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = Geen enkel boek van de export staat in { $library }.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Geïmporteerd uit Goodreads
import-goodreads-done-changed = { $count ->
    [one] 1 boek gewijzigd in { $library }
   *[other] { $count } boeken gewijzigd in { $library }
}
import-goodreads-done-nothing = Er is niets gewijzigd in { $library }.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· deze zijn niet binnengekomen
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Niet aangevinkt.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] De wijzigingen van 1 boek zijn geïmporteerd uit Goodreads.
   *[other] De wijzigingen van { $count } boeken zijn geïmporteerd uit Goodreads.
}
