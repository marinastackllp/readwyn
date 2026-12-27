library-title = Biblioteca
library-add-books = Aggiungi libri
library-add-books-more = Altri modi per aggiungere libri
library-add-choose-files = Scegli file…
library-add-import-calibre = Importa da calibre…
library-add-import-goodreads = Importa da Goodreads…
library-browse-source = Sfoglia { $source }
library-menu-open = Apri
library-loading = Caricamento…
library-enter-3d = Entra nella biblioteca 3D
library-try-again = Riprova
library-empty = Nessun libro corrisponde.
library-empty-on-device = Nessun libro di questo elenco è sul dispositivo.

library-filter = Filtro
library-filter-spoken = { $count ->
    [0] Filtro
    [one] Filtro, 1 filtro attivo
    [many] Filtro, { $count } di filtri attivi
   *[other] Filtro, { $count } filtri attivi
}
library-filter-description = Scaffali e scaffali smart, generi, tag, autori, serie, lingue e formati
library-sort-button = Ordina: { $key }
library-sort-by = Ordina per
library-sort-newest = Prima i più recenti
library-sort-oldest = Prima i meno recenti
library-sort-most-read = Prima la percentuale più alta
library-sort-least-read = Prima la percentuale più bassa
library-sort-highest = Prima la più alta
library-sort-lowest = Prima la più bassa
library-sort-z-a = Dalla Z alla A
library-sort-a-z = Dalla A alla Z
library-sorted-default = Ordinati per data di aggiunta, prima i più recenti
library-group-series = Raggruppa le serie
library-group-series-line = Un riquadro per ogni serie
library-layout-grid = Griglia
library-layout-list = Elenco
library-status-tabs = Stato di lettura
library-tab-all = Tutti
library-tab-reading = In lettura
library-tab-next-up = Prossime letture
library-tab-to-read = Da leggere
library-tab-read = Letti
library-tab-did-not-finish = Abbandonati
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } con i filtri
library-offline-all = Tutti
library-offline-only = Disponibili offline
library-column-title = Titolo
library-column-author = Autore
library-column-status = Stato
library-column-progress = Avanzamento
library-column-rating = Valutazione
library-column-last-read = Ultima lettura
library-column-added = Aggiunto
library-column-sorted = ordinata, { $order }
library-layout-tabs = Vista
library-sort-description = Sceglie l’ordine dei libri e se i libri di una serie appaiono come un unico gruppo

library-book-no-status = nessuno stato di lettura
library-book-language = in { $language }
library-book-comic = Fumetto
library-book-series = numero { $number } nella serie { $series }
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, stato { $status }
library-book-selected = selezionato
library-book-place = posizione { $index } di { $count }
library-book-series-group = { $books } { $size ->
    [one] del suo unico libro
    [many] dei suoi { $size } di libri
   *[other] dei suoi { $size } libri
} qui
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, letti: { $read }
library-book-kept = disponibile offline
library-book-only-on = solo su { $device }
library-book-audiobook-making = audiolibro in preparazione
library-book-audiobook-ready = audiolibro pronto
library-book-opens-page = A capo apre la sua pagina
library-series-opens-page = A capo apre la pagina della serie
library-series-item = Serie { $series }
library-book-last-read = Ultima lettura: { $date }
library-book-not-read = Non ancora letto
library-book-no-last-read = Ultima lettura: nessuna data
library-book-added = Aggiunto: { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Cancella ricerca
library-search-books = Libri
library-search-authors = Autori
library-search-series = Serie
library-search-hint = { $system ->
    [mac] ↑ ↓ per spostarti · A capo per aprire · Esc per chiudere
   *[other] ↑ ↓ per spostarti · Invio per aprire · Esc per chiudere
}
library-key-return = { $system ->
    [mac] A capo
   *[other] Invio
}
library-search-line = { $count ->
    [0] Nessun libro corrisponde
    [one] 1 libro corrisponde
    [many] { $shown } di libri corrispondono
   *[other] { $shown } libri corrispondono
} a “{ $query }” nei titoli, negli autori e nelle serie
library-search-name-line = { $books } · mostra solo questi
library-search-spoken = { $words }, risultato { $place } di { $count }
library-search-spoken-keys-book = { $result }. Freccia giù e freccia su passano da un risultato all’altro, A capo apre la sua pagina
library-search-spoken-keys-name = { $result }. Freccia giù e freccia su passano da un risultato all’altro, A capo mostra solo questi libri
library-search-spoken-book = { $title }, libro
library-search-spoken-book-sub = { $title }, { $sub }, libro
library-search-spoken-name = { $name }, { $kind ->
    [author] autore
   *[series] serie
}, { $books }

library-filter-title = Filtro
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
library-filter-find-author-cut = { $find }. Autori visibili: { $shown } su { $total }. Digita per trovare gli altri.
library-filter-find-tag-cut = { $find }. Tag visibili: { $shown } su { $total }. Digita per trovare gli altri.
library-filter-chip-place = { $index } di { $count }
library-filter-chip-first = 1 di { $count }, freccia sinistra e freccia destra portano alle altre
library-filter-check-first = 1 di { $count }, freccia su e freccia giù portano alle altre
library-filter-checked-first = { $kind ->
    [shelf] Gli scaffali spuntati
    [tag] I tag spuntati
   *[author] Gli autori spuntati
} vengono per primi
library-filter-smart-shelf = scaffale smart
library-filter-one-chosen = 1 selezionata
library-filter-none-chosen = Nessuna selezionata
library-filter-any-series = Qualsiasi serie
library-show-all-shelves = Mostra tutti gli scaffali ({ $count })
library-edit-smart-shelf = Modifica lo scaffale smart { $name }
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
library-all-genres = Tutti e { $count }
library-only-on-device = Solo i libri su { $name }
library-on-device = Su { $name }
library-on-the-device = Sul dispositivo
library-send-to = Invia al { $maker }
library-send-to-device = Invia al dispositivo
library-send-short = Invia
library-chip-shelf = Scaffale: { $value }
library-chip-author = Autore: { $value }
library-chip-series = Serie: { $value }
library-chip-language = Lingua: { $value }
library-chip-format = Formato: { $value }
library-chip-genre = Genere: { $value }
library-chip-tag = Tag: { $value }
library-showing = Ne vedi { $shown } su { $books }:
library-showing-spoken = { $line } { $filters }
library-showing-tab = scheda { $tab }
library-filter-chip-description = Rimuove questo filtro

library-series-of = { $books } di { $size }
library-with-read = { $count } · letti: { $read }
library-series-page-of = { $books } di { $size } libri qui
library-series-page-here = { $books } qui
library-series-start = Inizia { $title }
library-series-continue = Continua { $title }
library-series-read-again = Rileggi { $title }
library-series-gap-book = Libro { $number }
library-series-gap-books = Libri da { $from } a { $to }

library-welcome = Ti diamo il benvenuto in { -brand-name }
library-welcome-lead = I tuoi libri, le tue evidenziazioni e il tuo e-⁠reader, in un unico posto. Inizia dai libri che hai già.
library-welcome-add = Aggiungi libri
library-welcome-add-line = File EPUB, MOBI, AZW3, PDF e OEB, e fumetti CBZ, CB7 e CBT. I formati più vecchi ricevono una copia EPUB 3 per la lettura.
library-welcome-choose = Scegli file…
library-welcome-import = Importa da calibre
library-welcome-import-line = Conserva copertine, serie, tag, valutazioni, recensioni, scaffali di Goodreads e i dati di Kobo. Avviene una sola volta e calibre resta com’è.
library-welcome-remote = Usa le biblioteche di un altro computer
library-welcome-remote-line = { $system ->
    [mac] I tuoi libri sono su un altro computer; leggili anche su questo Mac.
   *[other] I tuoi libri sono su un altro computer; leggili anche su questo computer.
}
library-welcome-drop = Oppure rilascia i file dei libri in un punto qualsiasi di questa finestra.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = Nessun libro trovato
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
library-import = Importa
library-import-books = Importa { $books }
library-done-of-total = { $done } di { $total }
library-import-headline = Importazione in corso: { $done } di { $total } { $count ->
    [one] libro
    [many] di libri
   *[other] libri
}
library-import-now = ora: { $title }
library-import-now-copying = ora: { $title }, copia in corso
library-import-now-converting = ora: { $title }, conversione da { $format } a EPUB 3
library-import-note = I libri compaiono qui sotto man mano che arrivano. Puoi leggere e sincronizzare mentre l’importazione è in corso.
library-stop-import = Interrompi importazione
library-left-short = Tempo rimanente: meno di un minuto
library-left-about = Tempo rimanente: circa { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
library-stack-left = { $progress } · tempo rimanente: { $time }
library-stack-left-short = { $progress } · tempo rimanente: meno di un minuto
library-importing = Importazione · { $progress }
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
library-import-more-warnings = { $count ->
    [one] 1 altro problema.
    [many] Altri { $count } di problemi.
   *[other] Altri { $count } problemi.
}
library-compact-stopped = Liberazione dello spazio interrotta. Non è cambiato nulla.
library-compacted = Spazio di { $library } liberato.
library-covers-stopped = La ricerca delle copertine si è interrotta.
library-covers-ended = La ricerca delle copertine è terminata.
library-details-stopped = La ricerca dei dettagli si è interrotta.
library-details-ended = La ricerca dei dettagli è terminata.

library-unreachable = Impossibile raggiungere { $name }.
library-unreachable-text = I libri disponibili offline si aprono ancora. L’avanzamento e le evidenziazioni arrivano a { $name } quando torna raggiungibile. { -brand-name } riprova ogni 30 secondi.
library-connection-unread = { -brand-name } non riesce ad aprire le tue biblioteche
library-connection-unread-text = { $system ->
    [mac] { -brand-name } non cambia nulla fino ad allora. Puoi anche usare le biblioteche su questo Mac.
   *[other] { -brand-name } non cambia nulla fino ad allora. Puoi anche usare le biblioteche su questo computer.
}
library-connection-unread-here = { $system ->
    [mac] Usa le biblioteche su questo Mac
   *[other] Usa le biblioteche su questo computer
}
library-sync-needs = Serve { $name } per sincronizzare
library-sending-to = Invio a { $name }
library-sending = { $sent } di { $count ->
    [one] 1 modifica
    [many] { $shown } di modifiche
   *[other] { $shown } modifiche
} offline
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
library-offline-count = { $count } offline
