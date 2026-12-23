## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = Zu lesen
book-status-next-up = Als Nächstes
book-status-reading = Wird gelesen
book-status-read = Gelesen
book-status-did-not-finish = Abgebrochen
# The first button of the book page.
book-action-read = Lesen
book-action-continue = Weiterlesen
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Erneut lesen
book-action-read-privately = Privat lesen
book-action-open = Öffnen
# The kinds of book in the filter of the library.
book-kind-ebooks = E-⁠Books
book-kind-comics = Comics

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Barrierefreiheit
# The line at the top of the tab.
book-accessibility-lead = Was der Verlag dieser Buchdatei über ihre Barrierefreiheit angibt.
# The tab while the metadata loads.
book-accessibility-loading = Wird geladen …
# A group or a statement without metadata.
book-accessibility-no-information = Keine Informationen verfügbar

## The titles of the groups.

book-accessibility-ways-of-reading = Lesemöglichkeiten
book-accessibility-conformance = Konformität
book-accessibility-navigation = Navigation
book-accessibility-rich-content = Komplexe Inhalte
book-accessibility-hazards = Risiken
book-accessibility-summary = Zusammenfassung zur Barrierefreiheit
book-accessibility-legal = Rechtliche Hinweise
book-accessibility-additional = Weitere Informationen zur Barrierefreiheit
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Detaillierte Informationen zur Konformität

## Ways of reading.

book-accessibility-visual-modifiable = Darstellung kann angepasst werden
book-accessibility-visual-unmodifiable = Darstellung kann nicht angepasst werden
book-accessibility-visual-unknown = Keine Informationen zur Anpassbarkeit der Darstellung verfügbar
book-accessibility-nonvisual-readable = Lesbar mit Vorlesefunktion oder dynamischer Braille-Ausgabe
book-accessibility-nonvisual-not-fully = Nicht vollständig lesbar mit Vorlesefunktion oder dynamischer Braille-Ausgabe
book-accessibility-nonvisual-none = Nicht lesbar mit Vorlesefunktion oder dynamischer Braille-Ausgabe
book-accessibility-nonvisual-unknown = Keine Informationen zum nichtvisuellen Lesen verfügbar
book-accessibility-alt-text = Enthält Alternativtexte
book-accessibility-audio-synchronized = Aufgezeichnetes Audio, synchron zum Text
book-accessibility-audio-only = Nur aufgezeichnetes Audio
book-accessibility-audio-clips = Aufgezeichnete Audioclips

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = Diese Publikation erfüllt die Mindeststandards für Barrierefreiheit
book-accessibility-conformance-aa = Diese Publikation erfüllt anerkannte Standards für Barrierefreiheit
book-accessibility-conformance-aaa = Diese Publikation übertrifft anerkannte Standards für Barrierefreiheit
book-accessibility-conformance-unknown = Ob diese Publikation anerkannte Standards für Barrierefreiheit erfüllt, kann nicht bestimmt werden
book-accessibility-certifier = Die Publikation wurde von { $certifier } zertifiziert
book-accessibility-credential = Der Nachweis der Zertifizierungsstelle ist { $credential }
book-accessibility-claim = Diese Publikation gibt an, EPUB Accessibility { $epub } WCAG { $wcag } Stufe { $level } zu erfüllen
book-accessibility-certified-on = Die Publikation wurde am { $date } zertifiziert
# A link that opens the report of the certifier in the browser.
book-accessibility-report = Weitere Informationen im Bericht der Zertifizierungsstelle

## Navigation.

book-accessibility-toc = Inhaltsverzeichnis
book-accessibility-index = Stichwortverzeichnis
book-accessibility-headings = Überschriften
book-accessibility-page-navigation = Seitennavigation

## Rich content.

book-accessibility-math-mathml = Mathematik als MathML
book-accessibility-math-latex = Mathematik als LaTeX
book-accessibility-math-described = Textbeschreibungen mathematischer Inhalte sind vorhanden
book-accessibility-chemistry-mathml = Chemische Formeln in MathML
book-accessibility-chemistry-latex = Chemische Formeln in LaTeX
book-accessibility-extended-descriptions = Informationsreiche Bilder haben ausführliche Beschreibungen
book-accessibility-closed-captions = Videos haben ausblendbare Untertitel
book-accessibility-open-captions = Videos haben fest eingeblendete Untertitel
book-accessibility-transcript = Transkript(e) vorhanden

## Hazards.

book-accessibility-hazards-none = Keine Risiken
book-accessibility-hazards-unknown = Ob Risiken vorhanden sind, ist nicht bekannt
book-accessibility-flashing = Blinkende Inhalte
book-accessibility-motion = Bewegungssimulation
book-accessibility-sound = Geräusche
book-accessibility-flashing-unknown = Risiken durch Blinken nicht bekannt
book-accessibility-motion-unknown = Risiken durch Bewegungssimulation nicht bekannt
book-accessibility-sound-unknown = Risiken durch Geräusche nicht bekannt
book-accessibility-flashing-none = Keine Risiken durch Blinken
book-accessibility-motion-none = Keine Risiken durch Bewegungssimulation
book-accessibility-sound-none = Keine Risiken durch Geräusche

## Legal considerations.

book-accessibility-exemption = Beansprucht in einigen Rechtsräumen eine Ausnahme von den Anforderungen an die Barrierefreiheit

## Additional accessibility information.

book-accessibility-page-breaks = Seitenumbrüche enthalten
book-accessibility-aria = ARIA-Rollen enthalten
book-accessibility-audio-descriptions = Audiodeskriptionen
book-accessibility-braille = Braille
book-accessibility-full-ruby = Vollständige Ruby-Annotationen
book-accessibility-high-contrast-audio = Hoher Kontrast zwischen Vordergrund- und Hintergrundaudio
book-accessibility-high-contrast-display = Hoher Kontrast zwischen Vordergrundtext und Hintergrund
book-accessibility-large-print = Großdruck
book-accessibility-some-ruby = Teilweise Ruby-Annotationen
book-accessibility-sign-language = Gebärdensprache
book-accessibility-tactile-graphics = Taktile Grafiken enthalten
book-accessibility-tactile-objects = Taktile 3D-Objekte
book-accessibility-tts-hinting = Aussprachehinweise für die Sprachsynthese vorhanden

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } und { $last }
# The status while the app loads.
book-loading = Wird geladen …
# The back button.
book-back-library = Bibliothek
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Zurück zur Bibliothek
book-back-stats-spoken = Zurück zur Statistik
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = Buchansicht: { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, Status { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = { $title } lesen
book-action-continue-spoken = { $title } weiterlesen
book-action-read-privately-spoken = { $title } privat lesen
book-action-open-spoken = { $title } öffnen
book-action-read-again-spoken = { $title } erneut lesen
# What an author of the page does, for a screen reader.
book-author-description = Zeigt die Bücher dieses Autors in der Bibliothek
book-more-actions = Weitere Aktionen
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = Weitere Aktionen für { $title }
book-edit-details = Details bearbeiten
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Bearbeitet den Titel, die Autoren, die Reihe, das Cover und die anderen Details, mit der Stimme, die das Buch vorliest.
book-cancel = Abbrechen
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = der Bibliothek

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Unbekannter Autor
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = gelesen
book-stat-of = von { $pages }
book-stat-time-read = Lesezeit
book-stat-left = übrig
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = etwa { $hours } Std.
book-about-minutes = etwa { $minutes } Min.
# The place of a comic: "p. 12".
book-comic-page = S. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } von { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Seiten eines gedruckten Buchs, geschätzt
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = als EPUB 3 gelesen
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Status: { $status }
book-set-status = Status festlegen
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Status festlegen, Kein Status
# What a screen reader hears once the book has no status any more.
book-said-no-status = Kein Status
book-status-heading = Status
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Heute ausgelesen, { $date } · Fortschritt auf 100 %
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Setzt das Buch auf „Gelesen“, heute ausgelesen, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Startet einen neuen Lesedurchgang · Fortschritt auf 0 %
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = Für ein Buch, das du irgendwann lesen willst.
book-status-next-up-spoken = Für ein Buch, das du als Nächstes liest.
book-status-reading-spoken = Für ein Buch, das du gerade liest.
book-status-read-spoken = Für ein Buch, das du ausgelesen hast.
book-status-did-not-finish-spoken = Für ein Buch, das du abgebrochen hast und nicht auslesen willst.
book-no-status = Kein Status
book-no-status-line = Das Buch verschwindet aus allen Status-Tabs. Der Fortschritt bleibt.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Ausgelesen am { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Startet einen neuen Lesedurchgang. Dein Abschluss vom { $date } bleibt erhalten.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Neuer Lesedurchgang von { $title } gestartet. Dein Abschluss vom { $date } bleibt im „Leseverlauf“.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = Die Bewertung von { $title } wurde nicht gespeichert. { $reason }
book-status-not-saved = Der Status von { $title } wurde nicht gespeichert. { $reason }
book-shelf-on-not-saved = { $title } wurde nicht zu { $shelf } hinzugefügt. { $reason }
book-shelf-off-not-saved = { $title } wurde nicht aus { $shelf } entfernt. { $reason }
book-progress-not-saved = Der Fortschritt von { $title } wurde nicht gespeichert. { $reason }
# The words under the stars.
book-your-rating-small = deine Bewertung
book-your-rating = Deine Bewertung
# The name of the stars for a screen reader.
book-your-rating-spoken = Deine Bewertung
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = Deine Bewertung: { $rating }
book-well-rating-description = Öffnet den Tab „Rezension“, in dem die Pfeiltasten die Bewertung festlegen
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Öffnet den Tab „Details“, in dem du den Fortschritt festlegst
book-clear-rating = Bewertung zurücksetzen
book-not-rated = Nicht bewertet
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ von 5
book-rating-quarter = { $stars }¼ von 5
book-rating-three-quarters = { $stars }¾ von 5
book-rating-whole = { $stars } von 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = Auch die Bewertung deines am { $date } abgeschlossenen Lesedurchgangs.
# The same line for a finished read without a date.
book-rating-of-last-read = Auch die Bewertung deines letzten Lesedurchgangs.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = Der Lesedurchgang, den du als Nächstes abschließt, erhält ebenfalls diese Bewertung.

### The "More actions" menu.

book-read-privately = Privat lesen
book-available-offline = Offline verfügbar
book-offline-kept = { $system ->
    [mac] Auf diesem Mac gespeichert
   *[other] Auf diesem Computer gespeichert
}
book-offline-kept-size = { $system ->
    [mac] Auf diesem Mac gespeichert · { $size }
   *[other] Auf diesem Computer gespeichert · { $size }
}
book-offline-keeps = { $system ->
    [mac] Speichert eine Kopie auf diesem Mac
   *[other] Speichert eine Kopie auf diesem Computer
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Buch wird auf diesem Mac gespeichert
   *[other] Buch wird auf diesem Computer gespeichert
}
book-edit-details-menu = Details bearbeiten …
book-fetch-metadata = Details abrufen
book-fetch-again = Erneut abrufen
book-fetch-metadata-line = Von Open Library und Google Books
# The status while the app fetches.
book-fetching-metadata = Details werden abgerufen
book-metadata-up-to-date = Die Details sind aktuell ({ $sources }).
book-metadata-updated = Aktualisiert: { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = Titel
book-field-authors = Autoren
book-field-series = Reihe
book-field-publisher = Verlag
book-field-published = Erscheinungsdatum
book-field-language = Sprache
book-field-voice = Stimme
book-field-section = Abschnitt
book-field-pages = Seiten
book-field-page-count = Seitenanzahl
book-field-genres = Genres
book-field-tags = Tags
book-field-description = Beschreibung
book-field-cover = Cover
# An identifier of the book: "isbn identifier".
book-field-identifier = Kennung { $scheme }
book-count-words = Wörter zählen
# The status while the app counts.
book-counting-words = Wörter werden gezählt
book-words-counted-toast = { $words } Wörter, etwa { $pages } Seiten.
book-split = In Bücher aufteilen …
book-split-line = Ein neues Buch für jeden Teil
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Mit anderen Büchern zusammenführen …
book-send = An Gerät senden
book-send-again = Erneut an Gerät senden
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. Das Buch wird als KEPUB gesendet, das Format von Kobo. „Optionen für dieses Gerät“ in der Ansicht „Synchronisierung“ ändert das.
book-send-as-epub = { $device }. Das Buch wird als EPUB gesendet. „Optionen für dieses Gerät“ in der Ansicht „Synchronisierung“ ändert das.
book-send-as-either = { $device }. Das Buch wird als KEPUB oder EPUB gesendet, wie es „Optionen für dieses Gerät“ in der Ansicht „Synchronisierung“ festlegt.
# The status while the app copies.
book-copying-to-device = Wird auf das Gerät kopiert
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = Nicht kopiert: { $reason }. Das Gerät wurde nicht verändert.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = Nicht kopiert: { $reason } Das Gerät wurde nicht verändert.
book-send-already = Das Buch ist bereits auf dem Gerät.
book-send-copied = Auf das Gerät kopiert. Wirf das Gerät aus, damit es das Buch hinzufügt.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Fortschritt an { $service } senden
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent } % · zuletzt gesendet: { $last } % am { $date }
book-send-progress-never = { $percent } % · nie gesendet
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Synchronisiere zuerst den Status mit { $service }
# The status while the app sends the progress.
book-sending-progress = Fortschritt wird gesendet
book-progress-sent = { $percent } % an { $service } gesendet.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Im Finder anzeigen
    [windows] Im Datei-Explorer anzeigen
   *[other] Im Ordner anzeigen
}
book-open-in = In { $app } öffnen
book-open-in-default = In der Standard-App öffnen
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = Die Standard-App für Dateien im Format { $format }
book-default-app = Die Standard-App für Buchdateien
book-remove-menu = Aus der Bibliothek entfernen …
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Anhören
book-menu-set-progress = Fortschritt festlegen …
book-menu-highlights = Markierungen
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Rezension teilen …
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = Deine Bewertung: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } gelesen · im Tab „Details“
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] Noch keine · im Tab „Markierungen“
    [one] 1 Markierung · im Tab „Markierungen“
   *[other] { $count } Markierungen · im Tab „Markierungen“
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · bleibt in der Bibliothek
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = Die Pfeiltaste nach rechts öffnet die Auswahl. Die Pfeiltaste nach links oder Esc führt zurück.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Status von { $title }
book-menu-shelves-spoken = Regale von { $title }
book-menu-rating-spoken = Deine Bewertung von { $title }
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = Deine Bewertung
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] 1 Stern
   *[other] { $count } Sterne
}
book-menu-clear-rating = Bewertung zurücksetzen

### The alert of "Remove from library…".

book-remove-title = „{ $title }“ aus { $library } entfernen?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = Die Dateien
book-remove-highlights = { $count ->
    [one] 1 Markierung
   *[other] { $count } Markierungen
}
book-remove-review = deine Rezension
book-remove-go-too = { $items } werden ebenfalls entfernt.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = Die Kopie auf deinem Gerät ({ $kind }) bleibt erhalten.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = Die Meldung nach dem Entfernen bietet einige Sekunden lang „Widerrufen“ an. Danach kannst du das Buch nicht zurückholen. Seine Daten werden vom Datenträger gelöscht, wenn du den Speicherplatz der Bibliothek freigibst.
book-remove-button = Buch entfernen
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = „{ $title }“ entfernt.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = „{ $title }“ von { $device } entfernen?
book-remove-device-text = { $device } verliert die Markierungen, Notizen und den Lesefortschritt dieses Buchs, die { -brand-name } noch nicht hat. Um sie zu behalten, synchronisiere zuerst Gerät → { -brand-name }. Das Buch bleibt in deiner Bibliothek.
book-remove-device-sync-first = Erst synchronisieren, dann entfernen
book-remove-device-now = Ohne Synchronisierung entfernen
book-send-again-title = „{ $title }“ erneut an { $device } senden?
book-send-again-text = Die neue Kopie ersetzt das Buch auf { $device }. Das Gerät kann die Markierungen, Notizen und den Lesefortschritt dieses Buchs verlieren, die { -brand-name } noch nicht hat. Um sie zu behalten, synchronisiere zuerst Gerät → { -brand-name }.
book-send-again-sync-first = Erst synchronisieren, dann senden
book-send-again-now = Ohne Synchronisierung senden
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Synchronisierung vom Gerät
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = Die Synchronisierung Gerät → { -brand-name } wurde nicht abgeschlossen, daher wurde { $device } nicht verändert. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = Einige Markierungen oder Notizen auf dem Gerät können nicht gelesen werden oder sind zu lang für eine Synchronisierung. Um ohne sie fortzufahren, versuche es erneut ohne Synchronisierung.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = Fortschritt an { $service } senden?
book-send-progress-text = { -brand-name } sendet { $percent } % für „{ $title }“. Am { $date } wurden zuletzt { $last } % gesendet. { $service } veröffentlicht den Fortschritt in deinem Feed.
book-send-progress-text-first = { -brand-name } sendet { $percent } % für „{ $title }“. { $service } veröffentlicht den Fortschritt in deinem Feed.
book-send-progress-button = { $percent } % senden

### The Overview tab.

book-shelves = Regale
book-shelves-menu = Regale
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = Die Regale dieses Buchs
book-add-to-shelf = Zu Regal hinzufügen
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Zeigt die Bücher dieses Regals in der Bibliothek
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = Mehr
book-description-less = Weniger
book-shelf-add = Hinzufügen
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = Nach den Regalen: „Neues Regal“, ein Feld für den Namen eines neuen Regals und dann „Hinzufügen“. Die Pfeiltaste nach unten führt nach dem letzten Regal zum Feld.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Zum Regal „{ $shelf }“ hinzugefügt
book-said-shelf-off = Aus dem Regal „{ $shelf }“ entfernt
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Fortschritt: { $percent } %
book-reading-history = Leseverlauf
book-read-since = Seit { $date }
book-read-in-progress = Wird gerade gelesen
book-read-finished = Ausgelesen
book-read-abandoned = Abgebrochen
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = Neuer Lesedurchgang
book-words = { $count ->
    [one] 1 Wort
   *[other] { $shown } Wörter
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Abschnitte des Buchs
book-tab-overview = Übersicht
book-tab-highlights = Markierungen
book-tab-review = Rezension
book-tab-details = Details

### The Highlights tab.

book-highlights-loading = Wird geladen …
book-no-highlights = Noch keine Markierungen. Markiere Text in der Leseansicht oder synchronisiere ein Gerät.
book-copy-all = Alle kopieren
book-open-in-notebook = Im Notizbuch öffnen
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Die Eingabetaste führt zu ihren Aktionen.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = In dieser Kopie nicht gefunden
# The label of such a highlight: "From Kobo".
book-unplaced-from = Von { $source }
book-editing-note = Notiz wird bearbeitet
# The label above a highlight while the text around it shows.
book-in-context = Im Kontext
book-copy = Kopieren
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Kopiert.
book-hide-context = Kontext ausblenden
book-show-context = Kontext einblenden
book-show-in-book = Im Buch anzeigen
book-edit-note = Notiz bearbeiten
book-add-note = Notiz hinzufügen
book-note-placeholder = Notiz schreiben
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } speichert · { $new_line } für eine neue Zeile · eine leere Notiz wird entfernt
book-save-note = Notiz speichern
# The status while the app saves the note.
book-saving-note = Notiz wird gespeichert
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Notiz gespeichert.
book-note-removed = Notiz entfernt.
book-delete-highlight = Markierung löschen
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Markierung und ihre Notiz löschen
# The status while the app deletes the highlight.
book-deleting-highlight = Markierung wird gelöscht
book-highlight-deleted = Markierung gelöscht.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Markierung und ihre Notiz gelöscht.
book-undo = Widerrufen
# The status while the app restores the highlight.
book-restoring-highlight = Markierung wird wiederhergestellt

### The Review tab.

book-your-review = Deine Rezension
book-spoilers = Enthält Spoiler
book-review-saving = Wird gespeichert …
book-review-saved = Wird beim Tippen gespeichert

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Rezension teilen …
# The head of the sheet.
book-share-title = Deine Rezension teilen
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Format des Bildes
book-share-portrait = Hochformat
book-share-wide = Querformat
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Bild deiner Rezension zu { $title }
book-share-copy = Bild kopieren
book-share-save = Als Bild speichern …
book-share-close = Schließen
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Bild kopiert.
book-share-saved = Bild gespeichert.
book-share-not-copied = Das Bild wurde nicht kopiert. Versuche es erneut.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = Das Bild wurde nicht gespeichert. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Rezension
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Enthält Spoiler
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Ausgelesen am { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – Rezension.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Buchrezension.png
book-sync-now = Jetzt synchronisieren
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Geht bei der nächsten Synchronisierung { -brand-name } ⇄ { $name } an { $name }.
book-review-sync-shows = Die Synchronisierung zeigt beide, bevor sie etwas ändert.
book-review-updated = Die Rezension auf { $name } wurde zuletzt am { $date } aktualisiert. Die Synchronisierung zeigt beide, bevor sie etwas ändert.

### The Details tab.

book-your-reading = Deine Lektüre
book-row-progress = Fortschritt
# The name of the progress field for a screen reader.
book-progress-spoken = Fortschritt in Prozent
# The button that sets the progress.
book-set-progress = Festlegen
book-progress-note = Verschiebt deine Lesestelle, ohne das Buch zu öffnen. Die Leseansicht öffnet sich am Anfang dieser Seite.
book-progress-note-comic = Verschiebt deine Lesestelle, ohne den Comic zu öffnen. Die Leseansicht öffnet sich auf dieser Seite.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Dein Gerät ({ $device }) erhält die Lesestelle bei der nächsten Synchronisierung { -brand-name } → Gerät.
book-files = Dateien
book-file-for-reading = Zum Lesen
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Original
book-file = Datei
book-file-converted = Konvertiert
book-file-converted-from = Konvertiert aus { $format }
book-file-on-device = Auf dem Gerät
book-file-sent = · gesendet am { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = Auf { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Im Finder anzeigen
    [windows] Im Datei-Explorer anzeigen
   *[other] Im Ordner anzeigen
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } speichert eine eigene Kopie jeder Datei. Deine Datei bleibt, wo sie war.
book-remove-from-device = Vom Gerät entfernen
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show }: { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show }: { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = { $title } ({ $format }) von { $device } entfernen
# The status while the app removes the book from the device.
book-removing-from-device = Buch wird vom Gerät entfernt
book-removed-from-device = Buch von { $device } entfernt.
book-about-edition = Über diese Ausgabe
book-row-publisher = Verlag
book-row-published = Erschienen
book-row-series = Reihe
book-row-language = Sprache
book-row-pages = Seiten
# The row of the reading direction of a comic.
book-row-reading = Leserichtung
book-row-words = Wörter
book-row-genres = Genres
book-row-tags = Tags
book-row-section = In der 3D-Bibliothek
book-row-details-from = Details von
book-row-in-library = In der Bibliothek
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Nicht festgelegt
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = aus den Tags: { $genre }
book-count-again = Erneut zählen
book-section-change = Ändern …
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Abschnitt in der 3D-Bibliothek ändern …
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = Von links nach rechts
book-right-to-left = Von rechts nach links
book-from-comicinfo = aus ComicInfo.xml
# The notes of the values.
book-voice = Stimme: { $voice }
book-voice-chosen = Stimme: { $voice }, von dir gewählt
# "source" is a text of edit-voice-from-*.
book-voice-from = Stimme: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = aus dem Archiv
book-pages-from-word-count = aus der Wortanzahl
book-words-counted = gezählt am { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automatisch
book-identifiers = Kennungen und Quellen
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Auf { $site } öffnen
book-identifier-copy = Kopieren
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = { $label } kopieren
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = abgerufen am { $date }
book-metadata-sources = Metadatenquellen
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Noch nicht abgerufen
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Seit { $date }
book-origin-added = hinzugefügt
book-origin-calibre = aus calibre importiert, Buch { $book }
