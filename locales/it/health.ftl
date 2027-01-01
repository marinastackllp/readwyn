health-match-same-file = Stesso file
health-match-same-edition = Stessa edizione
health-match-same-text = Stesso testo
health-match-other-edition = Stesso libro, altra edizione
health-group-details = Dettagli
health-group-series = Serie
health-group-names = Nomi
health-group-files = File
health-check-missing-details = Dettagli mancanti
health-check-small-cover = Copertina piccola
health-check-invalid-isbn = ISBN non valido
health-check-series-gap = Lacuna in una serie
health-check-series-same-number = Stesso numero due volte
health-check-series-order = Ordine della serie
health-check-series-in-title = Serie nel titolo
health-check-case = Uso delle maiuscole
health-check-author-spellings = Un autore, due grafie
health-check-did-not-convert = Conversione non riuscita
health-check-partly-converted = Convertito in parte
health-check-broken-epub = EPUB danneggiato
health-check-drm = DRM
health-about-missing-details = Questi libri non hanno un valore in un campo che conta.
health-about-small-cover = La copertina è alta meno di 870 pixel.
health-about-invalid-isbn = L’ISBN ha la lunghezza sbagliata, una cifra di controllo sbagliata o un numero che nessun libro ha.
health-about-series-gap = La biblioteca ha libri della serie prima e dopo un numero mancante.
health-about-series-same-number = Due libri di una serie hanno lo stesso numero.
health-about-series-order = L’ordine dei numeri della serie è diverso dall’ordine delle date di pubblicazione.
health-about-series-in-title = Il libro non ha una serie e il suo titolo contiene informazioni sulla serie.
health-about-case = Un titolo o un autore è tutto in maiuscole o tutto in minuscole.
health-about-author-spellings = Due nomi di autore sono uguali dopo la normalizzazione.
health-about-did-not-convert = Un file non è stato convertito. Una versione più recente del convertitore riprova la conversione.
health-about-converted-in-part = Un file convertito in parte: il convertitore ha escluso una parte del libro. Una versione più recente del convertitore riprova la conversione.
health-about-broken-epub = Il manifest e i file dell’EPUB non corrispondono, oppure un link dell’indice non punta a niente.
health-about-drm = L’EPUB ha un file crittografato che non è un font offuscato.
health-field-cover = Copertina
health-field-description = Descrizione
health-field-isbn = ISBN
health-field-publisher = Editore
health-field-published = Pubblicazione
health-field-language = Lingua
health-field-genre = Genere
health-field-pages = Pagine
health-missing-cover = copertina
health-missing-description = descrizione
health-missing-isbn = ISBN
health-missing-publisher = editore
health-missing-published = data di pubblicazione
health-missing-language = lingua
health-missing-genre = genere
health-missing-pages = numero di pagine
health-fix-title = Titolo
health-fix-authors = Autore
health-fix-series = Serie

health-panel-fix-case = Correggi maiuscole…
health-panel-use-one-name = Usa un solo nome…
health-panel-move-to-series = Sposta nella serie…
health-panel-from-the-kept-book = Dal libro conservato
health-panel-from-the-other-book = Dall’altro libro
health-panel-kept-book-has = · il libro conservato lo ha
health-panel-comes-from-another-book = · arriva da un altro libro
health-panel-comes-from-other-book = · arriva dall’altro libro

health-rules-formats = Formati
health-rules-size = Dimensione
health-rules-added = Aggiunto
health-rules-status = Stato
health-rules-highlights = Evidenziazioni
health-rules-shelves = Scaffali
health-rules-no-books-look-like-same = Nessun libro sembra un duplicato di un altro.
health-rules-these-books-look-like-same = Questi libri sembrano lo stesso libro. Combinali in uno solo o segnali come non duplicati.
health-rules-nothing-to-fix = Niente da correggere.
health-rules-nothing-found-so-far = Nessun risultato nei file letti finora.
health-rules-marked-not-duplicates = Segnati come non duplicati.
health-rules-hide-ignored = Nascondi ignorati
health-rules-no-taller-cover-open-library = Nessuna copertina più alta su Open Library o Google Books. Questo libro esce dal controllo Copertina piccola finché la copertina non cambia.
health-rules-fetch-metadata = Recupera dettagli
health-rules-fetch-a-cover = Recupera una copertina
health-rules-edit-details = Modifica dettagli
health-rules-fix-case = Correggi maiuscole…
health-rules-move-to-series = Sposta nella serie…
health-rules-fix-case-2 = Correggi maiuscole
health-rules-each-title-author-capitals-lower = Ogni titolo e ogni autore tutto in maiuscole o tutto in minuscole riceve le maiuscole di un titolo. Spunta cosa cambiare. Non cambia nulla finché non salvi.
health-rules-use-one-name = Usa un solo nome
health-rules-these-are-two-spellings-one = Queste sono due grafie di un solo autore. Scegli il nome da dare a tutti i libri.
health-rules-move-to-series-2 = Sposta nella serie
health-rules-series-information-moves-from-title = Le informazioni sulla serie passano dal titolo alla serie. Spunta cosa cambiare. Non cambia nulla finché non salvi.
health-rules-save = Salva
health-rules-reads = Letture
health-rules-identifiers = Identificativi
health-rules-reading-data = Dati di lettura
health-rules-data-status = Stato
health-rules-data-progress = Avanzamento
health-rules-data-rating = Valutazione
health-rules-data-review = Recensione
health-rules-data-bookmarks = Segnalibri
health-rules-data-time-read = Tempo di lettura
health-rules-goodreads = Goodreads
health-rules-open-library = Open Library
health-rules-google-books = Google Books
health-rules-choose-what-do-file = Scegli cosa fare con questo file.
health-rules-choose-what-do-each-these = Scegli cosa fare con ciascuno di questi file.
health-rules-done = Fine
health-rules-add-to-that-book = Aggiungi a quel libro
health-rules-add-as-new-book = Aggiungi come nuovo libro
health-rules-skip = Salta

health-fetch-fetch-missing-details = Recupera dettagli mancanti…
health-fetch-selection-line = Da Open Library e Google Books
health-fetch-blocked-elsewhere = { $kind ->
    [covers] La biblioteca “{ $library }” sta cercando copertine migliori. Si esegue una sola ricerca alla volta: attendi che finisca.
   *[details] La biblioteca “{ $library }” sta recuperando i dettagli mancanti. Si esegue una sola ricerca alla volta: attendi che finisca.
}
health-fetch-replace-title = { $kind ->
    [covers] Vuoi sostituire le copertine che non hai rivisto?
   *[details] Vuoi sostituire i dettagli che non hai rivisto?
}
health-fetch-replace-text = { $kind ->
    [covers] { $count ->
        [one] L’ultima ricerca ha trovato 1 copertina migliore che non è ancora nella biblioteca. Se cerchi di nuovo, non potrai più rivederla.
        [many] L’ultima ricerca ha trovato { $shown } di copertine migliori che non sono ancora nella biblioteca. Se cerchi di nuovo, non potrai più rivederle.
       *[other] L’ultima ricerca ha trovato { $shown } copertine migliori che non sono ancora nella biblioteca. Se cerchi di nuovo, non potrai più rivederle.
    }
   *[details] { $count ->
        [one] L’ultima ricerca ha trovato 1 dettaglio mancante che non è ancora nella biblioteca. Se cerchi di nuovo, non potrai più rivederlo.
        [many] L’ultima ricerca ha trovato { $shown } di dettagli mancanti che non sono ancora nella biblioteca. Se cerchi di nuovo, non potrai più rivederli.
       *[other] L’ultima ricerca ha trovato { $shown } dettagli mancanti che non sono ancora nella biblioteca. Se cerchi di nuovo, non potrai più rivederli.
    }
}
health-fetch-replace-search = Cerca di nuovo
health-fetch-replace-cancel = Annulla
health-fetch-search-details-stopped-error = La ricerca dei dettagli si è interrotta prima della fine. Avviala di nuovo.
health-fetch-starting-search-covers = Avvio della ricerca delle copertine
health-fetch-starting-search-details = Avvio della ricerca dei dettagli
health-fetch-open-library-asks-one-request = Open Library accetta una richiesta al secondo, quindi ci vuole un po’. Non cambia nulla finché non rivedi i dettagli.
health-fetch-nothing-changes-until-you-review = Non cambia nulla finché non li rivedi.
health-fetch-none-nothing-changed = Nella biblioteca non è cambiato nulla.
health-fetch-page-count = Numero di pagine
health-fetch-genres = Generi
health-fetch-published-date = Data di pubblicazione
health-fetch-no-source-knows-book = Nessuna fonte conosce questo libro.
health-fetch-no-source-has-missing-fields = Nessuna fonte ha i campi mancanti.
health-fetch-save-details = Salva dettagli

health-screen-saving = Salvataggio in corso
health-screen-merging = Combinazione in corso
health-screen-fetching-a-cover = Recupero di una copertina
health-screen-adding-books = Aggiunta dei libri
health-screen-duplicates = Duplicati
health-screen-checks = Controlli
health-screen-library-health = Pulizia
health-screen-loading = Caricamento…
health-screen-fields-that-count = Campi che contano
health-screen-ignore-for-this-book = Ignora per questo libro
health-screen-show-again = Mostra di nuovo
health-screen-undo = Annulla modifica
health-screen-both-books-have-one-choose = · entrambi i libri ne hanno uno. Scegli il file da conservare.
health-screen-files = File
health-screen-the-kept-book-gets = Il libro conservato riceve
health-screen-no-reading-data-other-books = Nessun dato di lettura degli altri libri: solo i loro file.
health-screen-status-progress-rating-review-kept = Lo stato, l’avanzamento, la valutazione e la recensione del libro conservato restano.
health-rules-status-rating-review-kept = Lo stato, la valutazione e la recensione del libro conservato restano.
health-screen-progress = Avanzamento
health-rules-choose-progress = Il libro conservato è al { $percent } e un altro libro è più avanti. Scegli l’avanzamento da conservare.
health-rules-progress-of-a-book = Avanzamento: { $percent }
health-screen-compaction-frees-files-removed-book = I file del libro rimosso vengono eliminati dal disco quando fai clic su Libera spazio in Impostazioni › Biblioteche.
health-screen-cancel = Annulla
health-screen-merge = Combina
health-screen-nothing-to-change = Niente da cambiare.
health-screen-skip-all = Salta tutto
health-screen-not-duplicates = Non sono duplicati
health-screen-merge-2 = Combina copie…
health-screen-keep-this-book = Conserva questo libro

health-fetch-saving-the-details = Salvataggio dei dettagli
health-fetch-review-details = Rivedi i dettagli
health-fetch-stop = Interrompi
health-fetch-review-the-missing-details = Rivedi i dettagli mancanti

health-rules-merged = Hai combinato le copie di “{ $title }”.
health-rules-saved-changes = { $count ->
    [one] 1 modifica salvata.
    [many] { $count } di modifiche salvate.
   *[other] { $count } modifiche salvate.
}
health-rules-added-books = { $books ->
    [one] 1 libro aggiunto.
    [many] { $books } di libri aggiunti.
   *[other] { $books } libri aggiunti.
}
health-rules-added-files = { $files ->
    [one] 1 file aggiunto al suo libro.
    [many] { $files } di file aggiunti ai loro libri.
   *[other] { $files } file aggiunti ai loro libri.
}
health-rules-added-files-to = { $files ->
    [one] 1 file aggiunto al suo libro nella biblioteca { $library }.
    [many] { $files } di file aggiunti ai loro libri nella biblioteca { $library }.
   *[other] { $files } file aggiunti ai loro libri nella biblioteca { $library }.
}
health-rules-added-books-and-files = { $books ->
    [one] 1 libro aggiunto
    [many] { $books } di libri aggiunti
   *[other] { $books } libri aggiunti
}, { $files ->
    [one] 1 file aggiunto al suo libro
    [many] { $files } di file aggiunti ai loro libri
   *[other] { $files } file aggiunti ai loro libri
}.
health-rules-reading-percent = In lettura · { $percent }%
health-rules-duplicates-first = Questi libri sembrano lo stesso libro. Combinali in uno solo o segnali come non duplicati. Sono mostrati i primi { $shown } gruppi su { $total }.
health-rules-books-no-value = { $count ->
    [one] 1 libro non ha un valore in un campo che conta.
    [many] { $shown } di libri non hanno un valore in un campo che conta.
   *[other] { $shown } libri non hanno un valore in un campo che conta.
}
health-rules-findings = { $count ->
    [one] 1 risultato.
    [many] { $shown } di risultati.
   *[other] { $shown } risultati.
}
health-rules-ignored = Ignorati: { $shown }.
health-rules-show-ignored = Mostra ignorati: { $shown }
health-rules-no-taller-covers = { $count ->
    [one] 1 libro non ha una copertina più alta.
    [many] { $shown } di libri non hanno una copertina più alta.
   *[other] { $shown } libri non hanno una copertina più alta.
}
health-rules-first-show = Sono mostrati i primi { $shown }.
health-rules-save-changes = { $count ->
    [one] Salva 1 modifica
    [many] Salva { $count } di modifiche
   *[other] Salva { $count } modifiche
}
health-rules-merge-title = Combina { $count } copie
health-rules-merge-line = { $title } · { $strength }. Scegli il libro da conservare. Riceve i file e i dati di lettura { $others ->
    [one] dell’altro libro, che viene rimosso
    [many] degli altri libri, che vengono rimossi
   *[other] degli altri libri, che vengono rimossi
}.
health-rules-reads-count = { $count ->
    [one] 1 lettura
    [many] { $count } di letture
   *[other] { $count } letture
}
health-rules-highlights-count = { $count ->
    [one] 1 evidenziazione o nota
    [many] { $count } di evidenziazioni e note
   *[other] { $count } evidenziazioni e note
}
health-rules-file-added = { $size } · aggiunto il giorno { $date }
health-rules-review-title = { $count ->
    [one] 1 libro sembra un libro che hai già
    [many] { $count } di libri sembrano libri che hai già
   *[other] { $count } libri sembrano libri che hai già
}
health-rules-others-in = { $count ->
    [one] 1 altro libro è stato aggiunto alla biblioteca. { $each }
    [many] Altri { $count } di libri sono stati aggiunti alla biblioteca. { $each }
   *[other] Altri { $count } libri sono stati aggiunti alla biblioteca. { $each }
}
health-rules-review-library = { $count ->
    [one] Questo file è per la biblioteca { $library }.
    [many] Questi file sono per la biblioteca { $library }.
   *[other] Questi file sono per la biblioteca { $library }.
}
health-rules-review-summary = { $adds } da aggiungere · { $skips } da saltare
health-rules-add-files = { $count ->
    [one] Aggiungi 1 file
    [many] Aggiungi { $count } di file
   *[other] Aggiungi { $count } file
}
health-rules-match-format = · { $format } · sembra un libro che hai già:
health-rules-match-authors = di { $authors }
health-rules-match-line = { $formats } · aggiunto il giorno { $date }
health-rules-add-note = Quel libro ha già un file { $format }, quindi non puoi aggiungervi questo file.

health-fetch-running = Recupero dei dettagli mancanti · { $done } su { $count ->
    [one] 1 libro
    [many] { $total } di libri
   *[other] { $total } libri
}
health-fetch-found = { $fields ->
    [one] Trovato 1 dettaglio mancante
    [many] Trovati { $fields_shown } di dettagli mancanti
   *[other] Trovati { $fields_shown } dettagli mancanti
} per { $books } su { $looked ->
    [one] 1 libro
    [many] { $looked_shown } di libri
   *[other] { $looked_shown } libri
}
health-fetch-kept-not-found = Nessuna fonte conosce { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}.
health-fetch-kept-no-values = Nessuna fonte ha i campi mancanti di { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}.
health-fetch-kept-failed = Le fonti non hanno risposto per { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}.
health-fetch-none = { $count ->
    [one] Nessuna fonte ha i dettagli mancanti di questo libro.
    [many] Nessuna fonte ha i dettagli mancanti di questi { $shown } di libri.
   *[other] Nessuna fonte ha i dettagli mancanti di questi { $shown } libri.
}
health-fetch-none-failed = { $count ->
    [one] Le fonti non hanno risposto per questo libro.
    [many] Le fonti non hanno risposto per questi { $shown } di libri.
   *[other] Le fonti non hanno risposto per questi { $shown } libri.
}
health-fetch-review-subtitle = { $fields ->
    [one] 1 dettaglio mancante
    [many] { $fields_shown } di dettagli mancanti
   *[other] { $fields_shown } dettagli mancanti
} per { $books ->
    [one] 1 libro
    [many] { $books_shown } di libri
   *[other] { $books_shown } libri
} · solo i campi in cui i libri non hanno un valore. Non cambia nulla finché non salvi.
health-fetch-small-cover = Più bassa di { $height } pixel: Pulizia la elenca in Copertina piccola.
health-fetch-ticked = Spuntati: { $ticked } su { $count ->
    [one] 1 dettaglio
    [many] { $all } di dettagli
   *[other] { $all } dettagli
}
health-fetch-save-count = { $count ->
    [one] Salva 1 dettaglio
    [many] Salva { $shown } di dettagli
   *[other] Salva { $shown } dettagli
}
health-fetch-saved = { $count ->
    [one] 1 dettaglio salvato.
    [many] { $shown } di dettagli salvati.
   *[other] { $shown } dettagli salvati.
}
health-fetch-saved-left-out = { $count ->
    [one] { $saved } 1 dettaglio non è stato salvato: il campo ha già un valore.
    [many] { $saved } { $shown } di dettagli non sono stati salvati: i campi hanno già un valore.
   *[other] { $saved } { $shown } dettagli non sono stati salvati: i campi hanno già un valore.
}
health-fetch-covers-gone = { $count ->
    [one] Impossibile salvare 1 copertina. Recuperala di nuovo.
    [many] Impossibile salvare { $shown } di copertine. Recuperale di nuovo.
   *[other] Impossibile salvare { $shown } copertine. Recuperale di nuovo.
}
health-panel-reading-files = Lettura dei file della biblioteca in corso. File rimanenti: { $left }.
health-panel-files-not-read = { $count ->
    [one] 1 file non è ancora stato letto. I controlli lo escludono finché questo pannello non si apre su { $name }.
    [many] { $shown } di file non sono ancora stati letti. I controlli li escludono finché questo pannello non si apre su { $name }.
   *[other] { $shown } file non sono ancora stati letti. I controlli li escludono finché questo pannello non si apre su { $name }.
}
health-panel-files-not-read-headless = { $count ->
    [one] 1 file non è ancora stato letto. I controlli lo escludono.
    [many] { $shown } di file non sono ancora stati letti. I controlli li escludono.
   *[other] { $shown } file non sono ancora stati letti. I controlli li escludono.
}
health-panel-books = { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
}
health-panel-from-book = Da “{ $title }”
health-not-merged = I libri non sono stati combinati. { $reason }
health-cover-not-fetched = La copertina non è stata recuperata. { $reason }
health-fetch-not-loaded = Impossibile caricare i dettagli trovati. { $reason }
health-files-not-checked = I file dei libri non sono stati controllati. { $reason }
health-finding-not-changed = L’elenco non è stato modificato. { $reason }
health-mark-not-changed = { -brand-name } non ha potuto salvare se questi libri sono duplicati. { $reason }
health-not-loaded = Impossibile caricare Pulizia. { $reason }
health-preview-not-loaded = Impossibile caricare l’anteprima della modifica. { $reason }
health-search-not-started = La ricerca non è stata avviata. { $reason }
health-fetch-details-stopped = La ricerca dei dettagli si è interrotta. { $reason }
