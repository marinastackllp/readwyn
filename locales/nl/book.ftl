## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = Te lezen
book-status-next-up = Hierna
book-status-reading = Aan het lezen
book-status-read = Gelezen
book-status-did-not-finish = Afgehaakt
# The first button of the book page.
book-action-read = Lees
book-action-continue = Lees verder
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Lees opnieuw
book-action-read-privately = Lees privé
book-action-open = Open
# The kinds of book in the filter of the library.
book-kind-ebooks = E-⁠books
book-kind-comics = Strips

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Toegankelijkheid
# The line at the top of the tab.
book-accessibility-lead = Wat de uitgever van dit boekbestand over de toegankelijkheid ervan vermeldt.
# The tab while the metadata loads.
book-accessibility-loading = Laden…
# A group or a statement without metadata.
book-accessibility-no-information = Er is geen informatie beschikbaar

## The titles of the groups.

book-accessibility-ways-of-reading = Manieren van lezen
book-accessibility-conformance = Conformiteit
book-accessibility-navigation = Navigatie
book-accessibility-rich-content = Rijke inhoud
book-accessibility-hazards = Risico’s
book-accessibility-summary = Samenvatting van de toegankelijkheid
book-accessibility-legal = Juridische overwegingen
book-accessibility-additional = Aanvullende informatie over toegankelijkheid
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Gedetailleerde informatie over conformiteit

## Ways of reading.

book-accessibility-visual-modifiable = Weergave kan worden aangepast
book-accessibility-visual-unmodifiable = Weergave kan niet worden aangepast
book-accessibility-visual-unknown = Er is geen informatie beschikbaar over het aanpassen van de weergave
book-accessibility-nonvisual-readable = Leesbaar met voorlezen of dynamisch braille
book-accessibility-nonvisual-not-fully = Niet volledig leesbaar met voorlezen of dynamisch braille
book-accessibility-nonvisual-none = Niet leesbaar met voorlezen of dynamisch braille
book-accessibility-nonvisual-unknown = Er is geen informatie beschikbaar over niet-visueel lezen
book-accessibility-alt-text = Bevat alternatieve tekst
book-accessibility-audio-synchronized = Vooraf opgenomen audio, gesynchroniseerd met de tekst
book-accessibility-audio-only = Alleen vooraf opgenomen audio
book-accessibility-audio-clips = Vooraf opgenomen audiofragmenten

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = Deze publicatie voldoet aan minimale toegankelijkheidsnormen
book-accessibility-conformance-aa = Deze publicatie voldoet aan algemeen aanvaarde toegankelijkheidsnormen
book-accessibility-conformance-aaa = Deze publicatie overtreft algemeen aanvaarde toegankelijkheidsnormen
book-accessibility-conformance-unknown = Of deze publicatie voldoet aan aanvaarde normen voor toegankelijkheid, kan niet worden vastgesteld
book-accessibility-certifier = De publicatie is gecertificeerd door { $certifier }
book-accessibility-credential = De accreditatie van de certificeerder is { $credential }
book-accessibility-claim = Deze publicatie claimt te voldoen aan EPUB Accessibility { $epub } WCAG { $wcag } niveau { $level }
book-accessibility-certified-on = De publicatie is gecertificeerd op { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = Raadpleeg het rapport van de certificeerder voor meer informatie

## Navigation.

book-accessibility-toc = Inhoudsopgave
book-accessibility-index = Index
book-accessibility-headings = Koppen
book-accessibility-page-navigation = Paginanavigatie

## Rich content.

book-accessibility-math-mathml = Wiskunde als MathML
book-accessibility-math-latex = Wiskunde als LaTeX
book-accessibility-math-described = Tekstbeschrijvingen van wiskunde zijn aanwezig
book-accessibility-chemistry-mathml = Scheikundige formules in MathML
book-accessibility-chemistry-latex = Scheikundige formules in LaTeX
book-accessibility-extended-descriptions = Informatierijke afbeeldingen hebben uitgebreide beschrijvingen
book-accessibility-closed-captions = Video’s hebben ondertiteling die je kunt uitschakelen
book-accessibility-open-captions = Video’s hebben vaste ondertiteling
book-accessibility-transcript = Transcriptie(s) aanwezig

## Hazards.

book-accessibility-hazards-none = Geen risico’s
book-accessibility-hazards-unknown = Of er risico’s zijn, is onbekend
book-accessibility-flashing = Knipperende inhoud
book-accessibility-motion = Bewegingssimulatie
book-accessibility-sound = Geluiden
book-accessibility-flashing-unknown = Risico’s van knipperende inhoud onbekend
book-accessibility-motion-unknown = Risico’s van bewegingssimulatie onbekend
book-accessibility-sound-unknown = Risico’s van geluid onbekend
book-accessibility-flashing-none = Geen risico’s van knipperende inhoud
book-accessibility-motion-none = Geen risico’s van bewegingssimulatie
book-accessibility-sound-none = Geen risico’s van geluid

## Legal considerations.

book-accessibility-exemption = Claimt in sommige rechtsgebieden een uitzondering op de toegankelijkheidseisen

## Additional accessibility information.

book-accessibility-page-breaks = Pagina-einden aanwezig
book-accessibility-aria = ARIA-rollen aanwezig
book-accessibility-audio-descriptions = Audiodescripties
book-accessibility-braille = Braille
book-accessibility-full-ruby = Volledige ruby-annotaties
book-accessibility-high-contrast-audio = Hoog contrast tussen audio op de voorgrond en op de achtergrond
book-accessibility-high-contrast-display = Hoog contrast tussen tekst op de voorgrond en de achtergrond
book-accessibility-large-print = Grote letters
book-accessibility-some-ruby = Enkele ruby-annotaties
book-accessibility-sign-language = Gebarentaal
book-accessibility-tactile-graphics = Tactiele afbeeldingen aanwezig
book-accessibility-tactile-objects = Tactiele 3D-objecten
book-accessibility-tts-hinting = Aanwijzingen voor tekst-naar-spraak aanwezig

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } en { $last }
# The status while the app loads.
book-loading = Laden…
# The back button.
book-back-library = Bibliotheek
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Terug naar de bibliotheek
book-back-stats-spoken = Terug naar Statistieken
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = Het boekoverzicht van { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, status { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = Lees { $title }
book-action-continue-spoken = Lees verder in { $title }
book-action-read-privately-spoken = Lees { $title } privé
book-action-open-spoken = Open { $title }
book-action-read-again-spoken = Lees { $title } opnieuw
# What an author of the page does, for a screen reader.
book-author-description = Toont de boeken van deze auteur in de bibliotheek
book-more-actions = Meer acties
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = Meer acties voor { $title }
book-edit-details = Wijzig gegevens
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Wijzigt de titel, de auteurs, de serie, de omslag en de andere gegevens, met de stem die het boek voorleest.
book-cancel = Annuleer
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = de bibliotheek

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Onbekende auteur
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = gelezen
book-stat-of = van { $pages }
book-stat-time-read = leestijd
book-stat-left = nog te gaan
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = ongeveer { $hours } u
book-about-minutes = ongeveer { $minutes } min
# The place of a comic: "p. 12".
book-comic-page = p. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } van { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Pagina’s van een gedrukt boek, geschat
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = gelezen als EPUB 3
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Status: { $status }
book-set-status = Stel status in
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Stel status in, Geen status
# What a screen reader hears once the book has no status any more.
book-said-no-status = Geen status
book-status-heading = Status
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Vandaag uitgelezen, { $date } · voortgang naar 100%
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Zet het boek op Gelezen, vandaag uitgelezen, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Begint een nieuwe leesbeurt · voortgang naar 0%
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = Voor een boek dat je ooit wilt lezen.
book-status-next-up-spoken = Voor een boek dat je hierna leest.
book-status-reading-spoken = Voor een boek dat je nu aan het lezen bent.
book-status-read-spoken = Voor een boek dat je hebt uitgelezen.
book-status-did-not-finish-spoken = Voor een boek waarmee je bent gestopt en dat je niet wilt uitlezen.
book-no-status = Geen status
book-no-status-line = Het boek verdwijnt uit elk statustabblad. De voortgang blijft.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Uitgelezen op { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Begint een nieuwe leesbeurt. Je eerdere leesbeurt, uitgelezen op { $date }, blijft staan.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Nieuwe leesbeurt van { $title } begonnen. Je eerdere leesbeurt, uitgelezen op { $date }, blijft in de leesgeschiedenis.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = De beoordeling van { $title } is niet bewaard. { $reason }
book-status-not-saved = De status van { $title } is niet bewaard. { $reason }
book-shelf-on-not-saved = { $title } is niet toegevoegd aan de plank ‘{ $shelf }’. { $reason }
book-shelf-off-not-saved = { $title } is niet weggehaald van de plank ‘{ $shelf }’. { $reason }
book-progress-not-saved = De voortgang van { $title } is niet bewaard. { $reason }
# The words under the stars.
book-your-rating-small = je beoordeling
book-your-rating = Je beoordeling
# The name of the stars for a screen reader.
book-your-rating-spoken = Je beoordeling
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = Je beoordeling: { $rating }
book-well-rating-description = Opent het tabblad Recensie, waar je met de pijltoetsen de beoordeling instelt
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Opent het tabblad Gegevens, waar je de voortgang instelt
book-clear-rating = Wis beoordeling
book-not-rated = Niet beoordeeld
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ van 5
book-rating-quarter = { $stars }¼ van 5
book-rating-three-quarters = { $stars }¾ van 5
book-rating-whole = { $stars } van 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = Ook de beoordeling van je leesbeurt, uitgelezen op { $date }.
# The same line for a finished read without a date.
book-rating-of-last-read = Ook de beoordeling van je laatste leesbeurt.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = De leesbeurt die je als volgende uitleest, krijgt ook deze beoordeling.

### The "More actions" menu.

book-read-privately = Lees privé
book-available-offline = Offline beschikbaar
book-offline-kept = { $system ->
    [mac] Bewaard op deze Mac
   *[other] Bewaard op deze computer
}
book-offline-kept-size = { $system ->
    [mac] Bewaard op deze Mac · { $size }
   *[other] Bewaard op deze computer · { $size }
}
book-offline-keeps = { $system ->
    [mac] Bewaart een kopie op deze Mac
   *[other] Bewaart een kopie op deze computer
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Het boek wordt op deze Mac bewaard
   *[other] Het boek wordt op deze computer bewaard
}
book-edit-details-menu = Wijzig gegevens…
book-fetch-metadata = Haal gegevens op
book-fetch-again = Haal opnieuw op
book-fetch-metadata-line = Van Open Library en Google Books
# The status while the app fetches.
book-fetching-metadata = Gegevens worden opgehaald
book-metadata-up-to-date = De gegevens zijn al bijgewerkt ({ $sources }).
book-metadata-updated = Bijgewerkt: { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = titel
book-field-authors = auteurs
book-field-series = serie
book-field-publisher = uitgever
book-field-published = publicatiedatum
book-field-language = taal
book-field-voice = stem
book-field-section = sectie
book-field-pages = pagina’s
book-field-page-count = aantal pagina’s
book-field-genres = genres
book-field-tags = tags
book-field-description = beschrijving
book-field-cover = omslag
# An identifier of the book: "isbn identifier".
book-field-identifier = identificatiecode { $scheme }
book-count-words = Tel woorden
# The status while the app counts.
book-counting-words = Woorden worden geteld
book-words-counted-toast = { $words } woorden, ongeveer { $pages } pagina’s.
book-split = Splits in boeken…
book-split-line = Een nieuw boek voor elk deel
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Voeg samen met andere boeken…
book-send = Stuur naar apparaat
book-send-again = Stuur opnieuw naar apparaat
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. Het boek gaat als KEPUB, het formaat van Kobo. Je wijzigt dat in ‘Opties voor dit apparaat’ op de pagina Synchronisatie.
book-send-as-epub = { $device }. Het boek gaat als EPUB. Je wijzigt dat in ‘Opties voor dit apparaat’ op de pagina Synchronisatie.
book-send-as-either = { $device }. Het boek gaat als KEPUB of EPUB, zoals ‘Opties voor dit apparaat’ op de pagina Synchronisatie het instelt.
# The status while the app copies.
book-copying-to-device = Kopiëren naar het apparaat
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = Niet gekopieerd: { $reason }. Het apparaat is niet gewijzigd.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = Niet gekopieerd: { $reason } Het apparaat is niet gewijzigd.
book-send-already = Het boek staat al op het apparaat.
book-send-copied = Gekopieerd naar het apparaat. Werp het apparaat uit, dan voegt het het boek toe.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Stuur voortgang naar { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · laatst verstuurd: { $last }% op { $date }
book-send-progress-never = { $percent }% · nooit verstuurd
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Synchroniseer eerst de status met { $service }
# The status while the app sends the progress.
book-sending-progress = De voortgang wordt verstuurd
book-progress-sent = { $percent }% verstuurd naar { $service }.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Toon in Finder
    [windows] Toon in Verkenner
   *[other] Toon in map
}
book-open-in = Open in { $app }
book-open-in-default = Open in de standaardapp
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = De standaardapp voor { $format }-bestanden
book-default-app = De standaardapp voor boekbestanden
book-remove-menu = Haal weg uit bibliotheek…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Luister
book-menu-set-progress = Stel voortgang in…
book-menu-highlights = Markeringen
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Deel recensie…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = Je beoordeling: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } gelezen · op het tabblad Gegevens
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] Nog geen · op het tabblad Markeringen
    [one] 1 markering · op het tabblad Markeringen
   *[other] { $count } markeringen · op het tabblad Markeringen
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · blijft in de bibliotheek
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = Met de pijltoets rechts open je de keuzes. Met de pijltoets links of de Esc-toets ga je terug.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Status van { $title }
book-menu-shelves-spoken = Planken van { $title }
book-menu-rating-spoken = Je beoordeling van { $title }
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = Je beoordeling
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] 1 ster
   *[other] { $count } sterren
}
book-menu-clear-rating = Wis beoordeling

### The alert of "Remove from library…".

book-remove-title = ‘{ $title }’ weghalen uit { $library }?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = De bestanden
book-remove-highlights = { $count ->
    [one] 1 markering
   *[other] { $count } markeringen
}
book-remove-review = je recensie
book-remove-go-too = { $items } gaan ook weg.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = De kopie op je { $kind } blijft.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = Na het weghalen biedt de melding een paar seconden ‘Herstel’ aan. Daarna kun je het niet meer terughalen. De gegevens verdwijnen van de schijf wanneer je de ruimte van de bibliotheek vrijmaakt.
book-remove-button = Haal boek weg
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = ‘{ $title }’ weggehaald.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = ‘{ $title }’ van { $device } weghalen?
book-remove-device-text = { $device } verliest de markeringen, notities en leesvoortgang van dit boek die { -brand-name } nog niet heeft. Synchroniseer eerst ‘Apparaat → { -brand-name }’ om ze te behouden. Het boek blijft in je bibliotheek.
book-remove-device-sync-first = Synchroniseer eerst, haal dan weg
book-remove-device-now = Haal weg zonder te synchroniseren
book-send-again-title = ‘{ $title }’ opnieuw naar { $device } sturen?
book-send-again-text = De nieuwe kopie vervangt het boek op { $device }. Het apparaat kan de markeringen, notities en leesvoortgang van dit boek verliezen die { -brand-name } nog niet heeft. Synchroniseer eerst ‘Apparaat → { -brand-name }’ om ze te behouden.
book-send-again-sync-first = Synchroniseer eerst, stuur dan
book-send-again-now = Stuur zonder te synchroniseren
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Synchroniseren vanaf het apparaat
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = De synchronisatie ‘Apparaat → { -brand-name }’ is niet voltooid, dus { $device } is niet gewijzigd. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = Sommige markeringen of notities op het apparaat kunnen niet worden gelezen of zijn te lang om te synchroniseren. Probeer het opnieuw zonder te synchroniseren om zonder die markeringen of notities door te gaan.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = Voortgang naar { $service } sturen?
book-send-progress-text = { -brand-name } stuurt { $percent }% voor ‘{ $title }’. De laatst verstuurde voortgang was { $last }% op { $date }. { $service } plaatst dit in je feed.
book-send-progress-text-first = { -brand-name } stuurt { $percent }% voor ‘{ $title }’. { $service } plaatst dit in je feed.
book-send-progress-button = Stuur { $percent }%

### The Overview tab.

book-shelves = Planken
book-shelves-menu = Planken
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = De planken van dit boek
book-add-to-shelf = Voeg toe aan plank
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Toont de boeken van deze plank in de bibliotheek
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = Meer
book-description-less = Minder
book-shelf-add = Voeg toe
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = Na de planken: Nieuwe plank, een veld voor de naam van een nieuwe plank en daarna Voeg toe. Met de pijltoets omlaag na de laatste plank ga je naar het veld.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Toegevoegd aan de plank ‘{ $shelf }’
book-said-shelf-off = Weggehaald van de plank ‘{ $shelf }’
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Voortgang: { $percent }%
book-reading-history = Leesgeschiedenis
book-read-since = Sinds { $date }
book-read-in-progress = Nu aan het lezen
book-read-finished = Uitgelezen
book-read-abandoned = Afgehaakt
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = Nieuwe leesbeurt
book-words = { $count ->
    [one] 1 woord
   *[other] { $shown } woorden
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Onderdelen van het boek
book-tab-overview = Overzicht
book-tab-highlights = Markeringen
book-tab-review = Recensie
book-tab-details = Gegevens

### The Highlights tab.

book-highlights-loading = Laden…
book-no-highlights = Nog geen markeringen. Markeer in de leesweergave of synchroniseer een apparaat.
book-copy-all = Kopieer alles
book-open-in-notebook = Open in Notitieboek
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Met de Return-toets ga je naar de acties ervan.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = Niet gevonden in deze kopie
# The label of such a highlight: "From Kobo".
book-unplaced-from = Van { $source }
book-editing-note = Notitie wijzigen
# The label above a highlight while the text around it shows.
book-in-context = In context
book-copy = Kopieer
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Gekopieerd.
book-hide-context = Verberg context
book-show-context = Toon context
book-show-in-book = Toon in boek
book-edit-note = Wijzig notitie
book-add-note = Voeg notitie toe
book-note-placeholder = Schrijf notitie.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } bewaart · { $new_line } voor een nieuwe regel · een lege notitie wordt weggehaald
book-save-note = Bewaar notitie
# The status while the app saves the note.
book-saving-note = De notitie wordt bewaard
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Notitie bewaard.
book-note-removed = Notitie weggehaald.
book-delete-highlight = Verwijder markering
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Verwijder markering en bijbehorende notitie
# The status while the app deletes the highlight.
book-deleting-highlight = De markering wordt verwijderd
book-highlight-deleted = Markering verwijderd.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Markering en bijbehorende notitie verwijderd.
book-undo = Herstel
# The status while the app restores the highlight.
book-restoring-highlight = De markering wordt teruggezet

### The Review tab.

book-your-review = Je recensie
book-spoilers = Bevat spoilers
book-review-saving = Bewaren…
book-review-saved = Bewaard terwijl je typt

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Deel recensie…
# The head of the sheet.
book-share-title = Deel je recensie
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Vorm van de afbeelding
book-share-portrait = Staand
book-share-wide = Breed
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Afbeelding van je recensie van { $title }
book-share-copy = Kopieer afbeelding
book-share-save = Bewaar als afbeelding…
book-share-close = Sluit
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Afbeelding gekopieerd.
book-share-saved = Afbeelding bewaard.
book-share-not-copied = De afbeelding is niet gekopieerd. Probeer het opnieuw.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = De afbeelding is niet bewaard. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Recensie
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Bevat spoilers
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Uitgelezen op { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – recensie.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Boekrecensie.png
book-sync-now = Synchroniseer nu
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Gaat naar { $name } bij de volgende synchronisatie { -brand-name } ⇄ { $name }.
book-review-sync-shows = De synchronisatie toont beide voordat er iets verandert.
book-review-updated = De recensie op { $name } is voor het laatst bijgewerkt op { $date }. De synchronisatie toont beide voordat er iets verandert.

### The Details tab.

book-your-reading = Je leesvoortgang
book-row-progress = Voortgang
# The name of the progress field for a screen reader.
book-progress-spoken = Voortgang, in procenten
# The button that sets the progress.
book-set-progress = Stel in
book-progress-note = Verplaatst je leespositie zonder het boek te openen. De leesweergave opent aan het begin van die pagina.
book-progress-note-comic = Verplaatst je leespositie zonder de strip te openen. De leesweergave opent op die pagina.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Je { $device } krijgt de leespositie bij de volgende synchronisatie { -brand-name } → Apparaat.
book-files = Bestanden
book-file-for-reading = Om te lezen
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Origineel
book-file = Bestand
book-file-converted = Geconverteerd
book-file-converted-from = Geconverteerd van { $format }
book-file-on-device = Op het apparaat
book-file-sent = · verstuurd op { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = Op { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Toon in Finder
    [windows] Toon in Verkenner
   *[other] Toon in map
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } bewaart een eigen kopie van elk bestand. Je bestand blijft waar het was.
book-remove-from-device = Haal weg van apparaat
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
book-remove-copy-from-device-spoken = Haal { $title } weg van { $device } ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = Het boek wordt van het apparaat gehaald
book-removed-from-device = Boek weggehaald van { $device }.
book-about-edition = Over deze editie
book-row-publisher = Uitgever
book-row-published = Verschenen
book-row-series = Serie
book-row-language = Taal
book-row-pages = Pagina’s
# The row of the reading direction of a comic.
book-row-reading = Leesrichting
book-row-words = Woorden
book-row-genres = Genres
book-row-tags = Tags
book-row-section = In de 3D-bibliotheek
book-row-details-from = Gegevens van
book-row-in-library = In de bibliotheek
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Niet ingesteld
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = uit de tags: { $genre }
book-count-again = Tel opnieuw
book-section-change = Wijzig…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Wijzig de sectie in de 3D-bibliotheek…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = Van links naar rechts
book-right-to-left = Van rechts naar links
book-from-comicinfo = uit ComicInfo.xml
# The notes of the values.
book-voice = stem: { $voice }
book-voice-chosen = stem: { $voice }, door jou gekozen
# "source" is a text of edit-voice-from-*.
book-voice-from = stem: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = uit het archief
book-pages-from-word-count = uit het aantal woorden
book-words-counted = geteld op { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automatisch
book-identifiers = Identificatiecodes en bronnen
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Open op { $site }
book-identifier-copy = Kopieer
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = Kopieer { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = opgehaald op { $date }
book-metadata-sources = Metadatabronnen
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Nog niet opgehaald
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Sinds { $date }
book-origin-added = toegevoegd
book-origin-calibre = geïmporteerd uit calibre, boek { $book }
