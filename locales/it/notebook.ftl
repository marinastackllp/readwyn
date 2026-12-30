notebook-format-markdown = Markdown
notebook-format-plain-text = Testo semplice
notebook-export-file = { $title } - Evidenziazioni.{ $extension }
notebook-untitled = Senza titolo
notebook-word-in-book = , in { $title }

notebook-title = Quaderno
notebook-tab-highlights = Evidenziazioni
notebook-tab-words = Le mie parole
notebook-search-highlights = Cerca evidenziazioni e note
notebook-search-words = Cerca nelle mie parole
notebook-export = Esporta
notebook-exported = Esportato.
notebook-exported-file = “{ $file }” esportato.
notebook-show-in-folder = { $system ->
    [mac] Mostra nel Finder
    [windows] Mostra in Esplora file
   *[other] Mostra nella cartella
}
notebook-exported-spoken = File “{ $file }” salvato in { $folder }.
notebook-export-chooser-opens = Apertura del selettore di file in { $folder }…
notebook-could-not-save = Il file non è stato salvato. Scegli un’altra cartella, poi riprova.
notebook-copy-all-highlights = Copia tutto
notebook-open-book = Apri libro
notebook-opening-book = Apertura del libro
notebook-not-offline = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.

notebook-book-line = { $highlights ->
    [one] 1 evidenziazione
    [many] { $highlights } di evidenziazioni
   *[other] { $highlights } evidenziazioni
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 evidenziazione
    [many] { $highlights } di evidenziazioni
   *[other] { $highlights } evidenziazioni
} · { $notes ->
    [one] 1 nota
    [many] { $notes } di note
   *[other] { $notes } note
}
notebook-chip-all = { $count ->
    [one] Tutte 1
    [many] Tutte e { $count }
   *[other] Tutte e { $count }
}
notebook-source-this-mac = { $system ->
    [mac] questo Mac
   *[other] questo computer
}
notebook-from-a-kobo = un { $maker }
notebook-unplaced = { $system ->
    [mac] Queste evidenziazioni provengono da { $from }. La copia su questo Mac è un’altra edizione e non contiene il loro testo, quindi non hanno né pagina né contesto. Restano nel Quaderno e sul dispositivo.
   *[other] Queste evidenziazioni provengono da { $from }. La copia su questo computer è un’altra edizione e non contiene il loro testo, quindi non hanno né pagina né contesto. Restano nel Quaderno e sul dispositivo.
}
notebook-unplaced-tolino = Queste evidenziazioni vengono da un Tolino. Il file notes.txt non indica una posizione nel libro e il loro testo evidenziato non compare esattamente una volta nel libro, quindi non hanno né pagina né contesto. Restano nel Quaderno.
notebook-matches = { $count ->
    [one] 1 corrispondenza
    [many] { $count } di corrispondenze
   *[other] { $count } corrispondenze
}
notebook-no-hits = Nessuna evidenziazione o nota contiene “{ $query }”.
notebook-no-highlights-yet = Ancora nessuna evidenziazione. Evidenzia nel lettore o sincronizza un dispositivo.
notebook-loading = Caricamento…
notebook-highlights-not-loaded = Impossibile caricare le evidenziazioni
notebook-try-again = Riprova
notebook-highlight-spoken = Evidenziazione in { $colour }
notebook-highlight-spoken-page = Evidenziazione in { $colour }, { $page }
notebook-highlight-spoken-note = { $highlight }. Nota: { $note }
notebook-page-spoken = pagina { $page }
notebook-page-estimated-spoken = circa pagina { $page }
notebook-percent-spoken = posizione: circa { $percent }%
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Freccia su e freccia giù passano da un’evidenziazione all’altra e A capo porta alle sue azioni.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: “{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] Esporta 1 evidenziazione
    [many] Esporta { $count } di evidenziazioni
   *[other] Esporta { $count } evidenziazioni
}
notebook-highlight-colour = Colore: { $colour }
notebook-colour-menu = Colore
notebook-book-first-row = { $highlight } Maiuscole+Tab porta ad Apri nel Quaderno, Esporta e Copia tutto.

notebook-words = { $count ->
    [one] 1 parola
    [many] { $count } di parole
   *[other] { $count } parole
}
notebook-all-words = { $count ->
    [one] 1 parola
    [many] { $count } di parole
   *[other] { $count } parole
} · tutte le biblioteche
notebook-all-books = Tutti i libri
notebook-words-loading = Caricamento…
notebook-words-not-loaded = Impossibile caricare le parole
notebook-no-words-yet = Ancora nessuna parola
notebook-no-words-help = Tieni premuta una parola nel lettore per cercarla, poi salvala in Le mie parole.
notebook-no-words-help-sync = Tieni premuta una parola nel lettore per cercarla, poi salvala in Le mie parole. Le parole salvate su un Kobo o un Kindle arrivano con una sincronizzazione: rivedi Dispositivo → { -brand-name } nella pagina Sincronizzazione.
notebook-go-to-sync = Vai a Sincronizzazione
notebook-no-words-hold = Nessuna parola contiene “{ $query }”.
notebook-words-order = Prima le più recenti · fai clic su una parola per vederne la voce completa
notebook-copy-all-words = Copia tutto
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] Nessuna voce nei dizionari su questo Mac.
   *[other] Nessuna voce nei dizionari su questo computer.
}
notebook-no-dictionary = Nessun dizionario è pronto. Scaricane uno in Impostazioni › Lettura › Cerca.
notebook-remove-words = { $count ->
    [0] Rimuovi
    [one] Rimuovi
    [many] Rimuovi { $count } di parole
   *[other] Rimuovi { $count } parole
}
notebook-remove-words-name = { $count ->
    [0] Rimuovi { $word }
    [one] Rimuovi { $word }
    [many] Rimuovi { $count } di parole di { $word }
   *[other] Rimuovi { $count } parole di { $word }
}
notebook-word-remove-keys = Tab porta a { $remove }.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] Hai rimosso { $word } da Le mie parole.
    [many] Hai rimosso { $count } di parole di { $word } da Le mie parole.
   *[other] Hai rimosso { $count } parole di { $word } da Le mie parole.
}
notebook-not-exported = Le evidenziazioni non sono state esportate. { $reason }
notebook-word-not-spoken = La parola non è stata pronunciata. { $reason }
notebook-words-not-loaded-reason = Impossibile caricare le parole. { $reason }
