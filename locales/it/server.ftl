server-level-guest = Ospite
server-level-read = Lettura
server-level-admin = Amministratore
server-level-guest-summary = Leggere i libri. Non viene salvato nulla; ogni libro si apre in privato.
server-level-read-summary = In più, conservare l’avanzamento, le evidenziazioni, le note e Le mie parole, conservare i libri offline e sincronizzare un e-⁠reader.
server-level-admin-summary = Tutto, anche aggiungere e rimuovere libri, modificare i dettagli, le biblioteche e queste impostazioni.
server-level-read-summary-spoken = Leggere i libri e conservare l’avanzamento, le evidenziazioni, le note e Le mie parole, conservare i libri offline e sincronizzare un e-⁠reader.
server-level-admin-caution = Solo per un dispositivo di tua proprietà. Può eliminare libri e biblioteche per tutti i dispositivi.
server-access = l’accesso { $level }
server-ask-for = Chiedi { $access }…
server-ask-name-for = Chiedi a { $name } { $access }…
server-your-access-guest = Leggere ogni libro in privato. Non viene salvato nulla.
server-your-access-read = Leggere, conservare il punto di lettura, evidenziare, conservare i libri offline e sincronizzare un e-⁠reader.
server-your-access-admin = Tutto, anche aggiungere e rimuovere libri, modificare i dettagli, le biblioteche e le impostazioni del server.

server-key-unreadable = { -brand-name } non riesce a leggere la chiave salvata di questo server, quindi gli altri dispositivi non possono collegarsi. Potrebbe averla salvata una versione più recente di { -brand-name }, oppure la chiave è danneggiata. { -brand-name } conserva la chiave così com’è.
server-key-not-stored = { -brand-name } non riesce a leggere o salvare la chiave di questo server, quindi gli altri dispositivi non possono collegarsi. { $reason }
server-key-reset-reads = Ora { -brand-name } riesce a leggere la chiave salvata di questo server, quindi non crea una nuova chiave.
server-devices-connected = { $count ->
    [0] Nessun dispositivo collegato
    [one] 1 dispositivo collegato
    [many] { $count } di dispositivi collegati
   *[other] { $count } dispositivi collegati
}
server-requests = { $count ->
    [one] 1 chiede di collegarsi
    [many] { $count } chiedono di collegarsi
   *[other] { $count } chiedono di collegarsi
}
server-access-requests = { $count ->
    [one] 1 chiede un accesso più ampio
    [many] { $count } chiedono un accesso più ampio
   *[other] { $count } chiedono un accesso più ampio
}
server-requests-spoken = { $count ->
    [one] 1 dispositivo chiede di collegarsi
    [many] { $count } di dispositivi chiedono di collegarsi
   *[other] { $count } dispositivi chiedono di collegarsi
}
server-access-requests-spoken = { $count ->
    [one] 1 dispositivo chiede un accesso più ampio
    [many] { $count } di dispositivi chiedono un accesso più ampio
   *[other] { $count } dispositivi chiedono un accesso più ampio
}
server-part-spoken = { $part }.
server-listen-this-mac = { $system ->
    [mac] Solo questo Mac
   *[other] Solo questo computer
}
server-listen-all = Tutte le reti
server-listen-warning-all = { $system ->
    [mac] Qualsiasi dispositivo sulle tue reti può raggiungere questo Mac. Solo i dispositivi abbinati possono aprire le biblioteche.
   *[other] Qualsiasi dispositivo sulle tue reti può raggiungere questo computer. Solo i dispositivi abbinati possono aprire le biblioteche.
}
server-listen-warning-network = { $system ->
    [mac] Qualsiasi dispositivo sulla tua rete { $network } può raggiungere questo Mac. Solo i dispositivi abbinati possono aprire le biblioteche.
   *[other] Qualsiasi dispositivo sulla tua rete { $network } può raggiungere questo computer. Solo i dispositivi abbinati possono aprire le biblioteche.
}
server-listen-warning-address = { $system ->
    [mac] Qualsiasi dispositivo sulla rete di { $address } può raggiungere questo Mac. Solo i dispositivi abbinati possono aprire le biblioteche.
   *[other] Qualsiasi dispositivo sulla rete di { $address } può raggiungere questo computer. Solo i dispositivi abbinati possono aprire le biblioteche.
}

server-too-many-wrong-codes = Troppi codici errati. Crea un nuovo codice.
server-same-number = Consenti solo se { $name } mostra lo stesso numero.
server-sent-nothing = { -brand-name } ha chiuso la connessione senza inviare nulla.
server-pair-title-headless = Digita il codice che { $name } fornisce
server-pair-title = Digita il codice che { $name } mostra
server-pair-hint-headless = Su { $name }, esegui
server-pair-hint = Su { $name }: Impostazioni › Altri dispositivi › Abbina un dispositivo…

server-offline-books = { $count ->
    [0] { $system ->
        [mac] Nessun libro conservato su questo Mac
       *[other] Nessun libro conservato su questo computer
    }
    [one] { $system ->
        [mac] 1 libro conservato su questo Mac · { $size }
       *[other] 1 libro conservato su questo computer · { $size }
    }
    [many] { $system ->
        [mac] { $count } di libri conservati su questo Mac · { $size }
       *[other] { $count } di libri conservati su questo computer · { $size }
    }
   *[other] { $system ->
        [mac] { $count } libri conservati su questo Mac · { $size }
       *[other] { $count } libri conservati su questo computer · { $size }
    }
}
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
server-pending-books = { $count ->
    [one] L’avanzamento di 1 libro
    [many] L’avanzamento di { $count } di libri
   *[other] L’avanzamento di { $count } libri
}
server-pending-highlights = { $count ->
    [one] 1 evidenziazione
    [many] { $count } di evidenziazioni
   *[other] { $count } evidenziazioni
}
server-pending-bookmarks = { $count ->
    [one] 1 segnalibro
    [many] { $count } di segnalibri
   *[other] { $count } segnalibri
}
server-pending-words = { $count ->
    [one] 1 parola salvata
    [many] { $count } di parole salvate
   *[other] { $count } parole salvate
}
server-list-and = { $rest } e { $last }
server-pending-one = { $list } arriva a { $name } quando torna raggiungibile.
server-pending-many = { $list } arrivano a { $name } quando torna raggiungibile.
server-offline-refused = { $more ->
    [0] { $name } non ha accettato le modifiche che hai fatto offline a { $title }. Il libro mostra ciò che ha { $name }.
    [one] { $name } non ha accettato le modifiche che hai fatto offline a { $title } e a un altro libro. I libri mostrano ciò che ha { $name }.
    [many] { $name } non ha accettato le modifiche che hai fatto offline a { $title } e ad altri { $more } di libri. I libri mostrano ciò che ha { $name }.
   *[other] { $name } non ha accettato le modifiche che hai fatto offline a { $title } e ad altri { $more } libri. I libri mostrano ciò che ha { $name }.
}
server-offline-refused-untitled = { $count ->
    [one] { $name } non ha accettato le modifiche che hai fatto offline a 1 libro. Il libro mostra ciò che ha { $name }.
    [many] { $name } non ha accettato le modifiche che hai fatto offline a { $count } di libri. I libri mostrano ciò che ha { $name }.
   *[other] { $name } non ha accettato le modifiche che hai fatto offline a { $count } libri. I libri mostrano ciò che ha { $name }.
}
server-note-refused = { $name } non ha accettato la nota che hai scritto offline in { $title }. Resta qui finché non la copi o la chiudi.
server-notes-refused = { $count ->
    [one] { $name } non ha accettato 1 nota che hai scritto offline. Resta qui finché non la copi o la chiudi.
    [many] { $name } non ha accettato { $count } di note che hai scritto offline. Restano qui finché non le copi o le chiudi.
   *[other] { $name } non ha accettato { $count } note che hai scritto offline. Restano qui finché non le copi o le chiudi.
}
server-note-refused-copy = Copia

server-this-mac = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}
server-not-offline = { $title } non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
server-not-offline-untitled = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
server-waiting-for = In attesa di { $name }…
server-cant-reach = Impossibile raggiungere { $name }. Controlla che { $name } sia acceso, poi riprova.
server-connecting = Connessione in corso

server-fallback-name = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Un’altra copia di { -brand-name } sta usando le biblioteche di questo Mac.
   *[other] Un’altra copia di { -brand-name } sta usando le biblioteche di questo computer.
}
server-cannot-listen = Il server di { -brand-name } non può usare la porta { $port }. Chiudi il programma che la usa o scegli un’altra porta.
server-catalogue-cannot-listen = Il catalogo non può usare la porta { $port }. Chiudi il programma che la usa o scegli un’altra porta.
server-socket-folder-not-private = Una cartella di cui { -brand-name } ha bisogno è accessibile a un altro utente di questo computer. Riavvia questo computer.
server-turn-on-to-connect = Attiva il server di { -brand-name } per consentire ad altri dispositivi di collegarsi.
server-sharing-paused = { $system ->
    [mac] La condivisione è in pausa: questo Mac è su una rete su cui non hai scelto di condividere. Per abbinare un dispositivo, fai prima clic su “Condividi su questa rete” in Impostazioni › Altri dispositivi.
   *[other] La condivisione è in pausa: questo computer è su una rete su cui non hai scelto di condividere. Per abbinare un dispositivo, fai prima clic su “Condividi su questa rete” in Impostazioni › Altri dispositivi.
}
server-not-the-command-host = Questo processo non è l’host dei comandi di readwyn-cli. Avvia di nuovo readwyn-cli, poi riprova.
server-command-host-no-network = Ora le biblioteche sono gestite dall’host dei comandi di readwyn-cli, che non apre nessuna porta di rete. Apri { -brand-name } per attivare il server di { -brand-name }.
server-port-range = La porta deve essere compresa tra 1 e 65535.
server-not-an-ip = { $ip } non è un indirizzo IP. Inserisci un indirizzo come 192.168.1.20.
server-upload-interrupted = Il caricamento è stato interrotto. Avvialo di nuovo.
server-too-many-uploads = Questo dispositivo ha { $count } caricamenti in corso. Attendi che vengano aggiunti, poi inviane altri.
server-answer-not-sent = Il server di { -brand-name } non è riuscito a inviare la risposta. Riprova.
server-almost-out-of-space = { $name } ha quasi esaurito lo spazio.
server-removed-this-mac = { $name } ha rimosso questo dispositivo.
server-stopped-sharing = { $name } ha smesso di condividere le sue biblioteche. Attiva il server di { -brand-name } su { $name }, poi riprova.
server-only-the-app = Solo l’app su { $name } può farlo.
server-app-has-every-level = L’app di questo dispositivo ha tutti i livelli.
server-level-too-low = Questo dispositivo ha il livello { $level } su { $name }. Per questa operazione serve il livello { $needed }. Chiedi a { $name } il livello { $needed }.
server-call-too-large = Questo dispositivo ha il livello { $level } su { $name }. A questo livello una chiamata può avere al massimo { $size } MiB. Invia meno dati alla volta.
server-call-too-many-values = Questa chiamata contiene troppi valori per { $name }. Una chiamata può contenere al massimo { $count } valori. Invia meno dati alla volta.
server-other-version = Questo dispositivo ha un’altra versione di { -brand-name }.
server-call-unknown = { $name } ha una versione meno recente di { -brand-name } e non può farlo. Aggiorna { -brand-name } su { $name }.
server-device-name-too-long = Il nome di questo dispositivo è troppo lungo. Assegnagli un nome più breve.
server-device-id-not-valid = L’ID di questo dispositivo non è valido. Ripeti l’abbinamento di questo dispositivo.
server-other-macos-user = { $system ->
    [mac] Un altro utente di macOS non può usare queste biblioteche.
    [windows] Un altro utente di Windows non può usare queste biblioteche.
   *[other] Un altro utente di questo computer non può usare queste biblioteche.
}
server-must-pair-first = Questo dispositivo deve prima essere abbinato.
server-code-not-right-headless = Il codice non è corretto. Esegui di nuovo ryn-server code su { $name }.
server-code-not-right = Il codice non è corretto. Controllalo su { $name }.
server-no-code-headless = { $name } non ha un codice di abbinamento. Prima esegui lì ryn-server code.
server-no-code = { $name } non mostra un codice di abbinamento. Prima scegli lì “Abbina un dispositivo”.
server-blocked-headless = Troppi codici errati da questo dispositivo. Esegui di nuovo ryn-server code su { $name }.
server-blocked = Troppi codici errati da questo dispositivo. Crea un nuovo codice su { $name }.
server-key-did-not-match = La chiave di questo dispositivo non corrisponde al codice. Crea un nuovo codice, poi ripeti l’abbinamento.
server-key-not-valid = La chiave di questo dispositivo non è valida. Ripeti l’abbinamento di questo dispositivo.
server-too-many-requests = { $name } ha troppe richieste di abbinamento. Abbina invece con un codice.
server-request-waits = Un’altra richiesta di questo dispositivo è in attesa su { $name }. Prima rispondi lì.
server-request-not-open = La richiesta non è più aperta. Chiedi di nuovo.
server-request-changed = La richiesta è cambiata.
server-mac-not-paired = Il dispositivo non è abbinato. Abbinalo prima.
server-has-access-already = Questo dispositivo ha già { $access }.
server-sync-not-previewed = Questo dispositivo non ha creato l’anteprima di questa sincronizzazione. Apri di nuovo la sincronizzazione.
server-only-files-it-sends = Questo dispositivo può usare solo i file che invia. Non può usare un file di { $name }.
server-device-of-another-mac = Un dispositivo funziona con il computer a cui è collegato. Questo computer non può usare un dispositivo di { $name }.
server-device-copy-unknown = Questa copia del dispositivo è sconosciuta.
server-file-does-not-exist = Questo file non è più nelle biblioteche. Sincronizza di nuovo, poi riprova.
server-not-a-file-of-libraries = Questo file non è un file delle biblioteche, quindi il server di { -brand-name } non lo invia.
server-not-a-plain-file-name = “{ $name }” non è un nome di file semplice. Usa un nome senza cartella.
server-file-name-too-long = Il nome del file “{ $name }” è troppo lungo. Assegna al file un nome più breve, poi riprova.
server-upload-folder-not-valid = La cartella di caricamento di questa richiesta non è valida. Riprova.

server-reader-app-needs-name = Dai un nome all’app di lettura.
server-reader-app-removed = Questa app di lettura è stata rimossa.
server-catalogue-not-found = Questa pagina non è nel catalogo. Torna all’inizio del catalogo.
server-catalogue-could-not-answer = Il catalogo non è riuscito a rispondere a questa richiesta. Riprova.
server-catalogue-no-page = Questa pagina non è nel catalogo. Torna all’inizio del catalogo.
server-catalogue-sign-in = Questo catalogo richiede il nome utente e la password di un’app di lettura. Creali in { -brand-name } › Impostazioni › Altri dispositivi › App di lettura.
server-catalogue-too-many = Troppe connessioni. Riprova più tardi.
server-catalogue-bad-request = Il catalogo non conosce questa richiesta. Torna all’inizio del catalogo.
server-catalogue-moved = Il catalogo è stato spostato. Collegati di nuovo.
server-catalogue-other-name = { $system ->
    [mac] Questo Mac non fornisce il catalogo con questo nome. Usa il suo indirizzo o aggiungi il nome in { -brand-name } › Impostazioni › Altri dispositivi › App di lettura › Altri nomi.
   *[other] Questo computer non fornisce il catalogo con questo nome. Usa il suo indirizzo o aggiungi il nome in { -brand-name } › Impostazioni › Altri dispositivi › App di lettura › Altri nomi.
}
server-catalogue-name-bad = “{ $name }” non è un nome di computer. Un nome contiene lettere, cifre e trattini, con punti tra le sue parti, ad esempio mac.home.
server-catalogue-names-too-many = L’elenco può contenere al massimo { $count } nomi.
server-catalogue-off = Il catalogo è disattivato.
server-catalogue-read-only = Il catalogo è di sola lettura.
server-catalogue-other-site = Il catalogo risponde alle app di lettura, non alle pagine di un sito web.
server-catalogue-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}
server-catalogue-recent = Aggiunti di recente
server-catalogue-recent-summary = I libri aggiunti per ultimi.
server-catalogue-reading = In lettura ora
server-catalogue-all = Tutti i libri
server-catalogue-all-summary = { $books }, per titolo.
server-catalogue-search = Ricerca: { $words }
server-catalogue-search-library = Cerca nella biblioteca { $library } su { $name }
server-catalogue-by-author = Per autore
server-catalogue-by-author-summary = I libri di ogni autore.
server-catalogue-by-series = Per serie
server-catalogue-by-series-summary = I libri di ogni serie, nel loro ordine.
server-catalogue-by-shelf = Per scaffale
server-catalogue-by-shelf-summary = I libri di ogni scaffale.
server-catalogue-series-book = { $series }, libro { $number }
server-catalogue-epub3 = EPUB 3
server-catalogue-original = { $format } (originale)
server-showing-this-device-libraries = { $system ->
    [mac] Ora sono mostrate le biblioteche su questo Mac.
   *[other] Ora sono mostrate le biblioteche su questo computer.
}
server-code-not-made = Il codice non è stato creato. { $reason }
server-connection-not-changed = La connessione non è stata modificata. { $reason }
server-not-connected = { -brand-name } non si è collegato. { $reason }
server-not-loaded = { -brand-name } non ha potuto controllare la connessione. { $reason }
server-request-not-answered = La richiesta non ha ricevuto risposta. { $reason }
server-request-not-sent = La richiesta non è stata inviata. { $reason }
