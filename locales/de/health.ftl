## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Gleiche Datei
health-match-same-edition = Gleiche Ausgabe
health-match-same-text = Gleicher Text
health-match-other-edition = Gleiches Buch, andere Ausgabe
# The groups of the checks.
health-group-details = Details
health-group-series = Reihen
health-group-names = Namen
health-group-files = Dateien
# The names of the checks.
health-check-missing-details = Fehlende Details
health-check-small-cover = Kleines Cover
health-check-invalid-isbn = Ungültige ISBN
health-check-series-gap = Lücke in einer Reihe
health-check-series-same-number = Doppelte Nummer
health-check-series-order = Reihenfolge der Bände
health-check-series-in-title = Reihe im Titel
# The letter case: a text in capitals or in lower case.
health-check-case = Groß- und Kleinschreibung
health-check-author-spellings = Ein Autor, zwei Schreibweisen
health-check-did-not-convert = Nicht konvertiert
health-check-partly-converted = Teilweise konvertiert
health-check-broken-epub = Defektes EPUB
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = Diese Bücher haben keinen Wert in einem Feld, das zählt.
health-about-small-cover = Das Cover ist weniger als 870 Pixel hoch.
health-about-invalid-isbn = Die ISBN hat die falsche Länge oder eine falsche Prüfziffer.
health-about-series-gap = Die Bibliothek hat Bücher der Reihe vor und nach einer fehlenden Nummer.
health-about-series-same-number = Zwei Bücher einer Reihe haben dieselbe Nummer.
health-about-series-order = Die Reihenfolge der Nummern in der Reihe weicht von der Reihenfolge der Erscheinungsdaten ab.
health-about-series-in-title = Das Buch hat keine Reihe, und sein Titel enthält Angaben zur Reihe.
health-about-case = Ein Titel oder ein Autor steht ganz in Großbuchstaben oder ganz in Kleinbuchstaben.
health-about-author-spellings = Zwei Autorennamen sind nach der Normalisierung gleich.
health-about-did-not-convert = Eine Datei wurde nicht konvertiert. Eine spätere Version des Konverters versucht es erneut.
health-about-partly-converted = Eine Datei wurde nur teilweise konvertiert: Der Konverter hat den Text nach einer Grenze ausgelassen. Eine spätere Version des Konverters versucht es erneut.
health-about-broken-epub = Das Manifest und die Dateien des EPUB stimmen nicht überein, oder ein Link des Inhaltsverzeichnisses zeigt ins Leere.
health-about-drm = Das EPUB hat eine verschlüsselte Datei, die keine verschleierte Schrift ist.
# The fields that "Missing details" counts.
health-field-cover = Cover
health-field-description = Beschreibung
health-field-isbn = ISBN
health-field-publisher = Verlag
health-field-published = Erschienen
health-field-language = Sprache
health-field-genre = Genre
health-field-pages = Seiten
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = Cover
health-missing-description = Beschreibung
health-missing-isbn = ISBN
health-missing-publisher = Verlag
health-missing-published = Erscheinungsdatum
health-missing-language = Sprache
health-missing-genre = Genre
health-missing-pages = Seitenanzahl
# The fields that a fix changes.
health-fix-title = Titel
health-fix-authors = Autor
health-fix-series = Reihe

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Groß- und Kleinschreibung korrigieren …
health-panel-use-one-name = Einheitlichen Namen verwenden …
health-panel-move-to-series = In die Reihe verschieben …
health-panel-from-the-kept-book = Vom behaltenen Buch
health-panel-from-the-other-book = Vom anderen Buch
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · das behaltene Buch hat diese Datei
health-panel-comes-from-another-book = · kommt von einem anderen Buch
health-panel-comes-from-other-book = · kommt vom anderen Buch

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formate
health-rules-size = Größe
health-rules-added = Hinzugefügt
health-rules-status = Status
health-rules-highlights = Markierungen
health-rules-shelves = Regale
health-rules-no-books-look-like-same = Keine Bücher scheinen dasselbe Buch zu sein.
health-rules-these-books-look-like-same = Diese Bücher scheinen dasselbe Buch zu sein. Lege sie zu einem Buch zusammen oder markiere, dass sie keine Duplikate sind.
health-rules-nothing-to-fix = Nichts zu beheben.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = Nichts gefunden in den bisher gelesenen Dateien.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Als keine Duplikate markiert.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Ignorierte ausblenden
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
health-rules-no-taller-cover-open-library = Kein höheres Cover bei Open Library oder Google Books. Dieses Buch verschwindet aus „Kleines Cover“, bis sich sein Cover ändert.
health-rules-fetch-metadata = Details abrufen
health-rules-fetch-a-cover = Cover abrufen
health-rules-edit-details = Details bearbeiten
health-rules-fix-case = Groß- und Kleinschreibung korrigieren …
health-rules-move-to-series = In die Reihe verschieben …
health-rules-fix-case-2 = Groß- und Kleinschreibung korrigieren
health-rules-each-title-author-capitals-lower = Jeder Titel und jeder Autor, der ganz in Großbuchstaben oder ganz in Kleinbuchstaben steht, erhält die Groß- und Kleinschreibung eines Titels. Hake ab, was geändert werden soll. Nichts ändert sich, bis du speicherst.
health-rules-use-one-name = Einheitlichen Namen verwenden
health-rules-these-are-two-spellings-one = Das sind zwei Schreibweisen eines Autors. Wähle den Namen, den jedes Buch erhält.
health-rules-move-to-series-2 = In die Reihe verschieben
health-rules-series-information-moves-from-title = Die Angaben zur Reihe werden vom Titel in die Reihe verschoben. Hake ab, was geändert werden soll. Nichts ändert sich, bis du speicherst.
health-rules-save = Speichern
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
health-rules-reads = Lesedurchgänge
health-rules-identifiers = Kennungen
health-rules-reading-data = Lesedaten
health-rules-data-status = Status
health-rules-data-progress = Fortschritt
health-rules-data-rating = Bewertung
health-rules-data-review = Rezension
health-rules-data-bookmarks = Lesezeichen
health-rules-data-time-read = Lesezeit
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Wähle, was mit dieser Datei geschehen soll.
health-rules-choose-what-do-each-these = Wähle, was mit jeder dieser Dateien geschehen soll.
health-rules-done = Fertig
health-rules-add-to-that-book = Zu diesem Buch hinzufügen
health-rules-add-as-new-book = Als neues Buch hinzufügen
health-rules-skip = Überspringen

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Fehlende Details abrufen …
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Von Open Library und Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] Für „{ $library }“ werden bessere Cover gesucht. Es läuft immer nur eine Suche: Warte, bis sie endet.
   *[details] Für „{ $library }“ werden fehlende Details abgerufen. Es läuft immer nur eine Suche: Warte, bis sie endet.
}
health-fetch-search-details-stopped-error = Die Suche nach Details ist vorzeitig abgebrochen. Starte sie erneut.
health-fetch-starting-search-covers = Suche nach Covern wird gestartet
health-fetch-starting-search-details = Suche nach Details wird gestartet
health-fetch-open-library-asks-one-request = Open Library bittet um höchstens eine Anfrage pro Sekunde, daher dauert das eine Weile. Nichts ändert sich, bis du die Details prüfst.
health-fetch-nothing-changes-until-you-review = Bis zu deiner Prüfung ändert sich nichts.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = In der Bibliothek hat sich nichts geändert.
health-fetch-page-count = Seitenanzahl
health-fetch-genres = Genres
health-fetch-published-date = Erscheinungsdatum
health-fetch-no-source-knows-book = Keine Quelle kennt dieses Buch.
health-fetch-no-source-has-missing-fields = Keine Quelle hat die fehlenden Felder.
health-fetch-save-details = Details speichern

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

health-screen-saving = Wird gespeichert
health-screen-merging = Wird zusammengelegt
health-screen-fetching-a-cover = Cover wird abgerufen
health-screen-adding-books = Bücher werden hinzugefügt
health-screen-duplicates = Duplikate
health-screen-checks = Prüfungen
health-screen-library-health = Aufräumen
health-screen-loading = Wird geladen …
health-screen-fields-that-count = Felder, die zählen
health-screen-ignore-for-this-book = Für dieses Buch ignorieren
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Wieder anzeigen
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Widerrufen
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · beide Bücher haben eine solche Datei. Wähle die Datei, die du behältst.
health-screen-files = Dateien
health-screen-the-kept-book-gets = Das behaltene Buch erhält
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = Keine Lesedaten der anderen Bücher: nur ihre Dateien.
health-screen-status-progress-rating-review-kept = Der Status, der Fortschritt, die Bewertung und die Rezension des behaltenen Buchs bleiben.
health-screen-compaction-frees-files-removed-book = Die Dateien des entfernten Buchs werden vom Datenträger gelöscht, wenn du unter „Einstellungen › Bibliotheken“ auf „Platz freigeben“ klickst.
health-screen-cancel = Abbrechen
health-screen-merge = Zusammenlegen
health-screen-nothing-to-change = Nichts zu ändern.
health-screen-skip-all = Alle überspringen
health-screen-not-duplicates = Keine Duplikate
health-screen-merge-2 = Kopien zusammenlegen …
health-screen-keep-this-book = Dieses Buch behalten

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Details werden gespeichert
health-fetch-review-details = Details prüfen
health-fetch-stop = Stoppen
health-fetch-review-the-missing-details = Fehlende Details prüfen

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = Kopien von „{ $title }“ zusammengelegt.
health-rules-saved-changes = { $count ->
    [one] 1 Änderung gespeichert.
   *[other] { $count } Änderungen gespeichert.
}
# The toast after the review of "Add books".
health-rules-added-books = { $books ->
    [one] 1 Buch hinzugefügt.
   *[other] { $books } Bücher hinzugefügt.
}
health-rules-added-files = { $files ->
    [one] 1 Datei zu ihrem Buch hinzugefügt.
   *[other] { $files } Dateien zu ihren Büchern hinzugefügt.
}
health-rules-added-books-and-files = { $books ->
    [one] 1 Buch
   *[other] { $books } Bücher
} hinzugefügt, { $files ->
    [one] 1 Datei zu ihrem Buch
   *[other] { $files } Dateien zu ihren Büchern
} hinzugefügt.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = Wird gelesen · { $percent } %
health-rules-duplicates-first = Diese Bücher scheinen dasselbe Buch zu sein. Lege sie zu einem Buch zusammen oder markiere, dass sie keine Duplikate sind. Die ersten { $shown } von { $total } Gruppen werden angezeigt.
# The line of the findings of a check. The sentences after the first follow a space.
health-rules-books-no-value = { $count ->
    [one] 1 Buch hat keinen Wert in einem Feld, das zählt.
   *[other] { $shown } Bücher haben keinen Wert in einem Feld, das zählt.
}
health-rules-findings = { $count ->
    [one] 1 Befund.
   *[other] { $shown } Befunde.
}
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = { $shown } ignoriert.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = { $shown } ignorierte anzeigen
health-rules-no-taller-covers = { $count ->
    [one] 1 Buch hat kein höheres Cover.
   *[other] { $shown } Bücher haben kein höheres Cover.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = Die ersten { $shown } werden angezeigt.
health-rules-save-changes = { $count ->
    [one] 1 Änderung speichern
   *[other] { $count } Änderungen speichern
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = { $count } Kopien zusammenlegen
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Wähle das Buch, das du behältst. Es erhält die Dateien und die Lesedaten { $others ->
    [one] des anderen Buchs, und das andere Buch wird entfernt
   *[other] der anderen Bücher, und die anderen Bücher werden entfernt
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
health-rules-reads-count = { $count ->
    [one] 1 Lesedurchgang
   *[other] { $count } Lesedurchgänge
}
health-rules-highlights-count = { $count ->
    [one] 1 Markierung oder Notiz
   *[other] { $count } Markierungen und Notizen
}
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · hinzugefügt am { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] 1 Buch sieht wie ein Buch aus, das du hast
   *[other] { $count } Bücher sehen wie Bücher aus, die du hast
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] 1 anderes Buch wurde hinzugefügt. { $each }
   *[other] { $count } andere Bücher wurden hinzugefügt. { $each }
}
health-rules-review-summary = { $adds } zum Hinzufügen · { $skips } zum Überspringen
health-rules-add-files = { $count ->
    [one] 1 Datei hinzufügen
   *[other] { $count } Dateien hinzufügen
}
health-rules-match-format = · { $format } · sieht wie ein Buch aus, das du hast:
health-rules-match-authors = von { $authors }
health-rules-match-line = { $formats } · hinzugefügt am { $date }
health-rules-add-note = Dieses Buch hat bereits das Format { $format }, daher kann diese Datei nicht zu ihm hinzugefügt werden.

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Fehlende Details werden abgerufen · { $done } von { $count ->
    [one] 1 Buch
   *[other] { $total } Büchern
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
health-fetch-found = { $fields ->
    [one] 1 fehlendes Detail
   *[other] { $fields_shown } fehlende Details
} für { $books } von { $looked ->
    [one] 1 Buch
   *[other] { $looked_shown } Büchern
} gefunden
health-fetch-kept-not-found = Keine Quelle kennt { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
}.
health-fetch-kept-no-values = Keine Quelle hat die fehlenden Felder von { $count ->
    [one] 1 Buch
   *[other] { $shown } Büchern
}.
health-fetch-kept-failed = Die Quellen haben für { $count ->
    [one] 1 Buch
   *[other] { $shown } Bücher
} nicht geantwortet.
health-fetch-none = { $count ->
    [one] Keine Quelle hat die fehlenden Details dieses Buchs.
   *[other] Keine Quelle hat die fehlenden Details dieser { $shown } Bücher.
}
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
health-fetch-none-failed = { $count ->
    [one] Die Quellen haben für dieses Buch nicht geantwortet.
   *[other] Die Quellen haben für diese { $shown } Bücher nicht geantwortet.
}
health-fetch-review-subtitle = { $fields ->
    [one] 1 fehlendes Detail
   *[other] { $fields_shown } fehlende Details
} für { $books ->
    [one] 1 Buch
   *[other] { $books_shown } Bücher
} · nur die Felder, in denen die Bücher keinen Wert haben. Nichts ändert sich, bis du speicherst.
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
health-fetch-small-cover = Niedriger als { $height } Pixel: „Aufräumen“ führt es unter „Kleines Cover“ auf.
health-fetch-ticked = { $ticked } von { $count ->
    [one] 1 Detail
   *[other] { $all } Details
} abgehakt
health-fetch-save-count = { $count ->
    [one] 1 Detail speichern
   *[other] { $shown } Details speichern
}
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] 1 Detail gespeichert.
   *[other] { $shown } Details gespeichert.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } 1 Feld hat seit dem Abruf einen Wert erhalten und behält ihn.
   *[other] { $saved } { $shown } Felder haben seit dem Abruf einen Wert erhalten und behalten ihn.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = Dateien der Bibliothek werden gelesen: { $left } übrig.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] 1 Datei ist noch nicht gelesen. Die Prüfungen lassen sie aus, bis dieser Bereich auf { $name } geöffnet wird.
   *[other] { $shown } Dateien sind noch nicht gelesen. Die Prüfungen lassen sie aus, bis dieser Bereich auf { $name } geöffnet wird.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] 1 Datei ist noch nicht gelesen. Die Prüfungen lassen sie aus.
   *[other] { $shown } Dateien sind noch nicht gelesen. Die Prüfungen lassen sie aus.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = Von „{ $title }“
