## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = Il server di { -brand-name } richiede { -brand-name }.app: macOS lo avvia dal pacchetto dell’app.
client-server-did-not-start = Il server di { -brand-name } non si è avviato. Riprova.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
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
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}

### The connection to another Mac.

client-enter-address = { $system ->
    [mac] Inserisci l’indirizzo dell’altro Mac.
   *[other] Inserisci l’indirizzo dell’altro computer.
}
client-cant-reach = Impossibile raggiungere { $name }. Controlla che { $name } sia acceso, poi riprova.
client-cant-reach-address = Impossibile raggiungere { $address }. Verifica che i due dispositivi siano sulla stessa rete e che il server di { -brand-name } sia attivo lì.
client-not-readwyn = Il dispositivo all’indirizzo { $address } non ha risposto come risponde il server di { -brand-name }. Controlla l’indirizzo, poi riprova.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = { $path }: il socket appartiene a un altro utente
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = l’altro dispositivo ha smesso di rispondere
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = Una modifica in attesa dell’altro dispositivo viene da una versione più recente di { -brand-name }. Aggiorna { -brand-name } per inviarla insieme alle modifiche successive.
client-other-mac-unreachable = { $system ->
    [mac] Impossibile raggiungere l’altro Mac. Controlla che sia acceso, poi riprova.
   *[other] Impossibile raggiungere l’altro computer. Controlla che sia acceso, poi riprova.
}
client-connect-first = { $system ->
    [mac] Prima collegati all’altro Mac.
   *[other] Prima collegati all’altro computer.
}
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] A questa richiesta risponde questo Mac, non il Mac con le biblioteche. Riprova.
   *[other] A questa richiesta risponde questo computer, non il computer con le biblioteche. Riprova.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] In attesa che { $name } consenta l’accesso a questo Mac.
   *[other] In attesa che { $name } consenta l’accesso a questo computer.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] Dispositivo trovato: { $name }. Deve prima conoscere questo Mac.
   *[other] Dispositivo trovato: { $name }. Deve prima conoscere questo computer.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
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

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] I libri di questo Mac sono sempre disponibili.
   *[other] I libri di questo computer sono sempre disponibili.
}
client-not-offline = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
client-book-not-open = Il libro non è aperto. Apri di nuovo il libro.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = { $system ->
    [mac] Impossibile ripristinare l’evidenziazione finché l’altro Mac non è raggiungibile. Riprova quando torna raggiungibile.
   *[other] Impossibile ripristinare l’evidenziazione finché l’altro computer non è raggiungibile. Riprova quando torna raggiungibile.
}
client-choose-calibre-folder = Scegli la cartella della biblioteca di calibre.
# The folder of an import from calibre has no file.
client-folder-empty = La cartella { $folder } è vuota
client-no-device = Nessun dispositivo è collegato.
client-preview-out-of-date = Questa anteprima non è aggiornata. Apri di nuovo la sincronizzazione.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = La copia del dispositivo non è stata caricata.
client-device-changed = Il dispositivo è cambiato durante la sincronizzazione. Apri di nuovo la sincronizzazione.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it (`docs/security.md`).
client-device-link = Un file o una cartella sul dispositivo è un link a un altro posto. { -brand-name } non scrive attraverso un link. Rimuovi il link, poi riprova.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = { $system ->
    [mac] L’altro Mac non ha più la copia dell’e-⁠reader. Riprova.
   *[other] L’altro computer non ha più la copia dell’e-⁠reader. Riprova.
}
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = L’altro dispositivo non ha indicato una pagina web per consentire l’accesso.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title.
client-device-name-too-long = { $system ->
    [mac] Il nome del suo file sul dispositivo è troppo lungo per una copia sull’altro Mac, quindi { -brand-name } lascia il file invariato. Per sincronizzare tutto il libro, collega il dispositivo al Mac della biblioteca.
   *[other] Il nome del suo file sul dispositivo è troppo lungo per una copia sull’altro computer, quindi { -brand-name } lascia il file invariato. Per sincronizzare tutto il libro, collega il dispositivo al computer della biblioteca.
}
