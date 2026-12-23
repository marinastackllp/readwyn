## Clean up: crates/ryn-ui/src/health/, crates/ryn-view/src/health/, the checks of
## crates/ryn-api/src/health.rs, and the boards Health*.dc.html of design/quire/.

### The checks (crates/ryn-api/src/health.rs).

# How sure a match of two books is, in the review of duplicates.
health-match-same-file = Stesso file
health-match-same-edition = Stessa edizione
health-match-same-text = Stesso testo
health-match-other-edition = Stesso libro, altra edizione
# The groups of the checks.
health-group-details = Dettagli
health-group-series = Serie
health-group-names = Nomi
health-group-files = File
# The names of the checks.
health-check-missing-details = Dettagli mancanti
health-check-small-cover = Copertina piccola
health-check-invalid-isbn = ISBN non valido
health-check-series-gap = Lacuna in una serie
health-check-series-same-number = Stesso numero due volte
health-check-series-order = Ordine della serie
health-check-series-in-title = Serie nel titolo
# The letter case: a text in capitals or in lower case.
health-check-case = Uso delle maiuscole
health-check-author-spellings = Un autore, due grafie
health-check-did-not-convert = Conversione non riuscita
health-check-partly-converted = Convertito in parte
health-check-broken-epub = EPUB danneggiato
health-check-drm = DRM
# What a check finds, at the head of its findings.
health-about-missing-details = Questi libri non hanno un valore in un campo che conta.
health-about-small-cover = La copertina è alta meno di 870 pixel.
health-about-invalid-isbn = L’ISBN ha la lunghezza sbagliata o una cifra di controllo sbagliata.
health-about-series-gap = La biblioteca ha libri della serie prima e dopo un numero mancante.
health-about-series-same-number = Due libri di una serie hanno lo stesso numero.
health-about-series-order = L’ordine dei numeri della serie è diverso dall’ordine delle date di pubblicazione.
health-about-series-in-title = Il libro non ha una serie e il suo titolo contiene informazioni sulla serie.
health-about-case = Un titolo o un autore è tutto in maiuscole o tutto in minuscole.
health-about-author-spellings = Due nomi di autore sono uguali dopo la normalizzazione.
health-about-did-not-convert = Un file non è stato convertito. Una versione più recente del convertitore riprova la conversione.
health-about-partly-converted = Un file convertito in parte: il convertitore ha escluso il testo oltre un limite. Una versione più recente del convertitore riprova la conversione.
health-about-broken-epub = Il manifest e i file dell’EPUB non corrispondono, oppure un link dell’indice non punta a niente.
health-about-drm = L’EPUB ha un file crittografato che non è un font offuscato.
# The fields that "Missing details" counts.
health-field-cover = Copertina
health-field-description = Descrizione
health-field-isbn = ISBN
health-field-publisher = Editore
health-field-published = Pubblicazione
health-field-language = Lingua
health-field-genre = Genere
health-field-pages = Pagine
# The word of a field in a finding. core-health-missing (core.ftl) puts the words, joined with
# ", ", after the word "No": "No cover, ISBN".
health-missing-cover = copertina
health-missing-description = descrizione
health-missing-isbn = ISBN
health-missing-publisher = editore
health-missing-published = data di pubblicazione
health-missing-language = lingua
health-missing-genre = genere
health-missing-pages = numero di pagine
# The fields that a fix changes.
health-fix-title = Titolo
health-fix-authors = Autore
health-fix-series = Serie

### The panel of the checks: crates/ryn-view/src/health/panel.rs.

health-panel-fix-case = Correggi maiuscole…
health-panel-use-one-name = Usa un solo nome…
health-panel-move-to-series = Sposta nella serie…
health-panel-from-the-kept-book = Dal libro conservato
health-panel-from-the-other-book = Dall’altro libro
# After the name of a format that only one book of the merge has. "it" is the file of that
# format. "comes from": the kept book gets the file of that format from that book.
health-panel-kept-book-has = · il libro conservato lo ha
health-panel-comes-from-another-book = · arriva da un altro libro
health-panel-comes-from-other-book = · arriva dall’altro libro

### The rules of the screen: crates/ryn-view/src/health/mod.rs.

# The labels of the facts of each book in the review of duplicates. "Size" is the size of the
# files. "Added" is the date when the book was added to the library.
health-rules-formats = Formati
health-rules-size = Dimensione
health-rules-added = Aggiunto
health-rules-status = Stato
health-rules-highlights = Evidenziazioni
health-rules-shelves = Scaffali
health-rules-no-books-look-like-same = Nessun libro sembra un duplicato di un altro.
health-rules-these-books-look-like-same = Questi libri sembrano lo stesso libro. Combinali in uno solo o segnali come non duplicati.
health-rules-nothing-to-fix = Niente da correggere.
# The line of Small cover, Broken EPUB, or DRM without a finding while files are not read
# yet (HealthChecksNotRead.dc.html): the check found nothing in the files that it read, and
# the other files can still have findings.
health-rules-nothing-found-so-far = Nessun risultato nei file letti finora.
# The toast after "Not duplicates" (HealthNotDuplicatesUndo.dc.html). Its Undo lets the
# books match again.
health-rules-marked-not-duplicates = Segnati come non duplicati.
# The button under the findings of a check that closes the findings that the user ignored.
health-rules-hide-ignored = Nascondi ignorati
# "Small cover" is the name of the check (health-check-small-cover). The book goes out of the
# list of that check, and comes back if its cover changes.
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
# A label in the facts that the kept book gets. A read is one reading of the book, with its
# start, its finish, and its outcome (a noun, not the verb).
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

### Fetch missing details (HealthMissing*.dc.html): crates/ryn-view/src/health/fetch.rs.

health-fetch-fetch-missing-details = Recupera dettagli mancanti…
# The second line of "Fetch missing details…" in the "…" menu of the selection bar of the
# library (LibrarySelectFetch.dc.html): the sources of the run. The run fills only the fields
# that "Fields that count" of Missing details names and that a selected book has no value in.
health-fetch-selection-line = Da Open Library e Google Books
# The tooltip of the dimmed "Fetch missing details…" and "Find better covers…" while a run of
# another library goes on: that library shows the notice of the run, this one does not.
# $library is the name of the library of the run; $kind is "covers" for "Find better covers"
# and "details" for "Fetch missing details".
health-fetch-blocked-elsewhere = { $kind ->
    [covers] La biblioteca “{ $library }” sta cercando copertine migliori. Si esegue una sola ricerca alla volta: attendi che finisca.
   *[details] La biblioteca “{ $library }” sta recuperando i dettagli mancanti. Si esegue una sola ricerca alla volta: attendi che finisca.
}
health-fetch-search-details-stopped-error = La ricerca dei dettagli si è interrotta prima della fine. Avviala di nuovo.
health-fetch-starting-search-covers = Avvio della ricerca delle copertine
health-fetch-starting-search-details = Avvio della ricerca dei dettagli
health-fetch-open-library-asks-one-request = Open Library accetta una richiesta al secondo, quindi ci vuole un po’. Non cambia nulla finché non rivedi i dettagli.
health-fetch-nothing-changes-until-you-review = Non cambia nulla finché non li rivedi.
# The end of the detail of a run that found nothing (HealthMissingNone.dc.html).
health-fetch-none-nothing-changed = Nella biblioteca non è cambiato nulla.
health-fetch-page-count = Numero di pagine
health-fetch-genres = Generi
health-fetch-published-date = Data di pubblicazione
health-fetch-no-source-knows-book = Nessuna fonte conosce questo libro.
health-fetch-no-source-has-missing-fields = Nessuna fonte ha i campi mancanti.
health-fetch-save-details = Salva dettagli

### The screen (HealthChecks.dc.html, HealthDuplicates.dc.html): crates/ryn-ui/src/health/screen.rs.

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
# The button of an ignored finding: the finding shows among the findings of its check again.
health-screen-show-again = Mostra di nuovo
# The button of the toast after "Not duplicates": the books match again.
health-screen-undo = Annulla modifica
# After the name of a format in the sheet that merges duplicates. "one" is a file of that
# format: both books have a file of that format.
health-screen-both-books-have-one-choose = · entrambi i libri ne hanno uno. Scegli il file da conservare.
health-screen-files = File
health-screen-the-kept-book-gets = Il libro conservato riceve
# Under "The kept book gets", if the other books have no reading data: the kept book gets
# only their files.
health-screen-no-reading-data-other-books = Nessun dato di lettura degli altri libri: solo i loro file.
health-screen-status-progress-rating-review-kept = Lo stato, l’avanzamento, la valutazione e la recensione del libro conservato restano.
health-screen-compaction-frees-files-removed-book = I file del libro rimosso vengono eliminati dal disco quando fai clic su Libera spazio in Impostazioni › Biblioteche.
health-screen-cancel = Annulla
health-screen-merge = Combina
health-screen-nothing-to-change = Niente da cambiare.
health-screen-skip-all = Salta tutto
health-screen-not-duplicates = Non sono duplicati
health-screen-merge-2 = Combina copie…
health-screen-keep-this-book = Conserva questo libro

### The sheet Fetch missing details: crates/ryn-ui/src/health/fetch_sheet.rs.

health-fetch-saving-the-details = Salvataggio dei dettagli
health-fetch-review-details = Rivedi i dettagli
health-fetch-stop = Interrompi
health-fetch-review-the-missing-details = Rivedi i dettagli mancanti

### The texts of crates/ryn-view/src/health/mod.rs with an argument. $shown is a count with
### a thousands separator.

health-rules-merged = Hai combinato le copie di “{ $title }”.
health-rules-saved-changes = { $count ->
    [one] 1 modifica salvata.
    [many] { $count } di modifiche salvate.
   *[other] { $count } modifiche salvate.
}
# The toast after the review of "Add books".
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
health-rules-added-books-and-files = { $books ->
    [one] 1 libro aggiunto
    [many] { $books } di libri aggiunti
   *[other] { $books } libri aggiunti
}, { $files ->
    [one] 1 file aggiunto al suo libro
    [many] { $files } di file aggiunti ai loro libri
   *[other] { $files } file aggiunti ai loro libri
}.
# The status of a book in the facts of a duplicate: "Reading · 40%".
health-rules-reading-percent = In lettura · { $percent }%
health-rules-duplicates-first = Questi libri sembrano lo stesso libro. Combinali in uno solo o segnali come non duplicati. Sono mostrati i primi { $shown } gruppi su { $total }.
# The line of the findings of a check. The sentences after the first follow a space.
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
# The number of findings that the user ignored with "Ignore for this book".
health-rules-ignored = Ignorati: { $shown }.
# The button under the findings of a check that opens the findings that the user ignored
# (HealthChecksIgnored.dc.html). $shown is their number.
health-rules-show-ignored = Mostra ignorati: { $shown }
health-rules-no-taller-covers = { $count ->
    [one] 1 libro non ha una copertina più alta.
    [many] { $shown } di libri non hanno una copertina più alta.
   *[other] { $shown } libri non hanno una copertina più alta.
}
# Only the first findings of a long list show. $shown is a number of findings.
health-rules-first-show = Sono mostrati i primi { $shown }.
health-rules-save-changes = { $count ->
    [one] Salva 1 modifica
    [many] Salva { $count } di modifiche
   *[other] Salva { $count } modifiche
}
# The sheet that combines the copies of a book (it merges duplicates).
health-rules-merge-title = Combina { $count } copie
# $strength is the strength of the match (health-match-*); $others is the number of the
# other books.
health-rules-merge-line = { $title } · { $strength }. Scegli il libro da conservare. Riceve i file e i dati di lettura { $others ->
    [one] dell’altro libro, che viene rimosso
    [many] degli altri libri, che vengono rimossi
   *[other] degli altri libri, che vengono rimossi
}.
# The number of reads of the book (a noun): "1 read", "3 reads".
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
# A file of a book: "1.2 MB · added 3 Oct 2026".
health-rules-file-added = { $size } · aggiunto il giorno { $date }
# The review of "Add books" for files that look like books of the library.
health-rules-review-title = { $count ->
    [one] 1 libro sembra un libro che hai già
    [many] { $count } di libri sembrano libri che hai già
   *[other] { $count } libri sembrano libri che hai già
}
# "is in": the app added the other books of "Add books" to the library already. $each is
# health-rules-choose-what-do-file or health-rules-choose-what-do-each-these.
health-rules-others-in = { $count ->
    [one] 1 altro libro è stato aggiunto alla biblioteca. { $each }
    [many] Altri { $count } di libri sono stati aggiunti alla biblioteca. { $each }
   *[other] Altri { $count } libri sono stati aggiunti alla biblioteca. { $each }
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

### The texts of crates/ryn-view/src/health/fetch.rs and panel.rs with an argument. A
### name that ends in "shown" is a count with a thousands separator.

# The headline while the run fetches: "Fetching missing details · 12 of 1,204 books".
health-fetch-running = Recupero dei dettagli mancanti · { $done } su { $count ->
    [one] 1 libro
    [many] { $total } di libri
   *[other] { $total } libri
}
# The headline after the run: "Found 18 missing details for 7 of 12 books".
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
# The headline of a run that found nothing because the sources failed for each book
# (HealthMissingNone.dc.html). The detail then gives the reason of each source.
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
# The warn line under a found cover of the review that is lower than the height of Small
# cover (HealthMissingReview.dc.html): "Lower than 870 pixels: Clean up lists it under
# Small cover."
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
# The toast after the review: "Saved 6 details."
health-fetch-saved = { $count ->
    [one] 1 dettaglio salvato.
    [many] { $shown } di dettagli salvati.
   *[other] { $shown } dettagli salvati.
}
# The toast if fields got a value since the fetch: $saved is health-fetch-saved.
health-fetch-saved-kept = { $count ->
    [one] { $saved } 1 campo ha ricevuto un valore dopo il recupero e lo conserva.
    [many] { $saved } { $shown } di campi hanno ricevuto un valore dopo il recupero e lo conservano.
   *[other] { $saved } { $shown } campi hanno ricevuto un valore dopo il recupero e lo conservano.
}
# The note while the panel reads the files of the library.
health-panel-reading-files = Lettura dei file della biblioteca in corso. File rimanenti: { $left }.
# The note of the files that are not read yet, on the library of another device
# (HealthChecksNotRead.dc.html). $name is the device that holds the library, for example
# "Sid’s iMac": it reads the files when this panel opens there.
health-panel-files-not-read = { $count ->
    [one] 1 file non è ancora stato letto. I controlli lo escludono finché questo pannello non si apre su { $name }.
    [many] { $shown } di file non sono ancora stati letti. I controlli li escludono finché questo pannello non si apre su { $name }.
   *[other] { $shown } file non sono ancora stati letti. I controlli li escludono finché questo pannello non si apre su { $name }.
}
# The note of the files that are not read yet, on the library of a server without the app
# (ryn-server): it has no panel, and reads only the files that come in.
health-panel-files-not-read-headless = { $count ->
    [one] 1 file non è ancora stato letto. I controlli lo escludono.
    [many] { $shown } di file non sono ancora stati letti. I controlli li escludono.
   *[other] { $shown } file non sono ancora stati letti. I controlli li escludono.
}
# The number of books of a spelling of "Use one name".
health-panel-books = { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
}
# The source of a file in the sheet that merges duplicates, in a group of three or more.
health-panel-from-book = Da “{ $title }”
