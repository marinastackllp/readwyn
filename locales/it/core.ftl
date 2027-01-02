core-download-stopped = Il download si è interrotto: { $reason }.
core-download-unreachable = { $system ->
    [mac] questo Mac non è riuscito a raggiungere il server
   *[other] questo computer non è riuscito a raggiungere il server
}
core-download-busy = il server è occupato. Riprova tra un minuto
core-download-server-answered = il server non ha fornito il file. Riprova più tardi
core-download-not-written = impossibile scrivere il file su questo computer
core-download-not-read = impossibile leggere un file scaricato
core-download-not-kept = impossibile conservare un file scaricato
core-download-lost = la connessione è andata persa
core-download-too-large = { $what ->
    [icon] il server ha inviato più dati della dimensione dell’icona
    [materials] il server ha inviato più dati della dimensione dei materiali
    [font] il server ha inviato più dati della dimensione del font
    [voice] il server ha inviato più dati della dimensione della voce
   *[dictionary] il server ha inviato più dati della dimensione del dizionario
}
core-download-not-expected = Un file scaricato non è quello previsto. Riprova a scaricarlo da capo.
core-download-cannot-start = Impossibile avviare il download. Esci da altre app, poi riprova.
core-icon-gone = Il server non ha più questa icona. Aggiorna { -brand-name }, poi riprova.
core-materials-gone = Il server non ha più questi materiali. Aggiorna { -brand-name }, poi riprova.
core-script-font-gone = Il server non ha più questo font. Aggiorna { -brand-name }, poi riprova.
core-voice-gone = Il server non ha più questa voce. Aggiorna { -brand-name }, poi riprova.
core-dictionary-gone = Il server non ha più questo dizionario. Aggiorna { -brand-name }, poi riprova.

core-icon-helper-not-made = Impossibile configurare l’icona di questo colore principale. Riprova.
core-icon-no-program = Manca una parte di { -brand-name }, quindi non è possibile configurare l’icona di questo colore principale. Installa di nuovo { -brand-name }.
core-icon-stopped = l’hai interrotto tu
core-icon-of-the-app = Nessuna icona da scaricare per { $accent }: è l’icona dell’app.

core-dictionary-not-found = { $system ->
    [mac] Su questo Mac non c’è nessun dizionario “{ $name }”. Scegli un altro dizionario.
   *[other] Su questo computer non c’è nessun dizionario “{ $name }”. Scegli un altro dizionario.
}
core-dictionary-no-download = { $system ->
    [mac] Il dizionario { $name } è su questo Mac e non va scaricato.
   *[other] Il dizionario { $name } è su questo computer e non va scaricato.
}
core-dictionary-not-removed = { $name } non è stato rimosso. Riprova.

core-materials-no-tier = Non esiste la categoria “{ $id }”.
core-materials-not-removed = I materiali non sono stati rimossi. Riprova.
core-script-font-not-removed = Il font non è stato rimosso. Riprova.

core-voice-not-found = Non esiste la voce “{ $voice }”. Scegli un’altra voce.
core-voice-language-needed = Serve una lingua.
core-voice-other-language = { $voice } non parla questa lingua.
core-voices-not-removed = Le voci non sono state rimosse. Riprova.
core-voice-did-not-load = La voce non è stata caricata. Scegli un’altra voce.
core-voice-no-sample = { $voice } non ha ancora un esempio.
core-voice-none-for-book = Su questo computer non c’è nessuna voce nella lingua del libro.
core-audiobook-cannot-start = Impossibile avviare Crea audiolibro. Esci da altre app, poi riprova.
core-audiobook-not-removed = L’audiolibro non è stato rimosso. Riprova.

core-not-a-book-file = non è un file EPUB, MOBI, PDF, OEB o di fumetto
core-file-does-not-read = il file è danneggiato o non è un libro completo
core-file-protected = il file ha una protezione dalla copia, e { -brand-name } non lo apre
core-file-needs-password = il file richiede una password, e { -brand-name } non lo apre
core-file-changed-while-added = il file è cambiato durante l’aggiunta; aggiungilo di nuovo
core-reader-failed = impossibile leggere il file: l’analisi di questo file non è riuscita
core-format-already = Il libro ha già un file { $format }.
core-no-book-file = { $title } non ha un file del libro
core-no-text-to-count = Il libro non ha testo da contare. Il numero di parole e il numero di pagine restano invariati.
core-book-gone = Il libro non è più nella biblioteca. Scegli un altro libro.
core-highlight-gone = L’evidenziazione non è più nel libro. Scegli un’altra evidenziazione.
core-page-too-large = La pagina è troppo grande da mostrare: { $width } x { $height } pixel. Gira pagina per continuare a leggere.
core-page-damaged = La pagina è danneggiata o non è un’immagine. Gira pagina per continuare a leggere.
core-page-too-complex = La pagina è troppo complessa da mostrare. Gira pagina per continuare a leggere.
core-page-names-files = La pagina usa file esterni al fumetto, quindi non viene mostrata. Gira pagina per continuare a leggere.
core-book-needs-title = Un libro deve avere un titolo.
core-cover-not-image = La copertina non è un’immagine JPEG, PNG o GIF. Scegli un’altra immagine.
core-cover-no-font = { -brand-name } non ha trovato alcun font per il testo della copertina. Scegli un’altra immagine.
core-file-has-no-cover = Il file del libro non ha una copertina.
core-bookmark-too-long = Il testo del segnalibro è troppo lungo. Usa un testo più breve.

core-covers-select-books = Seleziona i libri per cui cercare le copertine.
core-covers-wait = Attendi la fine della ricerca delle copertine.
core-no-metadata-source = Non c’è nessuna fonte di metadati.
core-details-wait = Attendi la fine della ricerca dei dettagli.

core-no-access = macOS non ha concesso a { -brand-name } l’accesso a { $folder }. Scegli di nuovo la cartella.
core-command-line-no-access = { -brand-name } non ha accesso a { $folder }. Consenti la cartella in Impostazioni › Biblioteche › Riga di comando, poi riprova.

core-device-id-unreadable = { -brand-name } non riesce a leggere l’ID di questo e-⁠reader nel file .readwyn/device-id. Potrebbe averlo scritto una versione più recente di { -brand-name }, oppure il file è danneggiato. { -brand-name } conserva il file e non scrive sull’e-⁠reader. Aggiorna { -brand-name } oppure rimuovi il file per rendere l’e-⁠reader un nuovo dispositivo.
core-sync-state-unread = Non letto
core-sync-state-reading = In lettura
core-sync-state-finished = Finito
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } h
core-sync-hours-minutes = { $hours } h { $minutes } min
core-sync-time-and-seconds = { $time } { $seconds } s
core-sync-progress-read-on = { $progress } · ultima lettura: { $date }
core-sync-kobo-product = Kobo (prodotto { $product })
core-sync-no-place = Nessuna posizione nella copia sul dispositivo ({ $reason }).
core-sync-progress-stays = L’avanzamento resta in { -brand-name }. { $reason }
core-sync-no-epub = il libro non ha un EPUB nella biblioteca
core-sync-highlight-in-another-copy = l’evidenziazione è in un’altra copia sul dispositivo
core-sync-no-highlights-kindle = le evidenziazioni non si possono inviare a un Kindle
core-sync-out-of-date = Questa anteprima non è aggiornata. Apri di nuovo la sincronizzazione.
core-sync-other-device = Ora è collegato un altro dispositivo. Apri di nuovo la sincronizzazione.
core-sync-kobo-adding-files = { $count ->
    [one] Il { $maker } sta ancora aggiungendo il libro { $files }. Espellilo, lascia che finisca e ricollegalo.
    [many] Il { $maker } sta ancora aggiungendo { $count } libri ({ $files }). Espellilo, lascia che finisca e ricollegalo.
   *[other] Il { $maker } sta ancora aggiungendo { $count } libri ({ $files }). Espellilo, lascia che finisca e ricollegalo.
}
core-sync-send-first = Non è sul dispositivo. Invialo prima dalla pagina del libro.
core-sync-not-in-library = Non è in questa biblioteca.
core-sync-words-left-out = Impossibile leggere le parole dell’elenco Le mie parole sul dispositivo, quindi questa sincronizzazione le esclude. Il resto della sincronizzazione continua.
core-sync-highlights-left-out = Impossibile leggere le evidenziazioni sul dispositivo, quindi questa sincronizzazione le esclude. Il resto della sincronizzazione continua.
core-sync-ratings-left-out = Impossibile leggere le valutazioni sul dispositivo, quindi questa sincronizzazione le esclude. Il resto della sincronizzazione continua.
core-sync-collections-left-out = Impossibile leggere le raccolte sul dispositivo, quindi questa sincronizzazione le esclude. Il resto della sincronizzazione continua.
core-sync-highlights-of-another-book = Alcune evidenziazioni sul dispositivo possono essere di questo libro o di un altro, quindi questa sincronizzazione le esclude. Il resto della sincronizzazione continua.
core-sync-highlights-not-written = Impossibile modificare in sicurezza le evidenziazioni sul dispositivo, quindi questa sincronizzazione ne esclude le modifiche. Il resto della sincronizzazione continua.
core-sync-ratings-not-written = Impossibile modificare in sicurezza le valutazioni sul dispositivo, quindi questa sincronizzazione ne esclude le modifiche. Il resto della sincronizzazione continua.
core-sync-reading-not-written = Impossibile modificare in sicurezza l’avanzamento della lettura sul dispositivo, quindi questa sincronizzazione ne esclude le modifiche. Il resto della sincronizzazione continua.
core-sync-collections-not-written = Impossibile modificare in sicurezza le raccolte sul dispositivo, quindi questa sincronizzazione ne esclude le modifiche. Il resto della sincronizzazione continua.
core-sync-words-not-written = Impossibile modificare in sicurezza le parole dell’elenco Le mie parole sul dispositivo, quindi questa sincronizzazione ne esclude le modifiche. Il resto della sincronizzazione continua.
core-sync-highlight-too-long = Un’evidenziazione o una nota sul dispositivo è troppo lunga da sincronizzare, quindi questa sincronizzazione la esclude. Il resto della sincronizzazione continua.
core-device-not-ejected = Impossibile espellere il dispositivo. Attendi un momento, poi riprova.
core-device-in-use = Impossibile espellere il dispositivo: un altro programma lo sta usando. Chiudi quel programma, poi riprova.
core-device-eject-timed-out = Impossibile espellere il dispositivo in tempo. Riprova.
core-device-unknown = Nessuna biblioteca conosce questo dispositivo.
core-device-not-renamed = L’e-⁠reader non è stato rinominato, perché la biblioteca “{ $library }” non può salvare la modifica. { $reason }
core-device-not-forgotten = L’e-⁠reader non è stato dimenticato, perché la biblioteca “{ $library }” non può salvare la modifica. { $reason }
core-device-name = Dispositivo
core-device-book-not-there = Questo libro non è sul dispositivo. Sincronizza di nuovo per vedere i libri del dispositivo.
core-device-not-connected = Il dispositivo non è collegato. Collegalo, poi riprova.
core-backup-not-found = Non esiste un backup con questo nome. Scegli un altro backup.
core-backup-other-kind = Questo backup è di un altro tipo di e-⁠reader. Scegli un backup di questo e-⁠reader.
core-backup-other-device = Questo backup è di un altro e-⁠reader. Scegli un backup di questo e-⁠reader.
core-kindle-converter-failed = il convertitore non è riuscito a elaborare questo libro
core-kindle-no-comics = un Kindle non legge i fumetti
core-book-no-epub = il libro non ha un file EPUB
core-kindle-link-out = la cartella del libro sul dispositivo è un link che punta fuori dal dispositivo
core-tolino-no-comics = un Tolino non legge i fumetti
core-tolino-no-file = un Tolino legge EPUB, PDF e TXT, e il libro non ha un file EPUB o PDF
core-sync-tolino-no-place = { $count ->
    [one] Il testo di 1 evidenziazione non compare esattamente una volta nel libro, quindi l’evidenziazione arriva senza una posizione nel libro.
    [many] Il testo di { $count } di evidenziazioni non compare esattamente una volta nel libro, quindi le evidenziazioni arrivano senza una posizione nel libro.
   *[other] Il testo di { $count } evidenziazioni non compare esattamente una volta nel libro, quindi le evidenziazioni arrivano senza una posizione nel libro.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] 1 voce di notes.txt ha una struttura che { -brand-name } non conosce, quindi questa sincronizzazione la esclude.
    [many] { $count } di voci di notes.txt hanno una struttura che { -brand-name } non conosce, quindi questa sincronizzazione le esclude.
   *[other] { $count } voci di notes.txt hanno una struttura che { -brand-name } non conosce, quindi questa sincronizzazione le esclude.
}
core-sync-tolino-no-book = { $count ->
    [one] 1 evidenziazione in notes.txt è di un libro che { -brand-name } non trova sul Tolino, quindi questa sincronizzazione la esclude.
    [many] { $count } di evidenziazioni in notes.txt sono di libri che { -brand-name } non trova sul Tolino, quindi questa sincronizzazione le esclude.
   *[other] { $count } evidenziazioni in notes.txt sono di libri che { -brand-name } non trova sul Tolino, quindi questa sincronizzazione le esclude.
}

core-tolino-lacks-model = Lo spazio di archiviazione di un Tolino non indica il suo modello.
core-tolino-lacks-firmware = Questo Tolino non scrive la versione del firmware nel suo spazio di archiviazione.
core-tolino-lacks-progress = Un Tolino conserva l’avanzamento in un database all’interno del dispositivo, dove un computer non può raggiungerlo.
core-tolino-lacks-status = Un Tolino conserva lo stato di lettura all’interno del dispositivo, dove un computer non può raggiungerlo.
core-tolino-lacks-rating = Un Tolino non conserva valutazioni che un computer possa raggiungere.
core-tolino-lacks-time = Un Tolino non conserva un tempo di lettura che un computer possa raggiungere.
core-tolino-lacks-colours = Il file notes.txt di un Tolino non ha colori. Le evidenziazioni arrivano in giallo e un colore impostato in { -brand-name } resta.
core-tolino-lacks-deletions = Il file notes.txt cresce soltanto: un’evidenziazione che elimini sul Tolino resta nel file, quindi resta anche in { -brand-name }.
core-tolino-lacks-highlights-to-device = Un Tolino conserva le evidenziazioni all’interno del dispositivo. Un computer può leggerne solo la copia in notes.txt.
core-tolino-lacks-words = Un Tolino non conserva un elenco di parole salvate che un computer possa raggiungere.
core-tolino-lacks-collections = Un Tolino conserva le raccolte all’interno del dispositivo. Quando invii un libro di uno scaffale, il libro va in una cartella dello scaffale e il Tolino crea una raccolta dalla cartella.
core-tolino-lacks-collections-old = Un Tolino conserva le raccolte all’interno del dispositivo, e questo firmware non crea raccolte dalle cartelle. Un libro che invii va nella cartella Books.
core-tolino-lacks-collections-unknown = Un Tolino conserva le raccolte all’interno del dispositivo. Questo Tolino non indica la versione del firmware, quindi un libro che invii va nella cartella Books, dove ogni firmware lo trova.

core-word-not-in-library = Il suo libro, “{ $title }”, non è in questa biblioteca.
core-word-book-not-on-device = Il suo libro non è sul dispositivo.
core-word-book-no-readable-file = Il suo libro, “{ $title }”, non ha sul dispositivo alcun file che { -brand-name } possa leggere.
core-word-other-library = Il suo libro è in un’altra biblioteca.
core-word-title-not-on-device = Il suo libro, “{ $title }”, non è sul dispositivo.
core-word-no-book = Non ha un libro in { -brand-name }.

core-health-missing = Mancante: { $fields }
core-health-small-cover = La copertina è alta { $height } pixel
core-health-isbn = { $why ->
    [digit] L’ISBN { $isbn } ha una cifra di controllo errata
    [number] Nessun libro ha l’ISBN { $isbn }
   *[length] L’ISBN { $isbn } ha una lunghezza errata
}
core-health-series-in-title = “{ $part }” nel titolo
core-health-title-case = { $case ->
    [upper] Titolo in maiuscolo
   *[lower] Titolo in minuscolo
}
core-health-author-case = { $case ->
    [upper] Autore in maiuscolo: { $author }
   *[lower] Autore in minuscolo: { $author }
}
core-health-more-problems = { $more ->
    [one] { $first } E 1 altro problema.
    [many] { $first } E altri { $more } di problemi.
   *[other] { $first } E altri { $more } problemi.
}
core-health-drm = L’EPUB ha un file crittografato che non è un font
core-selection-nothing-missing = I libri selezionati hanno tutti i dettagli che contano per Pulizia.
core-health-series-gap-one = { $series }: manca il libro { $number }
core-health-series-gap = { $series }: mancano i libri { $first }–{ $last }
core-health-series-same = Libro { $number } di { $series }, come “{ $title }”
core-health-series-order = Il libro { $number } è uscito nell’anno { $year }, prima del libro { $before } ({ $before_year })
core-health-spelling = “{ $name }”, anche nella grafia “{ $main }”
core-health-epub-not-open = Impossibile aprire l’EPUB: il file è danneggiato.
core-blob-not-a-file = Il file del libro è un link, una pipe o un dispositivo, non un file. { -brand-name } non lo legge. Aggiungi di nuovo il libro dal suo file.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Edizione Open Library { $id }
core-health-same-text = Il testo dei libri corrisponde
core-health-same-volume = Stessa serie, numero e volume
core-health-same-work = Opera Open Library { $id }
core-health-same-title = Stesso titolo e autore
core-health-same-file = Stesso file
core-health-merge-progress-changed = L’avanzamento di una copia è cambiato dopo l’anteprima. Apri di nuovo “Combina copie…”.
core-health-merge-comic-and-text = Un fumetto e un libro con testo non si possono combinare: ognuno resta un libro a sé. Combina solo fumetti o solo libri con testo.
core-health-series-book = { $series }, libro { $number }
core-health-changed-since-preview = Il libro “{ $title }” è cambiato dopo l’anteprima. Apri di nuovo il controllo.
core-health-title-needed = un libro deve avere un titolo

core-first-library = La mia biblioteca
core-library-exists = Esiste già una biblioteca di nome “{ $name }”.
core-library-newer = Questa biblioteca è stata creata da una versione più recente di { -brand-name }. Aggiorna { -brand-name } per aprirla.
core-library-damaged = Questa biblioteca è danneggiata e { -brand-name } non riesce a leggerla. Ripristina la sua cartella da un backup oppure apri un’altra biblioteca.
core-library-unread = { -brand-name } non riesce a leggere la biblioteca “{ $name }” nel suo elenco delle biblioteche. La voce potrebbe essere stata scritta da una versione più recente di { -brand-name }, oppure l’elenco è danneggiato. { -brand-name } conserva la voce così com’è e apre le altre biblioteche.
core-library-unread-nameless = { -brand-name } non riesce a leggere una biblioteca nel suo elenco delle biblioteche. La voce potrebbe essere stata scritta da una versione più recente di { -brand-name }, oppure l’elenco è danneggiato. { -brand-name } conserva la voce così com’è e apre le altre biblioteche.
core-file-unreadable = { -brand-name } non riesce a leggere { $what ->
    [server] le impostazioni del server di { -brand-name }
    [access] l’elenco delle cartelle che readwyn-cli può usare
    [tasks] l’elenco delle attività che { -brand-name } riprende
    [connection] il file della connessione all’altro dispositivo
    [devices] l’elenco dei dispositivi abbinati
    [apps] l’elenco delle app di lettura
   *[other] un file delle sue impostazioni
}. Il file potrebbe essere stato scritto da una versione più recente di { -brand-name }, oppure è danneggiato. { -brand-name } conserva il file così com’è.
core-reset-file-reads = Ora { -brand-name } riesce a leggere { $what ->
    [server] le impostazioni del server di { -brand-name }
    [access] l’elenco delle cartelle che readwyn-cli può usare
    [tasks] l’elenco delle attività che { -brand-name } riprende
    [connection] il file della connessione all’altro dispositivo
    [devices] l’elenco dei dispositivi abbinati
    [apps] l’elenco delle app di lettura
   *[other] questo file
}, quindi non c’è niente da reimpostare.
core-library-last = Impossibile eliminare l’unica biblioteca. Prima crea un’altra biblioteca.
core-library-folder-stays = La biblioteca è stata eliminata, ma la sua cartella resta: { $folder }. Elimina la cartella manualmente.
core-jobs-busy = La biblioteca sta eseguendo un’importazione, liberando spazio o cercando copertine o dettagli. Attendi che finisca.
core-job-stopped-unexpectedly = { -brand-name } ha incontrato un problema imprevisto. Riavvia l’operazione.
core-job-no-converted-epub = libro { $book }: l’originale resta senza un EPUB 3 convertito: { $reason }
core-job-more-warnings = { $count ->
    [one] 1 altra avvertenza non viene mostrata
    [many] altre { $count } di avvertenze non vengono mostrate
   *[other] altre { $count } avvertenze non vengono mostrate
}
core-calibre-choose-folder = Scegli la cartella della biblioteca di calibre.
core-calibre-not-a-library = { $folder } non è una biblioteca di calibre: non contiene il file metadata.db. Scegli la cartella della tua biblioteca di calibre.
core-calibre-not-read = Impossibile leggere { $folder }: il file metadata.db è danneggiato o non è un database di calibre. Apri la biblioteca in calibre per controllarla oppure scegli un’altra cartella.
core-calibre-too-large = Impossibile importare { $folder }: il file metadata.db contiene più dati di quanti { -brand-name } possa leggere. Apri la biblioteca in calibre per controllarla oppure scegli un’altra cartella.
core-calibre-library-name = Biblioteca di calibre
core-import-stopped = L’importazione si è interrotta prima della fine. Avviala di nuovo.
core-call-not-run = Le biblioteche sono state occupate per un momento. Riprova.
core-libraries-moving = Spostamento delle biblioteche da o verso il server di { -brand-name } in corso. Riprova tra un momento.
core-image-not-image = { $what ->
    [spine] Il dorso non è un’immagine JPEG, PNG o GIF. Scegli un’altra immagine.
   *[cover] La copertina non è un’immagine JPEG, PNG o GIF. Scegli un’altra immagine.
}
core-image-too-large = { $what ->
    [spine] L’immagine del dorso supera { $size } MB. Scegli un’immagine più piccola.
   *[cover] L’immagine di copertina supera { $size } MB. Scegli un’immagine più piccola.
}
core-no-device = Nessun dispositivo è collegato.
core-no-source-cover = Nessuna fonte ha una copertina per questo libro.
core-source-no-cover = { $source } non ha una copertina per questo libro.
core-source-busy = { $source } sta ricevendo troppe richieste. Riprova tra qualche minuto.
core-source-unreachable = { -brand-name } non riesce a raggiungere { $source }. Controlla la connessione a internet.
core-source-failed = { $source } non può rispondere ora. Riprova più tardi.
core-source-unreadable = { $source } ha dato una risposta che { -brand-name } non riesce a leggere. Riprova più tardi.
core-source-cover-unreadable = La copertina di { $source } non è un’immagine che { -brand-name } possa usare. Scegli una copertina di un’altra fonte.
core-source-not-found = { $source } non conosce questo libro. Controlla il titolo e l’autore, o prova un’altra fonte.
core-connect-account-first = Prima collega il tuo account { $service }.
core-service-unreachable = { -brand-name } non riesce a raggiungere { $service }. Controlla la connessione a internet.
core-service-busy = { $service } sta ricevendo troppe richieste. Riprova tra qualche minuto.
core-service-failed = { $service } non può rispondere ora. Riprova più tardi.
core-service-unreadable = { $service } ha dato una risposta che { -brand-name } non riesce a leggere. Riprova più tardi.
core-service-another-book = Un altro libro di questa biblioteca si sincronizza già con questo libro su { $service }.
core-service-access-refused = { $service } ha rifiutato l’accesso. Collega di nuovo il tuo account { $service }.
core-service-needs-key = Prima aggiungi una chiave sviluppatore per { $service } in Impostazioni › Servizi di lettura.
core-service-key-blank = Inserisci la chiave e il segreto.
core-service-key-too-long = Questa chiave o questo segreto è troppo lungo per { $service }. Controlla entrambi, poi salva di nuovo.
core-service-key-refused = { $service } non ha accettato questa chiave e questo segreto. Controlla entrambi, poi salva di nuovo.
core-goodreads-export-no-column = Questo file non è un’esportazione della biblioteca di Goodreads: manca la colonna “{ $column }”. Scegli il file generato da Export Library.
core-goodreads-export-not-csv = Questo file non è un’esportazione della biblioteca di Goodreads: non è un file CSV. Scegli il file generato da Export Library.
core-goodreads-export-too-large = Questo file è troppo grande per un’importazione: { -brand-name } legge al massimo { $size } MB e 100.000 libri. Non è stato importato nulla. Dividi il file, poi importa ogni parte.
core-service-progress-not-reading = All’ultima sincronizzazione, questo libro non era sullo scaffale “currently-reading” di { $service }. Prima sincronizza il suo stato con { $service }.
core-secret-store-failed = { $system ->
    [mac] { -brand-name } non riesce a usare il Portachiavi di questo Mac. Sblocca il Portachiavi o consenti l’accesso, poi riprova.
   *[other] { -brand-name } non riesce a usare l’archivio delle credenziali di questo computer. Sbloccalo, poi riprova.
}
core-secret-refused = macOS non ha permesso a { -brand-name } di leggere una chiave o un accesso nel Portachiavi. Consenti l’accesso, poi riprova.
core-secret-not-decrypted = { -brand-name } non è riuscito a decifrare una chiave o un accesso che aveva salvato su questo computer. { -brand-name } lascia i dati salvati così come sono.
core-this-mac = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}

core-open-unreadable = { -brand-name } non riesce ad aprire “{ $name }”. Il file è danneggiato o non è un libro. Apri un’altra copia del libro.
core-open-protected = { -brand-name } non riesce ad aprire “{ $name }”. Il file ha una protezione dalla copia. Aprilo in un’app che supporta questa protezione, per esempio l’app del negozio che lo ha venduto.
core-open-needs-password = { -brand-name } non riesce ad aprire “{ $name }”. Il file richiede una password. Aprilo in un’app che chiede la password, per esempio un lettore di PDF.
core-open-gone = “{ $name }” non c’è più. Trova il file, poi aprilo di nuovo.
core-open-no-access = { -brand-name } non ha accesso a “{ $name }”. Scegli di nuovo il file per dare l’accesso a { -brand-name }.
core-open-cannot-read = { -brand-name } non riesce a leggere “{ $name }”. Copia di nuovo il file, poi apri la copia.
core-open-folder = “{ $name }” è una cartella, non un file di libro. Scegli un file di libro.
core-open-not-a-book = “{ $name }” non è un file di libro. Scegli un file di libro.
core-open-too-large = “{ $name }” è troppo grande da aprire: il limite è { $size } GB.
core-reader-no-epub = { $title } non ha un file EPUB
core-narration-no-part = Questa parte della narrazione non è nel libro. Ascolta da un altro punto.
core-narration-audio = L’audio di questo libro è danneggiato, quindi non viene riprodotto.

core-omnibus-comic = “{ $title }” è un fumetto. I fumetti non si possono unire né dividere.
core-omnibus-no-epub = “{ $title }” non ha un EPUB.
core-omnibus-two-books = Un’unione richiede due o più libri.
core-omnibus-check-entry = Spunta una voce per iniziare un nuovo libro.

core-font-unreadable = { -brand-name } non è riuscito a leggere questo file. Scegli di nuovo il file di font.
core-font-damaged = Questo file di font è danneggiato. Scegli un altro file di font.
core-font-exists = { -brand-name } ha già un font di nome “{ $family }”.
core-font-too-many = { -brand-name } non può conservare altri font. Rimuovi prima un font.
core-font-not-kept = { -brand-name } non è riuscito a conservare il font. Riprova.
core-font-not-removed = { -brand-name } non è riuscito a rimuovere il font. Riprova.

core-smart-shelf-exists = Esiste già uno scaffale con questo nome.
core-smart-needs-name = Uno scaffale smart deve avere un nome.
core-smart-name-too-long = Il nome dello scaffale è troppo lungo. Usa un nome più breve.
core-smart-rules-too-long = Queste regole sono troppo lunghe. Rimuovi alcune regole.
core-smart-needs-rule = Uno scaffale smart deve avere almeno una regola e ogni regola deve essere completa.
core-smart-gone = Questo scaffale smart non esiste più. Crea un nuovo scaffale smart.
core-smart-too-many = Questa biblioteca ha troppi scaffali smart. Rimuovi prima uno scaffale smart.
core-smart-name-taken = Esiste già uno scaffale smart con questo nome.

core-spine-none = Il file del libro non ha un’immagine del dorso.
core-spine-not-image = Il dorso non è un’immagine JPEG, PNG, GIF, TIFF, WebP o BMP. Scegli un’altra immagine.
core-word-none = Non c’è nessuna parola da salvare.
core-notebook-search-too-long = La ricerca è troppo lunga: può avere al massimo { $max } caratteri.
core-service-book-error = { $title }: { $reason }

core-accent-american = Americano
core-accent-brazilian = Brasiliano
core-accent-british = Britannico
core-accent-british-scottish = Britannico · Scozzese
core-accent-chinese = Cinese
core-accent-czech = Ceco
core-accent-dutch = Olandese
core-accent-finnish = Finlandese
core-accent-flemish = Fiammingo
core-accent-french = Francese
core-accent-german = Tedesco
core-accent-italian = Italiano
core-accent-polish = Polacco
core-accent-russian = Russo
core-accent-spanish = Spagnolo

core-command-line-install-failed = { -brand-name } non è riuscito a installare readwyn-cli. Riprova oppure copia il comando ed eseguilo nel Terminale.
core-command-line-not-in-app = readwyn-cli fa parte di { -brand-name }.app. Installalo dall’app.
core-command-line-sandboxed = { -brand-name } non può installare readwyn-cli da solo. Copia il comando ed eseguilo nel Terminale.
