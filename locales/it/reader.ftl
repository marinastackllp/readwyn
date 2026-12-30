reader-image-no-description = Immagine senza descrizione

reader-page-document = Pagina
reader-scroll-document = Vista Scorrimento

reader-math-part = { $words } { $role }

reader-track = Punto di lettura nel libro

reader-page-line = p. { $page } di { $total }
reader-page-line-counting = p. { $page } di …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Pagina { $page } di { $total }
reader-spoken-page-counting = Pagina { $page }
reader-spoken-pages-of = Pagine da { $first } a { $last } di { $total }
reader-spoken-pages-counting = Pagine da { $first } a { $last }
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. Le pagine di questa vista vengono contate di nuovo.
reader-pages-view = Vista Pagine
reader-spoken-place-caret = { $place }. Questa riga è a pagina { $page }.
reader-page-no-text = Nessun testo in questa pagina
reader-page-images-no-text = { $count ->
    [one] Un’immagine e nessun testo in questa pagina
    [many] { $count } di immagini e nessun testo in questa pagina
   *[other] { $count } immagini e nessun testo in questa pagina
}

reader-add-target-books = { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
}
reader-add-to-library = Aggiungi a { $library }
reader-file-place-not-saved = Il punto di lettura non è salvato
reader-file-place-not-saved-until-add = Il punto di lettura non è salvato finché non aggiungi questo libro
reader-file-no-highlights = Aggiungi il libro per conservare le evidenziazioni
reader-file-no-bookmark-tip = Aggiungi il libro a una biblioteca per conservare un segnalibro
reader-file-no-bookmarks = Aggiungi il libro a una biblioteca per conservare un segnalibro.
reader-opened-from-own = Aperto da { $library }.
reader-opened-from-named = Aperto da { $library }.
reader-opened-from = Aperto dalla biblioteca { $library }.
reader-opened-at-device-place = Aperto al punto di lettura raggiunto su { $device }.
reader-other-files = { $count ->
    [one] { -brand-name } apre un libro alla volta. L’altro file non è stato aperto. Aprilo separatamente.
    [many] { -brand-name } apre un libro alla volta. Gli altri { $count } di file non sono stati aperti. Aprili uno alla volta.
   *[other] { -brand-name } apre un libro alla volta. Gli altri { $count } file non sono stati aperti. Aprili uno alla volta.
}

reader-pages-left-chapter = { $count ->
    [one] 1 pagina rimanente nel capitolo
    [many] { $shown } di pagine rimanenti nel capitolo
   *[other] { $shown } pagine rimanenti nel capitolo
}
reader-pages-left-chapter-last = Ultima pagina del capitolo
reader-pages-left-book = { $count ->
    [one] 1 pagina rimanente nel libro
    [many] { $shown } di pagine rimanenti nel libro
   *[other] { $shown } pagine rimanenti nel libro
}
reader-private-nothing-saved = Non viene salvato nulla
reader-private-saved-page = Il punto di lettura salvato resta a p. { $page }
reader-private-saved-place = Il punto di lettura salvato resta dov’era
reader-back-to-place = Torna a { $place }

reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · questa pagina
reader-bookmark-here = questa pagina
reader-bookmark-tip-private = Nessun segnalibro nella lettura privata
reader-bookmark-tip-remove = Rimuovi segnalibro · { $shortcut }
reader-bookmark-tip-add = Aggiungi segnalibro · { $shortcut }
reader-full-screen = Schermo intero
reader-full-screen-tip = Schermo intero · { $shortcut }
reader-full-screen-exit = Esci da schermo intero
reader-full-screen-exit-tip = Esci da schermo intero · { $shortcut }
reader-full-screen-spoken = Schermo intero. Le barre sono nascoste. Premi { $shortcut } per uscire dallo schermo intero.
reader-full-screen-left = Schermo intero disattivato.
reader-bookmark-marks-page = Segna la pagina { $page }
reader-bookmarks-empty-private = La lettura privata non salva segnalibri.
reader-bookmarks-empty-place = Premi { $shortcut } per segnare questo punto.
reader-bookmarks-empty-page = Premi { $shortcut } per segnare questa pagina.

reader-contents-page-here = { $page } · sei qui
reader-contents-here = sei qui

reader-find-no-matches = Nessuna corrispondenza
reader-find-position = { $current } di { $count }
reader-find-matches = { $count ->
    [one] 1 corrispondenza
    [many] { $shown } di corrispondenze
   *[other] { $shown } corrispondenze
}
reader-find-count = { $count ->
    [one] 1 corrispondenza · senza distinzione tra maiuscole e minuscole, anche dentro le parole
    [many] { $shown } di corrispondenze · senza distinzione tra maiuscole e minuscole, anche dentro le parole
   *[other] { $shown } corrispondenze · senza distinzione tra maiuscole e minuscole, anche dentro le parole
}
reader-find-place-page = p. { $page }

reader-lookup-download = Scarica { $name }
reader-lookup-stop = Interrompi
reader-lookup-try-again = Riprova
reader-lookup-not-ready = Nessun dizionario è pronto
reader-lookup-downloading = Download di { $name } in corso
reader-lookup-ready = Il dizionario { $name } è pronto
reader-lookup-stop-spoken = Interrompi il download di { $name }
reader-lookup-getting-ready-spoken = Preparazione di { $name } in corso
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows non ha un dizionario proprio.
   *[other] Linux non ha un dizionario proprio.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows non ha un dizionario proprio. { $offer }
   *[other] Linux non ha un dizionario proprio. { $offer }
}
reader-lookup-offer = { $name } funziona offline.
reader-lookup-offer-language = { $name } funziona offline, in { $language }.
reader-lookup-offer-size = { $name } funziona offline: circa { $size }, da scaricare una volta sola.
reader-lookup-offer-language-size = { $name } funziona offline, in { $language }: circa { $size }, da scaricare una volta sola.
reader-lookup-speaking-voice = Lettura in corso, { $voice }
reader-lookup-speaking = Lettura in corso

reader-footnote-title-label = Nota { $label }
reader-footnote-title = Nota
reader-open-away = { $title } non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
reader-open-away-no-title = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
reader-key-selected = { $words }, selezionato
reader-end-of-book = Fine del libro
reader-start-of-book = Inizio del libro
reader-caret-cell = Riga { $row }, colonna { $column }
reader-caret-cell-header = Riga { $row }, colonna { $column }, { $header }
reader-caret-highlight = Evidenziazione in { $colour }
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = Cerca “{ $text }”
reader-find-label = Trova “{ $text }” nel libro

reader-text-size = { $size } pt
reader-spacing-normal = Normale
reader-spacing-custom = Personalizzata
reader-font-failed = Impossibile aggiungere “{ $name }”. { $reason }

reader-private = Lettura privata · non viene salvato nulla
reader-private-spoken = Lettura privata: non viene salvato nulla
reader-back-library = Biblioteca
reader-back-library-tip = Torna alla biblioteca
reader-back-book-tip = Torna al libro
reader-back-book-spoken = Torna a { $title }
reader-back-book-spoken-tip = Chiude questo libro e torna al punto da cui l’hai aperto
reader-aa = Aa
reader-contents = Indice
reader-find = Trova
reader-find-tip = Trova in questo libro { $shortcut }
reader-text = Testo
reader-text-tip = Testo e impaginazione
reader-contents-holds = I capitoli e i segnalibri
reader-text-holds = La dimensione, il colore della pagina, lo stile, il font, la spaziatura e l’impaginazione
reader-keys-spoken = Freccia su e freccia giù leggono una riga. Pagina giù gira la pagina. Tab passa al link o alla nota successiva e A capo lo apre. Maiuscole con un tasto freccia seleziona il testo e { $word } seleziona una parola. { $start } va all’inizio del libro e { $end } va alla fine del libro. { $page } va a una pagina in base al suo numero. { $menu } apre il menu del testo. { $toolbar } va alla barra degli strumenti. { $tab ->
    [highlights] { $highlights } apre le evidenziazioni del libro. F1 ripete questi tasti.
   *[none] F1 ripete questi tasti.
}
reader-previous-page = Pagina precedente
reader-next-page = Pagina successiva
reader-loading = Caricamento…

reader-contents-close = Chiudi
reader-contents-close-spoken = Chiudi il pannello dell’indice
reader-contents-tab = Indice
reader-bookmarks-tab = Segnalibri
reader-contents-no-match = Nessun capitolo ha questo nome
reader-contents-filter-spoken = { $count ->
    [one] 1 capitolo: { $first }. Freccia giù lo raggiunge.
    [many] { $count } di capitoli, il primo: { $first }. Freccia giù li raggiunge.
   *[other] { $count } capitoli, il primo: { $first }. Freccia giù li raggiunge.
}
reader-contents-panel = Indice
reader-contents-tabs = Indice e segnalibri
reader-contents-panel-spoken = Le schede Indice e Segnalibri sono in cima al pannello.
reader-contents-row-page = { $title }, pagina { $page }
reader-contents-row-page-here = { $title }, pagina { $page }, sei qui
reader-contents-row-here = { $title }, sei qui
reader-contents-parts = Parti di { $title }
reader-bookmarks-none = Ancora nessun segnalibro
reader-bookmark-remove-tip = Rimuovi segnalibro
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Tab o { $menu } porta a Rimuovi.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Segnalibro rimosso
reader-bookmark-remove-spoken = Rimuovi segnalibro: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Rimuovi segnalibro: { $title }
reader-bookmark-added = Segnalibro aggiunto
reader-bookmark-added-page = Segnalibro aggiunto a pagina { $page }
reader-bookmark-added-spread = Segnalibro aggiunto all’inizio di pagina { $page }, nella doppia pagina da { $page } a { $last }
reader-bookmarks-none-spoken = Ancora nessun segnalibro. { $line }
reader-highlights-tab = Evidenziazioni
reader-highlights-tab-tip = Evidenziazioni { $shortcut }
reader-contents-panel-highlights = Indice, segnalibri ed evidenziazioni
reader-contents-tabs-highlights = Indice, segnalibri ed evidenziazioni
reader-contents-panel-highlights-spoken = Le schede Indice, Segnalibri ed Evidenziazioni sono in cima al pannello.
reader-highlights-list = Evidenziazioni di questo libro
reader-highlight-row-spoken = Evidenziazione in { $colour }, { $chapter }, pagina { $page }: { $text }
reader-highlight-row-spoken-about = Evidenziazione in { $colour }, { $chapter }, circa pagina { $page }: { $text }
reader-highlight-row-spoken-no-page = Evidenziazione in { $colour }, { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. Nota: { $note }
reader-highlight-row-spoken-note-ended = { $row } Nota: { $note }
reader-highlight-row-keys = Freccia su e freccia giù passano da un’evidenziazione all’altra. A capo mostra l’evidenziazione nella sua pagina, con i suoi colori, la sua nota, Copia ed Elimina.
reader-highlight-row-keys-private = Freccia su e freccia giù passano da un’evidenziazione all’altra. A capo mostra l’evidenziazione nella sua pagina.
reader-highlights-none = Ancora nessuna evidenziazione
reader-highlights-empty-line = Seleziona delle parole nella pagina, poi scegli un colore.
reader-highlights-empty-private = La lettura privata non crea evidenziazioni.
reader-highlights-none-spoken = Ancora nessuna evidenziazione. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] Questa copia non contiene la tua evidenziazione
    [many] Questa copia non contiene i tuoi { $count } di evidenziazioni
   *[other] Questa copia non contiene le tue { $count } evidenziazioni
}
reader-highlights-not-loaded = Impossibile caricare le evidenziazioni
reader-highlights-not-loaded-spoken = Impossibile caricare le evidenziazioni. { $reason }
reader-highlights-try-again = Riprova
reader-highlights-export = Esporta
reader-highlights-open-in-notebook = Apri nel Quaderno

reader-find-previous-tip = Corrispondenza precedente { $shortcut }
reader-find-next-tip = Corrispondenza successiva { $shortcut }
reader-find-done = Fine
reader-back-tip = Torna al punto in cui stavi leggendo { $shortcut }
reader-back-spoken-tip = Torna al punto in cui stavi leggendo
reader-stay-here = Resta qui
reader-stay-spoken-tip = Fa di questa pagina il punto di lettura, dove il libro si aprirà la prossima volta
reader-back-kept = Il punto di lettura resta invariato ({ $place }). Premi Esc, poi Tab, per raggiungere “Torna a { $place }” e “Resta qui” nel piè di pagina.
reader-back-offered = Eri a { $place }. Premi { $shortcut } per tornarci.
reader-stayed = Ora il punto di lettura è qui
reader-find-spoken-match = Corrispondenza { $current } di { $count }: { $context }
reader-find-spoken-position = Corrispondenza { $current } di { $count }
reader-find-spoken-match-keys = { $total ->
    [one] Corrispondenza { $current } di { $count }: { $context }. A capo la mostra nella pagina.
    [many] Corrispondenza { $current } di { $count }: { $context }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
   *[other] Corrispondenza { $current } di { $count }: { $context }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
}
reader-find-spoken-position-keys = { $total ->
    [one] Corrispondenza { $current } di { $count }. A capo la mostra nella pagina.
    [many] Corrispondenza { $current } di { $count }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
   *[other] Corrispondenza { $current } di { $count }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
}
reader-find-spoken-match-keys-ended = { $total ->
    [one] Corrispondenza { $current } di { $count }: { $context } A capo la mostra nella pagina.
    [many] Corrispondenza { $current } di { $count }: { $context } A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
   *[other] Corrispondenza { $current } di { $count }: { $context } A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
}

reader-go-to-page-pages-tip = Vai alla pagina… { $shortcut } · Pagine con questa dimensione del testo
reader-go-to-page-title = Vai alla pagina
reader-go-to-page-field = Pagina
reader-go-to-page-go = Vai

reader-listen = Ascolta
reader-listen-tip = Ascolta · seleziona una parola per iniziare da lì
reader-listen-stop-tip = Interrompi l’ascolto
reader-listen-back-to-voice = Torna alla voce
reader-listen-back-to-voice-tip = Mostra la frase che viene letta
reader-listen-here = Ascolta da qui
reader-listen-here-tip = Ascolta dall’inizio di questa pagina
reader-listen-no-voices = Ancora nessuna voce in { $language }.
reader-listen-close = Chiudi
reader-listen-offer-stop = Interrompi
reader-listen-offer-voices = Voci…
reader-listen-offer-later = Non ora
reader-listen-offer-try-again = Riprova
reader-listen-offer-download = Scarica
reader-listen-pause-tip = Metti in pausa · Spazio
reader-listen-play-tip = Riproduci · Spazio
reader-listen-ended = Fine del libro
reader-listen-started = Ascolto con { $voice }. La barra di riproduzione è sotto la pagina: Tab la raggiunge dopo il numero di pagina.
reader-listen-started-no-voice = Ascolto. La barra di riproduzione è sotto la pagina: Tab la raggiunge dopo il numero di pagina.
reader-listen-chapter = Capitolo: { $title }
reader-listen-previous = Frase precedente
reader-listen-next = Frase successiva
reader-listen-speed = Velocità
reader-listen-voices = Voci…
reader-listen-player = Ascolto
reader-listen-player-chapter-left = Ascolto, { $chapter }, { $left }
reader-listen-player-chapter = Ascolto, { $chapter }
reader-listen-player-left = Ascolto, { $left }
reader-listen-speed-spoken = Velocità, { $speed }
reader-listen-voice-spoken = Voce, { $voice }
reader-listen-voice-menu = Voce
reader-listen-voice-menu-book = La voce che scegli qui diventa la voce di questo libro.
reader-listen-voice-automatic-tip = “Automatica” ha scelto { $voice }: questo libro non ha una voce propria. A capo rende { $voice } la voce di questo libro.
reader-listen-spoken-tip = Legge il libro ad alta voce: con la sua narrazione registrata, se ne ha una, altrimenti con una voce.

reader-lookup-phrases = Locuzioni
reader-lookup-derivatives = Derivati
reader-lookup-origin = Origine
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = Per esempio: { $example }
reader-lookup-spoken-parent = Dalla voce { $headword }:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = In Le mie parole
reader-lookup-save = Salva in Le mie parole
reader-lookup-unsave-tip = Rimuovi da Le mie parole
reader-lookup-looked-up = Hai cercato{ " " }
reader-lookup-no-entry = { $system ->
    [mac] Nessuna voce nei dizionari su questo Mac.
   *[other] Nessuna voce nei dizionari su questo computer.
}
reader-lookup-turn-on-more = Attiva altri dizionari in Dizionario › Impostazioni.
reader-lookup-settings-path = Impostazioni › Lettura › Cerca
reader-lookup-listen-tip = Ascolta da qui
reader-menu-highlight = Evidenzia
reader-menu-add-note = Aggiungi nota
reader-menu-edit-note = Modifica nota
reader-menu-copy = Copia
reader-menu-delete-highlight = Elimina evidenziazione
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } da “{ $start }” a “{ $end }”
reader-menu-spoken-note = { $menu }, con la nota “{ $note }”
reader-menu-spoken-no-note-first = { $target }, nessuna nota: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, nessuna nota, da “{ $start }” a “{ $end }”
reader-menu-target-selection = Selezione
reader-menu-target-highlight = Evidenziazione
reader-menu-target-highlight-colour = Evidenziazione in { $colour }
reader-menu-add-note-colour-spoken = Aggiungi nota o cambia il colore
reader-menu-edit-note-colour-spoken = Modifica nota o cambia il colore
reader-menu-look-up-spoken = Cerca la parola “{ $word }”
reader-menu-no-text = Nessun testo qui. Seleziona il testo con Maiuscole e un tasto freccia, poi premi il tasto menu.
reader-note-placeholder = Scrivi una nota.
reader-find-placeholder = Cerca nel libro
reader-contents-placeholder = Trova un capitolo

reader-highlight-colour = Colore
reader-highlight-popover = Evidenziazione
reader-highlight-popover-spoken = Esc torna alla pagina; l’evidenziazione resta.
reader-highlight-delete = Elimina evidenziazione
reader-highlight-copy = Copia
reader-highlight-add-note = Aggiungi nota
reader-highlight-edit-note = Modifica nota
reader-highlight-edit-note-tip = Modifica nota
reader-note-new-line = { $shortcut } per andare a capo
reader-note-editor-spoken = { $shortcut } per andare a capo. Il colore dell’evidenziazione è prima della nota: premi { $back } due volte.
reader-note-cancel = Annulla
reader-note-save = Salva nota
reader-note-cancel-spoken-tip = Lascia la nota com’era. Un nuovo colore è già conservato.
reader-note-save-spoken-tip = Conserva la nota. Un nuovo colore è già conservato.
reader-note-saved = Nota salvata
reader-highlight-saved-no-note = Evidenziazione salvata senza nota
reader-highlight-colour-saved = Ora l’evidenziazione è in { $colour }
reader-highlight-made = Evidenziazione in { $colour } creata: “{ $text }”
reader-highlight-made-no-text = Evidenziazione in { $colour } creata
reader-highlight-not-saved = L’evidenziazione non è stata salvata. { $reason }
reader-highlight-colour-not-saved = Il colore dell’evidenziazione non è stato salvato. { $reason }
reader-highlight-not-deleted = L’evidenziazione non è stata eliminata. { $reason }
reader-highlight-not-restored = L’evidenziazione non è stata ripristinata. { $reason }
reader-note-not-saved = La nota non è stata salvata. { $reason }
reader-setting-not-saved = L’impostazione non è stata salvata. { $reason }
reader-font-not-removed = Il font non è stato rimosso. { $reason }
reader-bookmark-not-saved = Il segnalibro non è stato salvato. { $reason }
reader-bookmark-not-removed = Il segnalibro non è stato rimosso. { $reason }
reader-word-not-saved = La parola non è stata salvata. { $reason }
reader-word-not-removed = La parola non è stata rimossa. { $reason }
reader-place-not-saved = Il punto di lettura non è stato salvato. { $reason }
reader-chapter-not-loaded = Impossibile caricare il capitolo. { $reason }
reader-word-not-looked-up = La parola non è stata cercata nel dizionario. { $reason }
reader-search-stopped = La ricerca si è interrotta. { $reason }
reader-listen-not-started = L’ascolto non è stato avviato. { $reason }
reader-listen-not-stopped = L’ascolto non è stato interrotto. { $reason }
reader-listen-not-moved = L’ascolto non è passato all’altro punto. { $reason }
reader-listen-voice-not-changed = La voce non è stata modificata. { $reason }
reader-listen-not-followed = La pagina non ha seguito la voce. { $reason }
reader-selection-add-note = Aggiungi nota
reader-selection-private = Nessuna evidenziazione nella lettura privata
reader-selection-copy-tip = Copia { $shortcut }
reader-selection-find = Trova nel libro
reader-selection-look-up = Cerca · o tieni premuta una parola
reader-selection-listen = Ascolta da qui
reader-footnote-go-to-note = Vai alla nota
reader-picture-title = Immagine
reader-picture-opens = Apre l’immagine in tutta la finestra
reader-picture-back = Torna alla pagina
reader-picture-back-tip = Torna alla pagina · Esc
reader-picture-fit = Torna alla vista adattata · { $shortcut }
reader-picture-keys = Esc torna alla pagina. { $larger } ingrandisce l’immagine e i tasti freccia la spostano.
reader-notes-heading = Note
reader-text-font = Font
reader-text-spacing = Spaziatura
reader-text-layout = Impaginazione
reader-text-add-font-prompt = Aggiungi
reader-text-remove-font = Rimuovi font
reader-text-add-font = Aggiungi font…
reader-text-font-missing = Non presente su questo computer
reader-text-smaller = Testo più piccolo
reader-text-larger = Testo più grande
reader-text-page-colour = Colore della pagina
reader-text-choice-place-spoken = { $index } di { $count }
reader-text-page-app-tip = Segue l’aspetto chiaro o scuro dell’app
reader-text-customize-row = Personalizza
reader-text-customize-title = Personalizza
reader-text-customize-spoken = Personalizza, font { $font }, vista { $view }
reader-text-customize-tip = Apre il font, la spaziatura e l’impaginazione.
reader-text-page = Pagina
reader-text-style = Stile
reader-text-fonts-note = Atkinson è pensato per l’ipovisione. Lexend è pensato per una lettura più facile.
reader-text-font-low-vision-spoken = Pensato per l’ipovisione, { $index } di { $count }
reader-text-font-easier-reading-spoken = Pensato per una lettura più facile, { $index } di { $count }
reader-text-page-app-spoken = Segue il tema dell’app, chiaro o scuro, { $index } di { $count }
reader-text-line = Interlinea
reader-text-letters = Lettere
reader-text-words = Parole
reader-text-line-spoken = Interlinea
reader-text-letters-spoken = Spaziatura delle lettere
reader-text-words-spoken = Spaziatura delle parole
reader-text-view = Vista
reader-text-margins = Margini
reader-text-page-turn = Cambio pagina
reader-text-turn-spoken = Cambio pagina, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = Con Meno movimento attivo, le pagine cambiano in dissolvenza.
reader-text-back = Testo
reader-text-back-spoken = Torna a Testo e impaginazione
reader-text-reset-to-style = Ripristina { $style }
reader-text-applies = { $system ->
    [mac] Si applica a ogni libro su questo Mac.
   *[other] Si applica a ogni libro su questo computer.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personalizza: il font, la spaziatura e l’impaginazione. Si applica a ogni libro su questo Mac.
   *[other] Personalizza: il font, la spaziatura e l’impaginazione. Si applica a ogni libro su questo computer.
}
reader-opening = Apertura del libro
reader-file-not-in-library = Fuori dalla biblioteca
reader-file-not-in-library-tip = Non viene salvato nulla finché il libro non è in una biblioteca
reader-add-menu-heading = Aggiungi a
reader-notice-dismiss = Chiudi

reader-toc-section = Sezione { $number }
