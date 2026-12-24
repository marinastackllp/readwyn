client-server-needs-app = Il server di { -brand-name } richiede { -brand-name }.app: macOS lo avvia dal pacchetto dell’app.
client-server-did-not-start = Il server di { -brand-name } non si è avviato. Riprova.
client-bad-answer = { $name } ha inviato una risposta che questa versione di { -brand-name } non riesce a leggere. Aggiorna { -brand-name } su entrambi i dispositivi.
client-server-did-not-stop = Il server di { -brand-name } non si è arrestato. Chiudilo in Monitoraggio Attività.
client-server-switch-in-the-app = Attiva o disattiva il server di { -brand-name } in { -brand-name }: readwyn-cli non gestisce le biblioteche.
client-choose-this-mac-for-server = { $system ->
    [mac] Per attivare il server di { -brand-name }, scegli Questo Mac nel menu Mostra le biblioteche di.
   *[other] Per attivare il server di { -brand-name }, scegli Questo computer nel menu Mostra le biblioteche di.
}
client-libraries-held = { $system ->
    [mac] Un altro processo occupa le biblioteche di questo Mac.
   *[other] Un altro processo occupa le biblioteche di questo computer.
}
client-this-mac = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}

client-enter-address = { $system ->
    [mac] Inserisci l’indirizzo dell’altro Mac.
   *[other] Inserisci l’indirizzo dell’altro computer.
}
client-cant-reach = Impossibile raggiungere { $name }. Controlla che { $name } sia acceso, poi riprova.
client-cant-reach-address = Impossibile raggiungere { $address }. Verifica che i due dispositivi siano sulla stessa rete e che il server di { -brand-name } sia attivo lì.
client-not-readwyn = Il dispositivo all’indirizzo { $address } non ha risposto come risponde il server di { -brand-name }. Controlla l’indirizzo, poi riprova.
client-socket-of-another-user = { $path }: il socket appartiene a un altro utente
client-stopped-answering = l’altro dispositivo ha smesso di rispondere
client-queue-newer = Una modifica in attesa dell’altro dispositivo viene da una versione più recente di { -brand-name }. Aggiorna { -brand-name } per inviarla insieme alle modifiche successive.
client-other-mac-unreachable = { $system ->
    [mac] Impossibile raggiungere l’altro Mac. Controlla che sia acceso, poi riprova.
   *[other] Impossibile raggiungere l’altro computer. Controlla che sia acceso, poi riprova.
}
client-connect-first = { $system ->
    [mac] Prima collegati all’altro Mac.
   *[other] Prima collegati all’altro computer.
}
client-not-here = { $system ->
    [mac] A questa richiesta risponde questo Mac, non il Mac con le biblioteche. Riprova.
   *[other] A questa richiesta risponde questo computer, non il computer con le biblioteche. Riprova.
}

client-waiting-to-allow = { $system ->
    [mac] In attesa che { $name } consenta l’accesso a questo Mac.
   *[other] In attesa che { $name } consenta l’accesso a questo computer.
}
client-needs-to-know = { $system ->
    [mac] Dispositivo trovato: { $name }. Deve prima conoscere questo Mac.
   *[other] Dispositivo trovato: { $name }. Deve prima conoscere questo computer.
}
client-did-not-allow = { $name } non ha consentito { $access }.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } non ha consentito l’accesso a questo Mac.
   *[other] { $name } non ha consentito l’accesso a questo computer.
}
client-removed-this-mac = { $system ->
    [mac] { $name } ha rimosso questo Mac. Ripeti l’abbinamento.
   *[other] { $name } ha rimosso questo computer. Ripeti l’abbinamento.
}
client-not-the-paired = { $system ->
    [mac] Questo non è il dispositivo { $name } abbinato a questo Mac.
   *[other] Questo non è il dispositivo { $name } abbinato a questo computer.
}
client-not-the-asked = { $system ->
    [mac] Questo non è il dispositivo { $name } con cui questo Mac ha chiesto di abbinarsi. Controlla l’indirizzo, poi ripeti l’abbinamento.
   *[other] Questo non è il dispositivo { $name } con cui questo computer ha chiesto di abbinarsi. Controlla l’indirizzo, poi ripeti l’abbinamento.
}
client-code-not-right = Il codice non è corretto. Controllalo su { $name }.
client-mac-paired = Il Mac è abbinato.
client-forget-only-another-key = { $system ->
    [mac] Questo Mac può dimenticare solo un dispositivo che ha mostrato un’altra chiave.
   *[other] Questo computer può dimenticare solo un dispositivo che ha mostrato un’altra chiave.
}
client-no-access-request-here = { $system ->
    [mac] Per le biblioteche di questo Mac non serve una richiesta di accesso: questo Mac ha tutti i livelli.
   *[other] Per le biblioteche di questo computer non serve una richiesta di accesso: questo computer ha tutti i livelli.
}
client-guest-needs-read = { $system ->
    [mac] Questo Mac ha il livello Ospite su { $name }. Serve il livello Lettura.
   *[other] Questo computer ha il livello Ospite su { $name }. Serve il livello Lettura.
}

client-books-always-available = { $system ->
    [mac] I libri di questo Mac sono sempre disponibili.
   *[other] I libri di questo computer sono sempre disponibili.
}
client-not-offline = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
client-book-not-open = Il libro non è aperto. Apri di nuovo il libro.
client-highlight-cannot-come-back = { $system ->
    [mac] Impossibile ripristinare l’evidenziazione finché l’altro Mac non è raggiungibile. Riprova quando torna raggiungibile.
   *[other] Impossibile ripristinare l’evidenziazione finché l’altro computer non è raggiungibile. Riprova quando torna raggiungibile.
}
client-choose-calibre-folder = Scegli la cartella della biblioteca di calibre.
client-folder-empty = La cartella { $folder } è vuota
client-file-too-large = “{ $name }” è troppo grande da inviare all’altro dispositivo: il limite è { $size } GB.
client-no-device = Nessun dispositivo è collegato.
client-preview-out-of-date = Questa anteprima non è aggiornata. Apri di nuovo la sincronizzazione.
client-copy-not-uploaded = La copia del dispositivo non è stata caricata.
client-device-changed = Il dispositivo è cambiato durante la sincronizzazione. Apri di nuovo la sincronizzazione.
client-device-link = Un file o una cartella sul dispositivo è un link a un altro posto. { -brand-name } non scrive attraverso un link. Rimuovi il link, poi riprova.
client-device-copy-gone = { $system ->
    [mac] L’altro Mac non ha più la copia dell’e-⁠reader. Riprova.
   *[other] L’altro computer non ha più la copia dell’e-⁠reader. Riprova.
}
client-connect-page-not-web = L’altro dispositivo non ha indicato una pagina web per consentire l’accesso.
client-device-name-too-long = { $system ->
    [mac] Il nome del suo file sul dispositivo è troppo lungo per una copia sull’altro Mac, quindi { -brand-name } lascia il file invariato. Per sincronizzare tutto il libro, collega il dispositivo al Mac della biblioteca.
   *[other] Il nome del suo file sul dispositivo è troppo lungo per una copia sull’altro computer, quindi { -brand-name } lascia il file invariato. Per sincronizzare tutto il libro, collega il dispositivo al computer della biblioteca.
}
