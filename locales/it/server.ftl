## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Ospite
server-level-read = Lettura
server-level-admin = Amministratore
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Leggere i libri. Non viene salvato nulla; ogni libro si apre in privato.
server-level-read-summary = In più, conservare l’avanzamento, le evidenziazioni, le note e Le mie parole, conservare i libri offline e sincronizzare un Kobo.
server-level-admin-summary = Tutto, anche aggiungere e rimuovere libri, modificare i dettagli, le biblioteche e queste impostazioni.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Leggere i libri e conservare l’avanzamento, le evidenziazioni, le note e Le mie parole, conservare i libri offline e sincronizzare un Kobo.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Solo per un dispositivo di tua proprietà. Può eliminare libri e biblioteche per tutti i dispositivi.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = l’accesso { $level }
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = Chiedi { $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = Chiedi a { $name } { $access }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Leggere ogni libro in privato. Non viene salvato nulla.
server-your-access-read = Leggere, conservare il punto di lettura, evidenziare, conservare i libri offline e sincronizzare un Kobo.
server-your-access-admin = Tutto, anche aggiungere e rimuovere libri, modificare i dettagli, le biblioteche e le impostazioni del server.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } non riesce a leggere la chiave salvata di questo server, quindi gli altri dispositivi non possono collegarsi. Potrebbe averla salvata una versione più recente di { -brand-name }, oppure la chiave è danneggiata. { -brand-name } conserva la chiave così com’è.
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = Ora { -brand-name } riesce a leggere la chiave salvata di questo server, quindi non crea una nuova chiave.
server-devices-connected = { $count ->
    [0] Nessun dispositivo collegato
    [one] 1 dispositivo collegato
    [many] { $count } di dispositivi collegati
   *[other] { $count } dispositivi collegati
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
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
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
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
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] Solo questo Mac
   *[other] Solo questo computer
}
server-listen-all = Tutte le reti
# The warning under "Network" while other computers can reach the server.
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

### Pairing.

server-too-many-wrong-codes = Troppi codici errati. Crea un nuovo codice.
# The check of a pairing number before Allow.
server-same-number = Consenti solo se { $name } mostra lo stesso numero.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } ha chiuso la connessione senza inviare nulla.
# The heading of the code entry.
server-pair-title-headless = Digita il codice che { $name } fornisce
server-pair-title = Digita il codice che { $name } mostra
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = Su { $name }, esegui
server-pair-hint = Su { $name }: Impostazioni › Altri dispositivi › Abbina un dispositivo…

### The books and the changes on this computer.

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
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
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
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } e { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list } arriva a { $name } quando torna raggiungibile.
server-pending-many = { $list } arrivano a { $name } quando torna raggiungibile.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } non ha accettato le modifiche che hai fatto offline a { $title }. Il libro mostra ciò che ha { $name }.
    [one] { $name } non ha accettato le modifiche che hai fatto offline a { $title } e a un altro libro. I libri mostrano ciò che ha { $name }.
    [many] { $name } non ha accettato le modifiche che hai fatto offline a { $title } e ad altri { $more } di libri. I libri mostrano ciò che ha { $name }.
   *[other] { $name } non ha accettato le modifiche che hai fatto offline a { $title } e ad altri { $more } libri. I libri mostrano ciò che ha { $name }.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] { $name } non ha accettato le modifiche che hai fatto offline a 1 libro. Il libro mostra ciò che ha { $name }.
    [many] { $name } non ha accettato le modifiche che hai fatto offline a { $count } di libri. I libri mostrano ciò che ha { $name }.
   *[other] { $name } non ha accettato le modifiche che hai fatto offline a { $count } libri. I libri mostrano ciò che ha { $name }.
}

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}
# The toast of a book that is not available offline.
server-not-offline = { $title } non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
# The same toast for a book without a known title.
server-not-offline-untitled = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
# The button of a request to the other Mac while the request waits.
server-waiting-for = In attesa di { $name }…
# The error of Try Again.
server-cant-reach = Impossibile raggiungere { $name }. Controlla che { $name } sia acceso, poi riprova.
# The status while the app connects again.
server-connecting = Connessione in corso

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Un altro processo occupa le biblioteche di questo Mac.
   *[other] Un altro processo occupa le biblioteche di questo computer.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = Il server di { -brand-name } non può usare la porta { $port }. Chiudi il programma che la usa o scegli un’altra porta.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = Il catalogo non può usare la porta { $port }. Chiudi il programma che la usa o scegli un’altra porta.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = Una cartella di cui { -brand-name } ha bisogno è accessibile a un altro utente di questo computer. Riavvia questo computer.
server-turn-on-to-connect = Attiva il server di { -brand-name } per consentire ad altri dispositivi di collegarsi.
server-not-the-command-host = Questo processo non è l’host dei comandi di readwyn-cli. Avvia di nuovo readwyn-cli, poi riprova.
server-command-host-no-network = Ora le biblioteche sono gestite dall’host dei comandi di readwyn-cli, che non apre nessuna porta di rete. Apri { -brand-name } per attivare il server di { -brand-name }.
server-port-range = La porta deve essere compresa tra 1 e 65535.
server-not-an-ip = { $ip } non è un indirizzo IP. Inserisci un indirizzo come 192.168.1.20.
server-upload-interrupted = Il caricamento è stato interrotto. Avvialo di nuovo.
server-too-many-uploads = Questo Mac ha { $count } caricamenti in corso. Attendi che vengano aggiunti, poi inviane altri.
server-answer-not-sent = Il server di { -brand-name } non è riuscito a inviare la risposta. Riprova.
server-almost-out-of-space = { $name } ha quasi esaurito lo spazio.
server-removed-this-mac = { $name } ha rimosso questo Mac.
server-stopped-sharing = { $name } ha smesso di condividere le sue biblioteche. Attiva il server di { -brand-name } su { $name }, poi riprova.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Solo l’app su { $name } può farlo.
server-app-has-every-level = L’app di questo Mac ha tutti i livelli.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = Questo Mac ha il livello { $level } su { $name }. Per questa operazione serve il livello { $needed }. Chiedi a { $name } il livello { $needed }.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = Questo Mac ha il livello { $level } su { $name }. A questo livello una chiamata può avere al massimo { $size } MiB. Invia meno dati alla volta.
server-call-too-many-values = Questa chiamata contiene troppi valori per { $name }. Una chiamata può contenere al massimo { $count } valori. Invia meno dati alla volta.
server-other-version = Questo Mac ha un’altra versione di { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } ha una versione meno recente di { -brand-name } e non può farlo. Aggiorna { -brand-name } su { $name }.
server-device-name-too-long = Il nome di questo dispositivo è troppo lungo. Assegnagli un nome più breve.
server-device-id-not-valid = L’ID di questo dispositivo non è valido. Ripeti l’abbinamento di questo dispositivo.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Un altro utente di macOS non può usare queste biblioteche.
    [windows] Un altro utente di Windows non può usare queste biblioteche.
   *[other] Un altro utente di questo computer non può usare queste biblioteche.
}
server-must-pair-first = Questo Mac deve prima essere abbinato.
server-code-not-right-headless = Il codice non è corretto. Esegui di nuovo ryn-server code su { $name }.
server-code-not-right = Il codice non è corretto. Controllalo su { $name }.
server-no-code-headless = { $name } non ha un codice di abbinamento. Prima esegui lì ryn-server code.
server-no-code = { $name } non mostra un codice di abbinamento. Prima scegli lì “Abbina un dispositivo”.
server-blocked-headless = Troppi codici errati da questo Mac. Esegui di nuovo ryn-server code su { $name }.
server-blocked = Troppi codici errati da questo Mac. Crea un nuovo codice su { $name }.
server-key-did-not-match = La chiave di questo Mac non corrisponde al codice. Crea un nuovo codice, poi ripeti l’abbinamento.
server-key-not-valid = La chiave di questo Mac non è valida. Ripeti l’abbinamento di questo Mac.
server-too-many-requests = { $name } ha troppe richieste di abbinamento. Abbina invece con un codice.
server-request-waits = Un’altra richiesta di questo Mac è in attesa su { $name }. Prima rispondi lì.
server-request-not-open = La richiesta non è più aperta. Chiedi di nuovo.
server-request-changed = La richiesta è cambiata.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = { $system ->
    [mac] Il Mac non è abbinato. Abbinalo prima.
   *[other] Il computer non è abbinato. Abbinalo prima.
}
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = Questo Mac ha già { $access }.
server-sync-not-previewed = Questo Mac non ha creato l’anteprima di questa sincronizzazione. Apri di nuovo la sincronizzazione.
server-only-files-it-sends = Questo Mac può usare solo i file che invia. Non può usare un file di { $name }.
server-device-of-another-mac = Un dispositivo funziona con il computer a cui è collegato. Questo Mac non può usare un dispositivo di { $name }.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = Questa copia del dispositivo è sconosciuta.
server-file-does-not-exist = Questo file non è più nelle biblioteche. Sincronizza di nuovo, poi riprova.
server-not-a-file-of-libraries = Questo file non è un file delle biblioteche, quindi il server di { -brand-name } non lo invia.
server-not-a-plain-file-name = “{ $name }” non è un nome di file semplice. Usa un nome senza cartella.
server-upload-folder-not-valid = La cartella di caricamento di questa richiesta non è valida. Riprova.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Dai un nome all’app di lettura.
server-reader-app-removed = Questa app di lettura è stata rimossa.
server-catalogue-not-found = Questa pagina non è nel catalogo. Torna all’inizio del catalogo.
server-catalogue-could-not-answer = Il catalogo non è riuscito a rispondere a questa richiesta. Riprova.
server-catalogue-no-page = Questa pagina non è nel catalogo. Torna all’inizio del catalogo.
server-catalogue-sign-in = Questo catalogo richiede il nome utente e la password di un’app di lettura. Creali in { -brand-name } › Impostazioni › Altri dispositivi › App di lettura.
server-catalogue-too-many = Troppe connessioni. Riprova più tardi.
server-catalogue-bad-request = Il catalogo non conosce questa richiesta. Torna all’inizio del catalogo.
server-catalogue-moved = Il catalogo è stato spostato. Collegati di nuovo.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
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
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, per titolo.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Ricerca: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Cerca nella biblioteca { $library } su { $name }
server-catalogue-by-author = Per autore
server-catalogue-by-author-summary = I libri di ogni autore.
server-catalogue-by-series = Per serie
server-catalogue-by-series-summary = I libri di ogni serie, nel loro ordine.
server-catalogue-by-shelf = Per scaffale
server-catalogue-by-shelf-summary = I libri di ogni scaffale.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, libro { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (originale)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] Ora sono mostrate le biblioteche su questo Mac.
   *[other] Ora sono mostrate le biblioteche su questo computer.
}
