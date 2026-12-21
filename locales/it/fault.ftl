## The faults of the computer: crates/ryn-api/src/fault.rs. A toast, a sheet, a report, or
## the state of a sync or a download shows each message (docs/storage.md, "Faults of the
## computer").

### A disk, a folder, or a file.

fault-disk-full = Il disco è pieno. Libera spazio sul disco, poi riprova.
fault-disk-error = Il disco non è riuscito a leggere o scrivere un file. Controlla il disco, poi riprova.
fault-no-access = { -brand-name } non ha l’autorizzazione per modificare un file o una cartella di cui ha bisogno. Dai l’accesso a { -brand-name }, poi riprova.
fault-read-only = Il disco è di sola lettura, quindi { -brand-name } non può salvare su di esso. Rendi il disco scrivibile, poi riprova.
fault-folder-gone = Una cartella di cui { -brand-name } ha bisogno non c’è più. Collega di nuovo il suo disco o rimetti a posto la cartella, poi riprova.
fault-file-gone = Un file di cui { -brand-name } ha bisogno non c’è più. Rimetti a posto il file, poi riprova.
fault-file-in-use = Un altro programma usa un file di cui { -brand-name } ha bisogno. Chiudi quel programma, poi riprova.
fault-low-memory = La memoria non è sufficiente. Esci da altre app, poi riprova.

### The network.

fault-network-lost = La connessione si è interrotta. Riprova quando la connessione funziona.
fault-network-slow = La connessione è troppo lenta. Riprova più tardi.
fault-network-offline = { $system ->
    [mac] Questo Mac non è collegato a internet. Collegati a internet, poi riprova.
   *[other] Questo computer non è collegato a internet. Collegati a internet, poi riprova.
}
fault-network-portal = La rete richiede l’accesso. Accedi alla rete in un browser, poi riprova.

### An e-reader.

fault-device-gone = L’e-⁠reader è stato scollegato. Collegalo di nuovo, poi riprova.
fault-device-read-only = L’e-⁠reader è di sola lettura, quindi { -brand-name } non può salvare su di esso. Rendi l’e-reader scrivibile, poi riprova.
