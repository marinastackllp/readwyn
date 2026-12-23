## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = Da leggere
book-status-next-up = Prossima lettura
book-status-reading = In lettura
book-status-read = Letto
book-status-did-not-finish = Abbandonato
# The first button of the book page.
book-action-read = Leggi
book-action-continue = Continua a leggere
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Rileggi
book-action-read-privately = Leggi in privato
book-action-open = Apri
# The kinds of book in the filter of the library.
book-kind-ebooks = Ebook
book-kind-comics = Fumetti

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Accessibilità
# The line at the top of the tab.
book-accessibility-lead = Ciò che l’editore di questo file dichiara sulla sua accessibilità.
# The tab while the metadata loads.
book-accessibility-loading = Caricamento…
# A group or a statement without metadata.
book-accessibility-no-information = Nessuna informazione disponibile

## The titles of the groups.

book-accessibility-ways-of-reading = Modalità di lettura
book-accessibility-conformance = Conformità
book-accessibility-navigation = Navigazione
book-accessibility-rich-content = Contenuti arricchiti
book-accessibility-hazards = Rischi
book-accessibility-summary = Riepilogo dell’accessibilità
book-accessibility-legal = Considerazioni legali
book-accessibility-additional = Altre informazioni sull’accessibilità
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Informazioni dettagliate sulla conformità

## Ways of reading.

book-accessibility-visual-modifiable = L’aspetto può essere modificato
book-accessibility-visual-unmodifiable = L’aspetto non può essere modificato
book-accessibility-visual-unknown = Nessuna informazione disponibile sulla possibilità di modificare l’aspetto
book-accessibility-nonvisual-readable = Leggibile con la lettura ad alta voce o il braille dinamico
book-accessibility-nonvisual-not-fully = Non completamente leggibile con la lettura ad alta voce o il braille dinamico
book-accessibility-nonvisual-none = Non leggibile con la lettura ad alta voce o il braille dinamico
book-accessibility-nonvisual-unknown = Nessuna informazione disponibile sulla lettura non visiva
book-accessibility-alt-text = Contiene testo alternativo
book-accessibility-audio-synchronized = Audio preregistrato sincronizzato con il testo
book-accessibility-audio-only = Solo audio preregistrato
book-accessibility-audio-clips = Clip audio preregistrate

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = Questa pubblicazione soddisfa gli standard minimi di accessibilità
book-accessibility-conformance-aa = Questa pubblicazione soddisfa gli standard di accessibilità riconosciuti
book-accessibility-conformance-aaa = Questa pubblicazione supera gli standard di accessibilità riconosciuti
book-accessibility-conformance-unknown = Non è possibile determinare la conformità di questa pubblicazione agli standard di accessibilità riconosciuti
book-accessibility-certifier = La pubblicazione è stata certificata da { $certifier }
book-accessibility-credential = La credenziale del certificatore è { $credential }
book-accessibility-claim = Questa pubblicazione dichiara di soddisfare EPUB Accessibility { $epub } WCAG { $wcag } livello { $level }
book-accessibility-certified-on = La pubblicazione è stata certificata il giorno { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = Per maggiori informazioni, consulta il rapporto del certificatore

## Navigation.

book-accessibility-toc = Indice
book-accessibility-index = Indice analitico
book-accessibility-headings = Intestazioni
book-accessibility-page-navigation = Vai alla pagina

## Rich content.

book-accessibility-math-mathml = Formule matematiche in MathML
book-accessibility-math-latex = Formule matematiche in LaTeX
book-accessibility-math-described = Sono fornite descrizioni testuali delle formule matematiche
book-accessibility-chemistry-mathml = Formule chimiche in MathML
book-accessibility-chemistry-latex = Formule chimiche in LaTeX
book-accessibility-extended-descriptions = Le immagini ricche di informazioni hanno descrizioni estese
book-accessibility-closed-captions = I video hanno sottotitoli disattivabili
book-accessibility-open-captions = I video hanno sottotitoli impressi
book-accessibility-transcript = Trascrizioni fornite

## Hazards.

book-accessibility-hazards-none = Nessun rischio
book-accessibility-hazards-unknown = La presenza di rischi non è nota
book-accessibility-flashing = Contenuti lampeggianti
book-accessibility-motion = Simulazione di movimento
book-accessibility-sound = Suoni
book-accessibility-flashing-unknown = Rischi legati a contenuti lampeggianti non noti
book-accessibility-motion-unknown = Rischi legati alla simulazione di movimento non noti
book-accessibility-sound-unknown = Rischi legati ai suoni non noti
book-accessibility-flashing-none = Nessun rischio legato a contenuti lampeggianti
book-accessibility-motion-none = Nessun rischio legato alla simulazione di movimento
book-accessibility-sound-none = Nessun rischio legato ai suoni

## Legal considerations.

book-accessibility-exemption = Dichiara un’esenzione dai requisiti di accessibilità in alcune giurisdizioni

## Additional accessibility information.

book-accessibility-page-breaks = Interruzioni di pagina incluse
book-accessibility-aria = Ruoli ARIA inclusi
book-accessibility-audio-descriptions = Audiodescrizioni
book-accessibility-braille = Braille
book-accessibility-full-ruby = Annotazioni ruby complete
book-accessibility-high-contrast-audio = Contrasto elevato tra l’audio in primo piano e l’audio di sottofondo
book-accessibility-high-contrast-display = Contrasto elevato tra il testo in primo piano e lo sfondo
book-accessibility-large-print = Caratteri grandi
book-accessibility-some-ruby = Alcune annotazioni ruby
book-accessibility-sign-language = Lingua dei segni
book-accessibility-tactile-graphics = Grafica tattile inclusa
book-accessibility-tactile-objects = Oggetti 3D tattili
book-accessibility-tts-hinting = Indicazioni per la sintesi vocale fornite

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } e { $last }
# The status while the app loads.
book-loading = Caricamento…
# The back button.
book-back-library = Biblioteca
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Torna alla biblioteca
book-back-stats-spoken = Torna alle Statistiche
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = Pagina del libro { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, stato { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = Leggi { $title }
book-action-continue-spoken = Continua a leggere { $title }
book-action-read-privately-spoken = Leggi { $title } in privato
book-action-open-spoken = Apri { $title }
book-action-read-again-spoken = Rileggi { $title }
# What an author of the page does, for a screen reader.
book-author-description = Mostra i libri di questo autore nella biblioteca
book-more-actions = Altre azioni
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = Altre azioni per { $title }
book-edit-details = Modifica dettagli
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Modifica il titolo, gli autori, la serie, la copertina e gli altri dettagli, con la voce che legge il libro ad alta voce.
book-cancel = Annulla
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = questa biblioteca

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Autore sconosciuto
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = letto
book-stat-of = di { $pages }
book-stat-time-read = tempo di lettura
book-stat-left = rimanente
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = circa { $hours } h
book-about-minutes = circa { $minutes } min
# The place of a comic: "p. 12".
book-comic-page = p. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } di { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Pagine di un libro stampato, stimate
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = letto come EPUB 3
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Stato: { $status }
book-set-status = Imposta stato
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Imposta stato, Nessuno stato
# What a screen reader hears once the book has no status any more.
book-said-no-status = Nessuno stato
book-status-heading = Stato
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Finito oggi, { $date } · avanzamento al 100%
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Segna il libro come letto, finito oggi, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Inizia una nuova lettura · avanzamento allo 0%
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = Per un libro che vuoi leggere prima o poi.
book-status-next-up-spoken = Per il libro che leggerai subito dopo.
book-status-reading-spoken = Per un libro che stai leggendo ora.
book-status-read-spoken = Per un libro che hai finito.
book-status-did-not-finish-spoken = Per un libro che hai interrotto e non vuoi finire.
book-no-status = Nessuno stato
book-no-status-line = Il libro non compare più in nessuna scheda di stato. L’avanzamento resta.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Finito il giorno { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Inizia una nuova lettura. La lettura finita il giorno { $date } resta.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Hai iniziato una nuova lettura di { $title }. La lettura finita il giorno { $date } resta nella Cronologia di lettura.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = La valutazione di { $title } non è stata salvata. { $reason }
book-status-not-saved = Lo stato di { $title } non è stato salvato. { $reason }
book-shelf-on-not-saved = { $title } non è stato aggiunto a { $shelf }. { $reason }
book-shelf-off-not-saved = { $title } non è stato rimosso da { $shelf }. { $reason }
book-progress-not-saved = L’avanzamento di { $title } non è stato salvato. { $reason }
# The words under the stars.
book-your-rating-small = la tua valutazione
book-your-rating = La tua valutazione
# The name of the stars for a screen reader.
book-your-rating-spoken = La tua valutazione
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = La tua valutazione: { $rating }
book-well-rating-description = Apre la scheda Recensione, dove i tasti freccia impostano la valutazione
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Apre la scheda Dettagli, dove imposti l’avanzamento
book-clear-rating = Cancella valutazione
book-not-rated = Non valutato
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ su 5
book-rating-quarter = { $stars }¼ su 5
book-rating-three-quarters = { $stars }¾ su 5
book-rating-whole = { $stars } su 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = Anche la valutazione della lettura finita il giorno { $date }.
# The same line for a finished read without a date.
book-rating-of-last-read = Anche la valutazione della tua ultima lettura.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = Anche la prossima lettura che finisci riceve questa valutazione.

### The "More actions" menu.

book-read-privately = Leggi in privato
book-available-offline = Disponibile offline
book-offline-kept = { $system ->
    [mac] Conservato su questo Mac
   *[other] Conservato su questo computer
}
book-offline-kept-size = { $system ->
    [mac] Conservato su questo Mac · { $size }
   *[other] Conservato su questo computer · { $size }
}
book-offline-keeps = { $system ->
    [mac] Conserva una copia su questo Mac
   *[other] Conserva una copia su questo computer
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Conservazione del libro su questo Mac in corso
   *[other] Conservazione del libro su questo computer in corso
}
book-edit-details-menu = Modifica dettagli…
book-fetch-metadata = Recupera dettagli
book-fetch-again = Recupera di nuovo
book-fetch-metadata-line = Da Open Library e Google Books
# The status while the app fetches.
book-fetching-metadata = Recupero dei dettagli
book-metadata-up-to-date = I dettagli sono aggiornati ({ $sources }).
book-metadata-updated = Campi aggiornati: { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = titolo
book-field-authors = autori
book-field-series = serie
book-field-publisher = editore
book-field-published = data di pubblicazione
book-field-language = lingua
book-field-voice = voce
book-field-section = sezione
book-field-pages = pagine
book-field-page-count = numero di pagine
book-field-genres = generi
book-field-tags = tag
book-field-description = descrizione
book-field-cover = copertina
# An identifier of the book: "isbn identifier".
book-field-identifier = identificativo { $scheme }
book-count-words = Conta le parole
# The status while the app counts.
book-counting-words = Conteggio delle parole in corso
book-words-counted-toast = { $words } parole, circa { $pages } pagine.
book-split = Dividi in più libri…
book-split-line = Un nuovo libro per ogni parte
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Unisci ad altri libri…
book-send = Invia al dispositivo
book-send-again = Invia di nuovo al dispositivo
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. Il libro viene inviato come KEPUB, il formato di Kobo. Puoi cambiarlo in “Opzioni per questo dispositivo” nella pagina Sincronizzazione.
book-send-as-epub = { $device }. Il libro viene inviato come EPUB. Puoi cambiarlo in “Opzioni per questo dispositivo” nella pagina Sincronizzazione.
book-send-as-either = { $device }. Il libro viene inviato come KEPUB o EPUB, secondo l’impostazione di “Opzioni per questo dispositivo” nella pagina Sincronizzazione.
# The status while the app copies.
book-copying-to-device = Copia sul dispositivo in corso
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = Non copiato: { $reason }. Il dispositivo non è cambiato.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = Non copiato: { $reason } Il dispositivo non è cambiato.
book-send-already = Il libro è già sul dispositivo.
book-send-copied = Copiato sul dispositivo. Espelli il dispositivo perché aggiunga il libro.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Invia avanzamento a { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent }% · ultimo invio: { $last }% il giorno { $date }
book-send-progress-never = { $percent }% · mai inviato
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Prima sincronizza lo stato con { $service }
# The status while the app sends the progress.
book-sending-progress = Invio dell’avanzamento in corso
book-progress-sent = Avanzamento inviato a { $service }: { $percent }%.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Mostra nel Finder
    [windows] Mostra in Esplora file
   *[other] Mostra nella cartella
}
book-open-in = Apri con { $app }
book-open-in-default = Apri con l’app predefinita
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = L’app predefinita per i file { $format }
book-default-app = L’app predefinita per i file dei libri
book-remove-menu = Rimuovi dalla biblioteca…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Ascolta
book-menu-set-progress = Imposta avanzamento…
book-menu-highlights = Evidenziazioni
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Condividi recensione…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = La tua valutazione: { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } letto · nella scheda Dettagli
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] Ancora nessuna · nella scheda Evidenziazioni
    [one] 1 evidenziazione · nella scheda Evidenziazioni
    [many] { $count } di evidenziazioni · nella scheda Evidenziazioni
   *[other] { $count } evidenziazioni · nella scheda Evidenziazioni
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · resta nella biblioteca
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = Freccia destra apre le scelte. Freccia sinistra o Esc torna indietro.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Stato di { $title }
book-menu-shelves-spoken = Scaffali di { $title }
book-menu-rating-spoken = La tua valutazione di { $title }
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = La tua valutazione
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] 1 stella
    [many] { $count } di stelle
   *[other] { $count } stelle
}
book-menu-clear-rating = Cancella valutazione

### The alert of "Remove from library…".

book-remove-title = Vuoi rimuovere “{ $title }” da { $library }?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = I suoi file
book-remove-highlights = { $count ->
    [one] 1 evidenziazione
    [many] { $count } di evidenziazioni
   *[other] { $count } evidenziazioni
}
book-remove-review = la tua recensione
book-remove-go-too = { $items } vengono rimossi insieme al libro.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = La copia sul tuo { $kind } resta.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = Dopo la rimozione, l’avviso offre Annulla modifica per qualche secondo. Poi non puoi più ripristinarlo. I suoi dati vengono eliminati dal disco quando liberi lo spazio della biblioteca.
book-remove-button = Rimuovi libro
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = Hai rimosso “{ $title }”.

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = Vuoi rimuovere “{ $title }” da { $device }?
book-remove-device-text = { $device } perde le evidenziazioni, le note e l’avanzamento della lettura di questo libro che { -brand-name } non ha ancora. Per conservarli, esegui prima la sincronizzazione Dispositivo → { -brand-name }. Il libro resta nella tua biblioteca.
book-remove-device-sync-first = Prima sincronizza, poi rimuovi
book-remove-device-now = Rimuovi senza sincronizzare
book-send-again-title = Vuoi inviare di nuovo “{ $title }” a { $device }?
book-send-again-text = La nuova copia sostituisce il libro su { $device }. Il dispositivo può perdere le evidenziazioni, le note e l’avanzamento della lettura di questo libro che { -brand-name } non ha ancora. Per conservarli, esegui prima la sincronizzazione Dispositivo → { -brand-name }.
book-send-again-sync-first = Prima sincronizza, poi invia
book-send-again-now = Invia senza sincronizzare
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Sincronizzazione dal dispositivo in corso
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = La sincronizzazione Dispositivo → { -brand-name } non è stata completata, quindi { $device } non è cambiato. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = Alcune evidenziazioni o note sul dispositivo non si possono leggere o sono troppo lunghe da sincronizzare. Per continuare senza, riprova senza sincronizzare.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = Vuoi inviare l’avanzamento a { $service }?
book-send-progress-text = { -brand-name } invia l’avanzamento di “{ $title }”: { $percent }%. Ultimo avanzamento inviato: { $last }% il giorno { $date }. { $service } pubblica l’avanzamento nel tuo feed.
book-send-progress-text-first = { -brand-name } invia l’avanzamento di “{ $title }”: { $percent }%. { $service } pubblica l’avanzamento nel tuo feed.
book-send-progress-button = Invia { $percent }%

### The Overview tab.

book-shelves = Scaffali
book-shelves-menu = Scaffali
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = Gli scaffali di questo libro
book-add-to-shelf = Aggiungi a uno scaffale
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Mostra i libri di questo scaffale nella biblioteca
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = Altro
book-description-less = Meno
book-shelf-add = Aggiungi
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = Dopo gli scaffali: Nuovo scaffale, un campo per il nome di un nuovo scaffale e poi Aggiungi. Freccia giù dopo l’ultimo scaffale porta al campo.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Aggiunto a { $shelf }
book-said-shelf-off = Rimosso da { $shelf }
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Avanzamento: { $percent }%
book-reading-history = Cronologia di lettura
book-read-since = Dal giorno { $date }
book-read-in-progress = In lettura
book-read-finished = Finito
book-read-abandoned = Abbandonato
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = Nuova lettura
book-words = { $count ->
    [one] 1 parola
    [many] { $shown } di parole
   *[other] { $shown } parole
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Sezioni del libro
book-tab-overview = Panoramica
book-tab-highlights = Evidenziazioni
book-tab-review = Recensione
book-tab-details = Dettagli

### The Highlights tab.

book-highlights-loading = Caricamento…
book-no-highlights = Ancora nessuna evidenziazione. Evidenzia nel lettore o sincronizza un dispositivo.
book-copy-all = Copia tutto
book-open-in-notebook = Apri nel Quaderno
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. A capo porta alle sue azioni.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = Non trovate in questa copia
# The label of such a highlight: "From Kobo".
book-unplaced-from = Da { $source }
book-editing-note = Modifica della nota
# The label above a highlight while the text around it shows.
book-in-context = Nel contesto
book-copy = Copia
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Copiato.
book-hide-context = Nascondi contesto
book-show-context = Mostra contesto
book-show-in-book = Mostra nel libro
book-edit-note = Modifica nota
book-add-note = Aggiungi nota
book-note-placeholder = Scrivi una nota.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } salva · { $new_line } per andare a capo · una nota vuota viene rimossa
book-save-note = Salva nota
# The status while the app saves the note.
book-saving-note = Salvataggio della nota
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Nota salvata.
book-note-removed = Nota rimossa.
book-delete-highlight = Elimina evidenziazione
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Elimina evidenziazione e nota
# The status while the app deletes the highlight.
book-deleting-highlight = Eliminazione dell’evidenziazione
book-highlight-deleted = Evidenziazione eliminata.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Evidenziazione e nota eliminate.
book-undo = Annulla modifica
# The status while the app restores the highlight.
book-restoring-highlight = Ripristino dell’evidenziazione

### The Review tab.

book-your-review = La tua recensione
book-spoilers = Contiene spoiler
book-review-saving = Salvataggio…
book-review-saved = Salvata mentre scrivi

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Condividi recensione…
# The head of the sheet.
book-share-title = Condividi la tua recensione
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Formato dell’immagine
book-share-portrait = Verticale
book-share-wide = Orizzontale
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Immagine della tua recensione di { $title }
book-share-copy = Copia immagine
book-share-save = Salva come immagine…
book-share-close = Chiudi
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Immagine copiata.
book-share-saved = Immagine salvata.
book-share-not-copied = L’immagine non è stata copiata. Riprova.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = L’immagine non è stata salvata. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Recensione
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Contiene spoiler
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Finito il giorno { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – recensione.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Recensione del libro.png
book-sync-now = Sincronizza ora
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Verrà inviata a { $name } con la prossima sincronizzazione { -brand-name } ⇄ { $name }.
book-review-sync-shows = La sincronizzazione mostra entrambe le versioni prima di cambiare qualcosa.
book-review-updated = La recensione su { $name } è stata aggiornata l’ultima volta il giorno { $date }. La sincronizzazione mostra entrambe le versioni prima di cambiare qualcosa.

### The Details tab.

book-your-reading = La tua lettura
book-row-progress = Avanzamento
# The name of the progress field for a screen reader.
book-progress-spoken = Avanzamento, in percentuale
# The button that sets the progress.
book-set-progress = Imposta
book-progress-note = Sposta il punto di lettura senza aprire il libro. Il lettore si apre all’inizio di quella pagina.
book-progress-note-comic = Sposta il punto di lettura senza aprire il fumetto. Il lettore si apre a quella pagina.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Il dispositivo { $device } lo riceve alla prossima sincronizzazione { -brand-name } → Dispositivo.
book-files = File
book-file-for-reading = Per la lettura
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Originale
book-file = File
book-file-converted = Convertito
book-file-converted-from = Convertito dal file { $format }
book-file-on-device = Sul dispositivo
book-file-sent = · inviato il giorno { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = Su { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Mostra nel Finder
    [windows] Mostra in Esplora file
   *[other] Mostra nella cartella
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } conserva una propria copia di ogni file. Il tuo file resta dov’era.
book-remove-from-device = Rimuovi dal dispositivo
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
book-remove-copy-from-device-spoken = Rimuovi { $title } da { $device } ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = Rimozione del libro dal dispositivo
book-removed-from-device = Hai rimosso il libro da { $device }.
book-about-edition = Informazioni su questa edizione
book-row-publisher = Editore
book-row-published = Pubblicazione
book-row-series = Serie
book-row-language = Lingua
book-row-pages = Pagine
# The row of the reading direction of a comic.
book-row-reading = Senso di lettura
book-row-words = Parole
book-row-genres = Generi
book-row-tags = Tag
book-row-section = Nella biblioteca 3D
book-row-details-from = Dettagli da
book-row-in-library = Nella biblioteca
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Nessun valore
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = dai tag: { $genre }
book-count-again = Conta di nuovo
book-section-change = Cambia…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Cambia la sezione nella biblioteca 3D…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label }: { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label }: { $value }, { $note }
book-left-to-right = Da sinistra a destra
book-right-to-left = Da destra a sinistra
book-from-comicinfo = da ComicInfo.xml
# The notes of the values.
book-voice = voce: { $voice }
book-voice-chosen = voce: { $voice }, scelta da te
# "source" is a text of edit-voice-from-*.
book-voice-from = voce: { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = dall’archivio compresso
book-pages-from-word-count = dal numero di parole
book-words-counted = contate il giorno { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automatica
book-identifiers = Identificativi e fonti
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Apri su { $site }
book-identifier-copy = Copia
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = Copia { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = recuperati il giorno { $date }
book-metadata-sources = Fonti dei metadati
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Non ancora recuperati
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Dal giorno { $date }
book-origin-added = aggiunto
book-origin-calibre = importato da calibre, libro { $book }
