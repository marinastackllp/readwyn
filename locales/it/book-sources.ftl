book-sources-back = Torna alla biblioteca
book-sources-about = Libri classici in edizioni realizzate da Readwyn. { $free }
book-sources-free = I libri sono gratuiti.
book-sources-count = { $count ->
    [one] 1 libro · { $size }
    [many] { $shown } di libri · { $size }
   *[other] { $shown } libri · { $size }
}
book-sources-count-owned = { $line } · { $owned } nella biblioteca { $library }
book-sources-count-genre = { $count ->
    [one] { $shown } di 1 libro · { $size }
    [many] { $shown } di { $all } di libri · { $size }
   *[other] { $shown } di { $all } libri · { $size }
}
book-sources-genre = Genere: { $genre }
book-sources-genre-all = Tutti
book-sources-genre-menu-spoken = Genere
book-sources-download-all = Scarica tutto…
book-sources-download-genre = { $count ->
    [one] Scarica 1 libro…
    [many] Scarica { $shown } di libri…
   *[other] Scarica { $shown } libri…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } di 1 libro
    [many] { $shown } di { $all } di libri
   *[other] { $shown } di { $all } libri
}
book-sources-books-spoken = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
book-sources-loading = Caricamento…
book-sources-cancelled = Download annullato

book-sources-download = Scarica
book-sources-read = Leggi
book-sources-try-again = Riprova
book-sources-skip = Non scaricare
book-sources-stop = Interrompi
book-sources-continue = Continua
book-sources-open = Apri
book-sources-select = Seleziona
book-sources-deselect = Deseleziona
book-sources-not-downloaded = Non scaricato
book-sources-in-library = Nella biblioteca { $library }
book-sources-download-spoken = Scarica { $title }
book-sources-download-size-spoken = Scarica { $title }, { $size }
book-sources-read-spoken = Leggi { $title }
book-sources-try-again-spoken = Riprova a scaricare { $title }
book-sources-skip-spoken = Non scaricare { $title }
book-sources-stop-spoken = Interrompi il download
book-sources-continue-spoken = Continua il download
book-sources-menu-spoken = Altre azioni per { $title }
book-sources-owned-state = nella biblioteca { $library }
book-sources-waits-state = in attesa
book-sources-downloading-state = download in corso
book-sources-failed-state = non scaricato

book-sources-selected = { $count ->
    [one] 1 libro selezionato
    [many] { $shown } di libri selezionati
   *[other] { $shown } libri selezionati
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, nella biblioteca { $library }
    [many] { $selected }, tutti nella biblioteca { $library }
   *[other] { $selected }, tutti nella biblioteca { $library }
}
book-sources-selected-nothing = { $selected }, niente altro da scaricare
book-sources-download-size = Scarica · { $size }
book-sources-download-some = { $count ->
    [one] Scarica 1 libro · { $size }
    [many] Scarica { $shown } di libri · { $size }
   *[other] Scarica { $shown } libri · { $size }
}

book-sources-ask-title = { $count ->
    [one] Vuoi scaricare 1 libro?
    [many] Vuoi scaricare { $shown } di libri?
   *[other] Vuoi scaricare { $shown } libri?
}
book-sources-ask-size = { $count ->
    [one] Il download è di { $size }. Il libro viene aggiunto alla biblioteca { $library } appena arriva.
    [many] Il download è di { $size }. Ogni libro viene aggiunto alla biblioteca { $library } appena arriva.
   *[other] Il download è di { $size }. Ogni libro viene aggiunto alla biblioteca { $library } appena arriva.
}
book-sources-ask-owned = { $count ->
    [one] Il libro che hai già resta com’è.
    [many] I libri che hai già ({ $shown }) restano come sono.
   *[other] I libri che hai già ({ $shown }) restano come sono.
}
book-sources-ask-download = { $count ->
    [one] Scarica 1 libro
    [many] Scarica { $shown } di libri
   *[other] Scarica { $shown } libri
}
book-sources-ask-cancel = Annulla

book-sources-empty = Ancora nessun libro
book-sources-empty-line = I primi libri arriveranno presto.
book-sources-offline = Nessuna connessione
book-sources-offline-line = Questo è l’elenco del giorno { $date }. Per scaricare un libro, collegati a internet.
book-sources-offline-line-no-date = Questo è l’ultimo elenco ricevuto. Per scaricare un libro, collegati a internet.
book-sources-old-list = Impossibile caricare il nuovo elenco
book-sources-old-list-line = Questo è l’elenco del giorno { $date }. Riprova più tardi.
book-sources-old-list-line-no-date = Questo è l’ultimo elenco ricevuto. Riprova più tardi.
book-sources-no-list = Impossibile caricare i libri
book-sources-no-list-offline = Controlla la connessione a internet.
book-sources-no-list-line = Il server non ha fornito l’elenco. Riprova più tardi.
book-sources-list-try-again = Riprova

book-sources-translators = Traduzione di { $names }
book-sources-words = { $count ->
    [one] 1 parola
    [many] { $shown } di parole
   *[other] { $shown } parole
}
book-sources-year-bc = { $year } a.C.
book-sources-genres = Generi
book-sources-more = Altro
book-sources-less = Meno

book-sources-running = { $count ->
    [one] Download del libro { $place } di 1
    [many] Download del libro { $place } di { $shown }
   *[other] Download del libro { $place } di { $shown }
}
book-sources-running-to = { $count ->
    [one] Download del libro { $place } di 1 per la biblioteca { $library }
    [many] Download del libro { $place } di { $shown } per la biblioteca { $library }
   *[other] Download del libro { $place } di { $shown } per la biblioteca { $library }
}
book-sources-running-one = Download di { $title } in corso
book-sources-running-now = · ora: { $title }
book-sources-bytes = { $done } di { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = tempo rimanente: circa { $minutes } min
book-sources-left-hours = tempo rimanente: circa { $hours } h
book-sources-left-alone-minutes = Tempo rimanente: circa { $minutes } min
book-sources-left-alone-hours = Tempo rimanente: circa { $hours } h
book-sources-bytes-failed = { $count ->
    [one] { $shown } non scaricato · { $line }
    [many] { $shown } non scaricati · { $line }
   *[other] { $shown } non scaricati · { $line }
}

book-sources-stopped = Il download si è interrotto
book-sources-stopped-disk-full = Il download si è interrotto: il disco è pieno.
book-sources-stopped-disk-error = Il download si è interrotto: Readwyn non riesce a scrivere sul disco.
book-sources-stopped-library = Il download si è interrotto: impossibile raggiungere { $computer }.
book-sources-stopped-library-here = Il download si è interrotto: impossibile aprire la biblioteca { $library }.
book-sources-stopped-network = Il download si è interrotto: la connessione è andata persa.
book-sources-stopped-library-full = Il download si è interrotto: { $computer } ha quasi esaurito lo spazio.
book-sources-stopped-access = Il download si è interrotto: per aggiungere libri ti serve l’accesso Amministratore a { $computer }.
book-sources-stopped-gone = Il download si è interrotto: la biblioteca { $library } non esiste più.
book-sources-reason-disk-full = Il disco è pieno.
book-sources-reason-disk-error = Readwyn non riesce a scrivere sul disco.
book-sources-reason-library = Impossibile raggiungere { $computer }.
book-sources-reason-library-here = Impossibile aprire la biblioteca { $library }.
book-sources-reason-network = La connessione è andata persa.
book-sources-reason-library-full = { $computer } ha quasi esaurito lo spazio.
book-sources-reason-access = Per aggiungere libri ti serve l’accesso Amministratore a { $computer }.
book-sources-reason-gone = La biblioteca { $library } non esiste più.
book-sources-step-space = Libera spazio sul disco.
book-sources-step-space-there = Libera spazio lì.
book-sources-arrived = { $count ->
    [one] La biblioteca { $library } contiene { $added } di 1 libro.
    [many] La biblioteca { $library } contiene { $added } di { $shown } di libri.
   *[other] La biblioteca { $library } contiene { $added } di { $shown } libri.
}
book-sources-arrived-somewhere = { $count ->
    [one] Libro scaricato: { $added } di 1.
    [many] Libri scaricati: { $added } di { $shown }.
   *[other] Libri scaricati: { $added } di { $shown }.
}
book-sources-arrived-one = { $title } non è ancora nella biblioteca { $library }.
book-sources-wait = { $count ->
    [one] 1 libro in attesa.
    [many] { $shown } di libri in attesa.
   *[other] { $shown } libri in attesa.
}
book-sources-wait-for = { $count ->
    [one] 1 libro in attesa per la biblioteca { $library }.
    [many] { $shown } di libri in attesa per la biblioteca { $library }.
   *[other] { $shown } libri in attesa per la biblioteca { $library }.
}
book-sources-lost = { $count ->
    [one] 1 libro non è stato scaricato.
    [many] { $shown } di libri non sono stati scaricati.
   *[other] { $shown } libri non sono stati scaricati.
}
book-sources-cancel = Annulla download

book-sources-failed = { $count ->
    [one] Libro non scaricato: { $failed } di 1
    [many] Libri non scaricati: { $failed } di { $shown }
   *[other] Libri non scaricati: { $failed } di { $shown }
}
book-sources-failed-all = { $count ->
    [one] Il libro non è stato scaricato
    [many] Nessun libro su { $shown } è stato scaricato
   *[other] Nessun libro su { $shown } è stato scaricato
}
book-sources-failed-one = { $title } non è stato scaricato
book-sources-fault-damaged = { $title }: il file è arrivato danneggiato.
book-sources-fault-missing = { $title }: il server non ha il file.
book-sources-fault-refused = { $title }: la biblioteca { $library } non ha accettato il file.
book-sources-fault-gone = { $title }: la biblioteca { $library } non esiste più.
book-sources-fault-access = { $title }: per aggiungere libri ti serve l’accesso Amministratore a { $computer }.
book-sources-fault-alone-damaged = Il file è arrivato danneggiato.
book-sources-fault-alone-missing = Il server non ha il file.
book-sources-fault-alone-refused = La biblioteca { $library } non ha accettato il file.
book-sources-fault-alone-gone = La biblioteca { $library } non esiste più.
book-sources-fault-alone-access = Per aggiungere libri ti serve l’accesso Amministratore a { $computer }.
book-sources-others = { $count ->
    [one] L’altro libro è nella biblioteca { $library }.
    [many] Gli altri { $shown } di libri sono nella biblioteca { $library }.
   *[other] Gli altri { $shown } libri sono nella biblioteca { $library }.
}
book-sources-others-somewhere = { $count ->
    [one] L’altro libro è stato scaricato.
    [many] Gli altri { $shown } di libri sono stati scaricati.
   *[other] Gli altri { $shown } libri sono stati scaricati.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Riprova a scaricare 1 libro
    [many] Riprova a scaricare { $shown } di libri
   *[other] Riprova a scaricare { $shown } libri
}

book-sources-card = Download di libri in corso
book-sources-card-one = Download di un libro in corso
book-sources-card-place = { $place } di { $count }
book-sources-card-place-to = { $place } di { $count } per la biblioteca { $library }
book-sources-card-opens = Apre { $source }.
book-sources-show = Mostra
book-sources-show-spoken = Mostra il download in { $source }
book-sources-rail-spoken = Il download si è interrotto

book-sources-added = { $count ->
    [one] 1 libro aggiunto alla biblioteca { $library }.
    [many] { $shown } di libri aggiunti alla biblioteca { $library }.
   *[other] { $shown } libri aggiunti alla biblioteca { $library }.
}
book-sources-added-failed = { $count ->
    [one] 1 libro non è stato scaricato.
    [many] { $shown } di libri non sono stati scaricati.
   *[other] { $shown } libri non sono stati scaricati.
}
book-sources-added-none = { $count ->
    [one] Il libro non è stato scaricato.
    [many] Nessun libro su { $shown } è stato scaricato.
   *[other] Nessun libro su { $shown } è stato scaricato.
}
book-sources-added-one-failed = { $title } non è stato scaricato.

book-sources-waits-for = { $count ->
    [one] In attesa dopo un altro libro
    [many] In attesa dopo altri { $shown } di libri
   *[other] In attesa dopo altri { $shown } libri
}
book-sources-not-loaded = Impossibile caricare la pagina. { $reason }
book-sources-queue-not-changed = I download non sono stati modificati. { $reason }
book-sources-queue-not-loaded = { -brand-name } non ha potuto controllare i download. { $reason }
