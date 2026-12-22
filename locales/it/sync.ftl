## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Stato
sync-field-progress = Avanzamento
sync-field-rating = Valutazione
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Tempo di lettura
# What a row of the preview does.
sync-action-add = Aggiungi
sync-action-update = Aggiorna
sync-action-delete = Elimina
sync-action-keep = Conserva
sync-action-set = Imposta
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Aggiungi
sync-change-update = Aggiorna
sync-change-delete = Elimina
sync-change-keep = Conserva
# The thing that a change changes: "Add · Note".
sync-item-note = Nota
sync-item-highlight = Evidenziazione
sync-item-colour = Colore
sync-item-date = Data
sync-item-word = Parola
sync-item-shelf = Scaffale

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Modello
sync-feature-firmware = Versione del firmware
sync-feature-progress = Avanzamento
sync-feature-status = Stato di lettura
sync-feature-rating = Valutazione
sync-feature-time-read = Tempo di lettura
sync-feature-progress-to-device = Avanzamento verso il dispositivo
sync-feature-reading-to-device = Stato di lettura, valutazione e tempo di lettura verso il dispositivo
sync-feature-highlight-colours = Colori delle evidenziazioni
sync-feature-highlight-deletions = Eliminazione delle evidenziazioni
sync-feature-highlights-to-device = Evidenziazioni e note verso il dispositivo
sync-feature-my-words = Le mie parole
sync-feature-my-words-to-device = Le mie parole verso il dispositivo
sync-feature-collections = Scaffali come raccolte
sync-feature-collections-to-device = Scaffali verso il dispositivo
# The title of a sync in the history.
sync-record-from-device = Dispositivo → { -brand-name }
sync-record-to-device = { -brand-name } → Dispositivo
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = File
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = avanzamento
sync-carries-highlights = evidenziazioni
sync-carries-notes = note
sync-carries-status = stato
sync-carries-rating = valutazione
# How long the reader read the book.
sync-carries-time-read = tempo di lettura
sync-carries-shelves = scaffali
sync-carries-my-words = Le mie parole

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Dispositivo → { -brand-name }
sync-rules-app-device = { -brand-name } → Dispositivo
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Rivedi di nuovo
sync-rules-review = Rivedi
sync-rules-counted-again-after-last-sync = Conteggio ripetuto dopo l’ultima sincronizzazione.
sync-rules-connected = Collegato
sync-rules-app-can-see-model-books = { -brand-name } potrà vedere il modello e i tuoi libri dopo che avrai consentito l’accesso.
sync-rules-not-yet-added-by-device = non ancora aggiunto dal dispositivo
sync-rules-not-opened = non aperto
sync-rules-on-the-sd-card = sulla scheda SD
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Scaffali, valutazioni, recensioni e date di lettura
sync-rules-convert-epub-kepub-when-sending = Converti EPUB in KEPUB durante l’invio
sync-rules-kobos-own-format-better-page = Il formato nativo di Kobo: numeri di pagina e statistiche di lettura migliori. Il testo resta lo stesso.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Invia i libri come documenti personali
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = Il Kindle li elenca in Documenti, non in Libri.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Lascia invariati i libri finiti
sync-rules-device-app-leaves-out-status = Dispositivo → { -brand-name } non modifica lo stato, l’avanzamento né il tempo di lettura di un libro letto al 100% in { -brand-name }.
sync-rules-merge-highlights-notes-words = Unisci evidenziazioni, note e parole
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Se disattivato, le sostituisce, così ogni libro nella destinazione diventa identico all’origine.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Consenti l’accesso nel browser, poi completa il collegamento.
sync-rules-not-connected = Non collegato
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Serve una chiave sviluppatore · Impostazioni › Servizi di lettura
sync-rules-connected-needs-access = Collegato · richiede l’accesso
sync-rules-connected-up-to-date = Collegato · aggiornato
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = Collegato · occupato
sync-rules-connected-in-use = Collegato · in uso
sync-rules-connected-no-permission = Collegato · nessun permesso
sync-rules-connect-kobo-kindle-usb-cable = Collega un Kobo o un Kindle con un cavo USB
sync-rules-in-app = in { -brand-name }
sync-rules-on-the-device = sul dispositivo
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = Nessuno
sync-rules-no-note = Nessuna nota
sync-rules-a-shelf-in-app = uno scaffale in { -brand-name }
sync-rules-not-device-replacing-deletes-here = Non presente sul dispositivo. La sostituzione la elimina qui.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = nessuna spuntata

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Collegato.
sync-state-allow-access-browser-then-click = Consenti l’accesso nel browser, poi fai clic su Completa il collegamento.
sync-state-disconnected = Scollegato.
sync-state-apply = Applica

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Sincronizzazione
sync-screen-eject-device = Espelli il dispositivo
sync-screen-no-device-connected = Nessun dispositivo collegato
sync-screen-connect-kobo-kindle-sync-reads = Collega il Kobo o il Kindle con un cavo USB. Su un Kobo, tocca Connetti sullo schermo. Una sincronizzazione si limita a leggere il dispositivo finché non la rivedi.
sync-screen-options = Opzioni
sync-screen-your-devices = I tuoi e-⁠reader
sync-screen-finder-window-opens-at-device = Si apre una finestra del Finder sul dispositivo. Fai clic su Consenti.
sync-screen-choose-what-to-sync = Scegli cosa sincronizzare
sync-screen-run-either-direction-first-only = Esegui prima una delle due direzioni, oppure una sola. Vedi ogni modifica prima che venga scritto qualcosa.
sync-screen-where-two-differ-target-takes = Dove i due valori sono diversi, la destinazione prende il valore dell’origine.
sync-screen-so-order-matters-after-you = Quindi l’ordine conta: dopo che hai applicato una direzione, l’altra conta di nuovo le sue modifiche.
sync-screen-up-to-date = Aggiornato
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = Nessun libro è ancora su entrambi i lati
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Prima invia un libro al { $maker }
sync-screen-how-to-send = Una sincronizzazione non copia libri. Nella biblioteca, porta il puntatore su una copertina e fai clic su “{ $button }”.
# The button of the notice: it shows the library.
sync-screen-open-library = Apri la biblioteca
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = Nessuna modifica
sync-screen-counting-changes = Conteggio delle modifiche…
sync-screen-hide = Nascondi
sync-screen-show = Mostra
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] La sincronizzazione lo salta. Una sincronizzazione non aggiunge né rimuove mai libri sul dispositivo: invia o rimuovi un libro dalla pagina del libro.
    [many] La sincronizzazione li salta. Una sincronizzazione non aggiunge né rimuove mai libri sul dispositivo: invia o rimuovi un libro dalla pagina del libro.
   *[other] La sincronizzazione li salta. Una sincronizzazione non aggiunge né rimuove mai libri sul dispositivo: invia o rimuovi un libro dalla pagina del libro.
}
sync-screen-keep-one-app-add-its = Per conservarne uno in { -brand-name }, aggiungi il suo file con Aggiungi libri. La sincronizzazione successiva lo includerà.
sync-screen-app-leaves-these-out-every = { -brand-name } esclude questi elementi da ogni sincronizzazione con questo dispositivo.
sync-screen-options-for-this-device = Opzioni per questo dispositivo
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Fino alla prima sincronizzazione o al primo invio di questo dispositivo, queste opzioni cambiano i valori predefiniti di Impostazioni › E-⁠reader, per ogni e-⁠reader senza opzioni proprie.
sync-screen-reading-services = Servizi di lettura
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Scollega…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Annulla
sync-screen-recent-syncs = Sincronizzazioni recenti
sync-screen-wait = Attendi
sync-screen-stop-and-eject = Interrompi ed espelli
sync-screen-wait-sync-finish-before-you = Attendi la fine della sincronizzazione prima di staccarlo, altrimenti il dispositivo potrebbe perdere le evidenziazioni.
sync-screen-ejecting-the-device = Espulsione del dispositivo
sync-screen-allow = Consenti
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Rinomina…
sync-screen-rename-spoken = Rinomina { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Nome del dispositivo
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Salva

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Unisci evidenziazioni, note e parole
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Lascia invariati i libri finiti
sync-review-review-the-sync = Rivedi la sincronizzazione
sync-review-nothing-change-device-app-agree = Niente da modificare: il dispositivo e { -brand-name } sono allineati.
sync-review-left-out = Esclusi

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Sperimentale

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Lettura del dispositivo
sync-ui-actions-syncing = Sincronizzazione in corso
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Collegamento in corso

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = dispositivo
sync-not-available = Non disponibile su questo { $maker }
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = Non disponibile su questo dispositivo
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = Il { $maker } è occupato
sync-blocked-held = Un altro programma sta usando il { $maker }
sync-blocked-no-permission = { -brand-name } non può aprire il { $maker }
sync-try-again = Riprova
sync-changes = { $count ->
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
}
sync-in-books = { $count ->
    [one] in 1 libro
    [many] in { $count } di libri
   *[other] in { $count } libri
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = Rivedi { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Conteggio ripetuto dopo l’ultima sincronizzazione: { $books } non torna più indietro.
sync-counted-again-many = Conteggio ripetuto dopo l’ultima sincronizzazione: { $books } non tornano più indietro.
sync-nothing-goes = Niente passa dalla biblioteca a questo { $maker }. L’elenco qui sotto spiega il motivo.
# The same text for a device without a model name.
sync-nothing-goes-device = Niente passa dalla biblioteca a questo dispositivo. L’elenco qui sotto spiega il motivo.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Invia o rimuovi un libro dalla pagina del libro: EPUB, PDF e TXT vanno nella cartella Books, e un libro di uno scaffale va in una cartella dello scaffale. Nient’altro arriva a questo Tolino. L’elenco qui sotto spiega perché.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } e { $last }
# $library is the name of the open library.
sync-bring = Porta { $list } dal { $maker } in { $library }.
sync-send = Invia { $list } da { $library } al { $maker }.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = Il { $maker } aggiunge i libri che hai inviato quando lo espelli. Espellilo, lascia che finisca e ricollegalo per inviare queste modifiche.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = Hai applicato { $changes } { $when }.
sync-applied-unticked = { $applied } Modifiche non spuntate: { $count }.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] 1 libro sul dispositivo
    [many] { $count } di libri sul dispositivo
   *[other] { $count } libri sul dispositivo
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] 1 inviato, aggiunto dopo l’espulsione
    [many] { $count } inviati, aggiunti dopo l’espulsione
   *[other] { $count } inviati, aggiunti dopo l’espulsione
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Espelli per aggiungere 1 libro
    [many] Espelli per aggiungere { $count } di libri
   *[other] Espelli per aggiungere { $count } libri
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] È collegato 1 altro e-⁠reader
    [many] Sono collegati { $count } di altri e-⁠reader
   *[other] Sono collegati altri { $count } e-⁠reader
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } liberi
sync-firmware = firmware { $version }
sync-since = prima sincronizzazione: { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] 1 libro sincronizzato
    [many] { $count } di libri sincronizzati
   *[other] { $count } libri sincronizzati
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Scegli cosa sincronizzare · { $changes }
sync-menu-sync-up-to-date = Scegli cosa sincronizzare · aggiornato
sync-connected-over = Collegato tramite { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = questa biblioteca
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } su { $device } non è in { $library }
    [many] { $books } su { $device } non sono in { $library }
   *[other] { $books } su { $device } non sono in { $library }
}
sync-read-on-device = letto sul dispositivo: { $percent }
# A time of a sync: "Today, 14:02".
sync-today-at = Oggi, { $time }
sync-yesterday-at = Ieri, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = oggi, { $time }
sync-yesterday-at-in-line = ieri, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = oggi
sync-yesterday = ieri
sync-last-synced = ultima sincronizzazione: { $when }
sync-service-line = { $what } · ultima sincronizzazione: { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Completa il collegamento a { $name }
sync-connect = Collega { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Aggiungi chiave…
# The result of a sync in the list of recent syncs.
sync-applied = Hai applicato { $changes }
sync-applied-left-out = Hai applicato { $changes } · esclusi: { $left_out }
sync-books-changed = { $count ->
    [one] 1 libro modificato
    [many] { $count } di libri modificati
   *[other] { $count } libri modificati
}
sync-connected-changes = Collegato · { $changes } da rivedere
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Collegato · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] 1 modifica dal { $maker }
    [many] { $count } di modifiche dal { $maker }
   *[other] { $count } modifiche dal { $maker }
}
sync-changes-to-maker = { $count ->
    [one] 1 modifica verso il { $maker }
    [many] { $count } di modifiche verso il { $maker }
   *[other] { $count } modifiche verso il { $maker }
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Collegato · 1 libro non presente in questa biblioteca
    [many] Collegato · { $count } di libri non presenti in questa biblioteca
   *[other] Collegato · { $count } libri non presenti in questa biblioteca
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Ultimo: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = “{ $word }” resta { $place }; l’unione non elimina nulla.
sync-on-maker = sul { $maker }
sync-shelf-stays = Il libro resta in “{ $shelf }” { $place }; l’unione non elimina nulla.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = il libro esce da { $place }
sync-collection-on = una raccolta sul { $maker }
sync-moves-back = Il { $maker } è più avanti. Questa modifica lo riporta indietro a { $to }. Esegui prima Dispositivo → { -brand-name } per conservare { $keep }.
sync-here = qui
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · modifica più recente { $side }
sync-changed-later-on = · modifica più recente { $side }, il giorno { $date }
sync-not-in-app = Non presente in { -brand-name }. La sostituzione la elimina dal { $maker }.
sync-highlight-stays = Resta { $place }; l’unione non elimina nulla.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = spuntate: { $on }
sync-kept = conservati dall’unione: { $kept }
sync-ticked-of = Spuntate: { $on } su { $all ->
    [one] 1 modifica
    [many] { $all } di modifiche
   *[other] { $all } modifiche
}
sync-left-out-word = Parola · “{ $word }”
sync-left-out-highlight = Evidenziazione · { $title }
sync-left-out-shelf = Scaffale · “{ $shelf }”
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = Hai applicato { $changes } da { $device }.
sync-applied-to = Hai applicato { $changes } a { $device }.
sync-backed-up-kobo = È stato eseguito il backup del database del dispositivo.
sync-backed-up-kindle = È stato eseguito il backup dei file del Kindle.
sync-review-subtitle = { $device } · spunta cosa modificare. Non viene scritto nulla finché non applichi.
sync-quote-note = Nota: “{ $note }”
sync-still-writing = { -brand-name } sta ancora scrivendo sul { $maker }
sync-state-sent-received = Libri inviati: { $sent }, libri ricevuti: { $received }.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] 1 libro non è stato sincronizzato. { $first }
    [many] { $count } di libri non sono stati sincronizzati. Il primo: { $first }
   *[other] { $count } libri non sono stati sincronizzati. Il primo: { $first }
}
sync-state-ejected = Espulso: { $name }. Ora puoi staccarlo.
sync-state-apply-changes = { $count ->
    [one] Applica 1 modifica
    [many] Applica { $count } di modifiche
   *[other] Applica { $count } modifiche
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Seleziona proprio { $name }.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { " " }· questi elementi non si sincronizzano
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = Consenti a { -brand-name } di accedere a { $name }
sync-screen-pick-once = macOS ti chiede di scegliere il dispositivo una sola volta. { -brand-name } lo ricorda, quindi non vedrai più questo messaggio per questo { $maker }.
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS ti chiede di scegliere il dispositivo una sola volta. { -brand-name } lo ricorda, quindi non vedrai più questo messaggio per questo dispositivo.
sync-screen-select = Seleziona { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = Aggiornato. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = Nessun libro è ancora su entrambi i lati. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = Conteggio delle modifiche. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = Nessuna modifica. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] 1 libro su { $device } non è in questa biblioteca
    [many] { $count } di libri su { $device } non sono in questa biblioteca
   *[other] { $count } libri su { $device } non sono in questa biblioteca
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Modifiche
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = da { $old } a { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, da aggiungere
sync-review-change-changed-spoken = { $field }, da modificare
sync-review-change-deleted-spoken = { $field }, da eliminare
sync-review-change-kept-spoken = { $field }, da conservare
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = circa pagina { $page }
sync-review-page-spoken = pagina { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] 1 stella
    [many] { $count } di stelle
   *[other] { $count } stelle
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = sincronizzato con { -brand-name } dal giorno { $date }
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = Se attivato, conserva le evidenziazioni, le note e le parole presenti solo sul lato che riceve. Se disattivato, le sostituisce, così ogni libro diventa uguale nella biblioteca e sul { $maker }.
sync-merge-spoken-from-device = Se attivato, conserva le evidenziazioni, le note e le parole presenti solo nella biblioteca. Se disattivato, le sostituisce, così ogni libro nella biblioteca diventa identico a quello sul { $maker }.
sync-merge-spoken-to-device = Se attivato, conserva le evidenziazioni, le note e le parole presenti solo sul { $maker }. Se disattivato, le sostituisce, così ogni libro sul { $maker } diventa identico a quello nella biblioteca.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = Se attivato, i libri letti al 100% nella biblioteca restano finiti: una sincronizzazione dal { $maker } ne esclude lo stato, l’avanzamento e il tempo di lettura. Se disattivato, li prende dal { $maker }, anche per un libro finito.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Libri che non sono in questa biblioteca
sync-device-book-spoken = { $title }, di { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] stato
    [many] { $count } di modifiche dello stato
   *[other] { $count } modifiche dello stato
}
sync-review-kind-progress = { $count ->
    [one] avanzamento
    [many] { $count } di modifiche dell’avanzamento
   *[other] { $count } modifiche dell’avanzamento
}
sync-review-kind-rating = { $count ->
    [one] valutazione
    [many] { $count } di modifiche della valutazione
   *[other] { $count } modifiche della valutazione
}
sync-review-kind-time-read = { $count ->
    [one] tempo di lettura
    [many] { $count } di modifiche del tempo di lettura
   *[other] { $count } modifiche del tempo di lettura
}
sync-review-kind-highlight = { $count ->
    [one] 1 evidenziazione
    [many] { $count } di evidenziazioni
   *[other] { $count } evidenziazioni
}
sync-review-kind-note = { $count ->
    [one] 1 nota
    [many] { $count } di note
   *[other] { $count } note
}
sync-review-kind-colour = { $count ->
    [one] 1 colore
    [many] { $count } di colori
   *[other] { $count } colori
}
sync-review-kind-date = { $count ->
    [one] 1 data
    [many] { $count } di date
   *[other] { $count } date
}
sync-review-kind-word = { $count ->
    [one] 1 parola
    [many] { $count } di parole
   *[other] { $count } parole
}
sync-review-kind-shelf = { $count ->
    [one] 1 scaffale
    [many] { $count } di scaffali
   *[other] { $count } scaffali
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · spunta le modifiche da sincronizzare. Non viene inviato nulla finché non sincronizzi.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Non ancora su { $service }
sync-service-review-removed-on-service = Rimosso da { $service }
# $date is a short date: "20 Nov".
sync-service-review-changed-on = modificato su { $service } il giorno { $date }
sync-service-review-ticked-changes = Spuntate: { $on } su { $all ->
    [one] 1 modifica
    [many] { $all } di modifiche
   *[other] { $all } modifiche
}
sync-service-review-sync-changes = { $count ->
    [one] Sincronizza 1 modifica
    [many] Sincronizza { $count } di modifiche
   *[other] Sincronizza { $count } modifiche
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } applica queste modifiche insieme.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Avanzamento
sync-service-review-progress-tail = { "\u00A0" }· non fa parte della sincronizzazione
sync-service-review-progress-note = La sincronizzazione non invia l’avanzamento. Per inviare l’avanzamento di un libro, usa “Invia avanzamento a { $service }” nel menu del libro.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent }% · ultimo invio: { $last }% il giorno { $date }
sync-service-review-progress-never = { $percent }% · mai inviato
sync-service-review-review-date = { $service } assegna a una recensione nuova o modificata la data del giorno in cui la riceve.
sync-service-review-fetching = Lettura dei tuoi scaffali di { $service }…
sync-service-review-fetching-note = { $service } accetta una richiesta al secondo, quindi una biblioteca grande richiede un po’ di tempo.
sync-service-review-nothing = Niente da sincronizzare
sync-service-review-nothing-note = Scaffali, valutazioni, recensioni e date di lettura sono uguali in { -brand-name } e su { $service }.
sync-service-review-nothing-left-out-note = Gli altri libri sono uguali in { -brand-name } e su { $service }.
sync-service-review-done = Fine
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = Stato
sync-service-field-shelf = Scaffale
sync-service-field-rating = Valutazione
sync-service-field-review = Recensione
sync-service-field-spoilers = Spoiler
sync-service-field-date-read = Data di lettura
sync-service-spoilers-yes = Contiene spoiler
sync-service-spoilers-no = Nessuno spoiler
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] 1 libro è cambiato dopo la revisione ed è rimasto escluso: sincronizza di nuovo per vederlo.
    [many] { $count } di libri sono cambiati dopo la revisione e sono rimasti esclusi: sincronizza di nuovo per vederli.
   *[other] { $count } libri sono cambiati dopo la revisione e sono rimasti esclusi: sincronizza di nuovo per vederli.
}
sync-service-review-sync-plain = Sincronizza
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Sincronizzazione con { $service } in corso…
sync-service-syncing-changes = { $count ->
    [one] 1 modifica spuntata
    [many] { $count } di modifiche spuntate
   *[other] { $count } modifiche spuntate
} · nient’altro cambia.
sync-service-syncing-send-take = Invio di { $sent ->
    [one] 1 libro
    [many] { $sent } di libri
   *[other] { $sent } libri
} e ricezione di { $taken ->
    [one] 1 libro
    [many] { $taken } di libri
   *[other] { $taken } libri
}
sync-service-syncing-send = Invio di { $sent ->
    [one] 1 libro
    [many] { $sent } di libri
   *[other] { $sent } libri
}
sync-service-syncing-take = Ricezione di { $taken ->
    [one] 1 libro
    [many] { $taken } di libri
   *[other] { $taken } libri
}
sync-service-syncing-note = { $service } accetta una richiesta al secondo, quindi ogni libro richiede qualche secondo. Tieni l’app aperta finché la sincronizzazione non finisce.
sync-service-syncing-button = Sincronizzazione in corso…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Sincronizzazione con { $service } completata
sync-service-done-counts = { $sent ->
    [one] 1 libro inviato
    [many] { $sent } di libri inviati
   *[other] { $sent } libri inviati
}, { $received ->
    [one] 1 libro ricevuto
    [many] { $received } di libri ricevuti
   *[other] { $received } libri ricevuti
}
sync-service-done-sent-books = { $sent ->
    [one] 1 libro inviato
    [many] { $sent } di libri inviati
   *[other] { $sent } libri inviati
}
sync-service-done-received-books = { $received ->
    [one] 1 libro ricevuto
    [many] { $received } di libri ricevuti
   *[other] { $received } libri ricevuti
}
sync-service-done-nothing = Non è stato inviato né ricevuto nulla.
sync-service-done-sent = Hai inviato a { $service }
sync-service-done-received = Hai ricevuto da { $service }
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
}
sync-service-done-didnt-sync = { " " }· questi elementi non si sono sincronizzati
sync-service-done-added = Aggiunto a { $service }
sync-service-left-unticked = Non spuntato. La prossima revisione lo mostra di nuovo.
sync-service-left-changed = Modificato dopo la revisione. Sincronizza di nuovo per vedere la modifica.
sync-service-left-while-syncing = Modificato durante la sincronizzazione. La prossima sincronizzazione invia la modifica.
