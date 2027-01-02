window-place-library = Biblioteca
window-place-notebook = Quaderno
window-place-stats = Statistiche
window-place-health = Pulizia
window-place-sync = Sincronizzazione
window-place-settings = Impostazioni
window-place-library-spoken = { $count ->
    [one] Biblioteca, 1 libro
    [many] Biblioteca, { $shown } di libri
   *[other] Biblioteca, { $shown } libri
}
window-place-notebook-spoken = { $count ->
    [one] Quaderno, 1 evidenziazione
    [many] Quaderno, { $shown } di evidenziazioni
   *[other] Quaderno, { $shown } evidenziazioni
}
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 parola
    [many] { $shown } di parole
   *[other] { $shown } parole
}
window-place-notebook-description = Le mie parole e le tue note sui libri
window-place-year-review-description = Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
window-place-year-review-description-books = { $count ->
    [one] 1 libro finito. Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
    [many] { $count } di libri finiti. Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
   *[other] { $count } libri finiti. Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
}
window-year-review-line = { $count ->
    [one] 1 libro · Guarda l’anno
    [many] { $count } di libri · Guarda l’anno
   *[other] { $count } libri · Guarda l’anno
}
window-year-review-line-see = Guarda il tuo anno
window-sync-description = { $device }: Espelli il dispositivo, le opzioni di questo dispositivo e la revisione delle sue modifiche.
window-place-health-spoken = { $count ->
    [one] Pulizia, 1 risultato
    [many] Pulizia, { $shown } di risultati
   *[other] Pulizia, { $shown } risultati
}
window-show-sidebar = Mostra barra laterale
window-sidebar = Barra laterale
window-title = { -brand-name }
window-search-placeholder = Cerca titoli, autori, serie
window-search-spoken = Cerca titoli, autori, serie
window-shelf-name-placeholder = Nuovo scaffale
window-find-author-placeholder = Trova un autore
window-find-tag-placeholder = Trova un tag
window-review-placeholder = Cosa ne hai pensato del libro?
window-search-description = F1 elenca i tasti della finestra.

window-no-library = Nessuna biblioteca
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, una biblioteca di { $device }, accesso: { $level }
window-switcher-switch-or-create = Passa a un’altra o creane una nuova
window-switcher-description-remote = Scegli una biblioteca. Il tuo accesso: { $access }
window-libraries-here = { $system ->
    [mac] Biblioteche su questo Mac
   *[other] Biblioteche su questo computer
}
window-create-library = Crea biblioteca…
window-import-calibre = Importa da calibre…
window-use-libraries-here = { $system ->
    [mac] Usa le biblioteche su questo Mac
   *[other] Usa le biblioteche su questo computer
}
window-use-libraries-other = Usa le biblioteche su un altro computer…
window-manage-libraries = Gestisci biblioteche…
window-no-device = Nessun dispositivo
window-pair-deny = Rifiuta
window-pair-allow = Consenti
window-device-access = Consenti l’accesso…
window-device-open-sync = Apri Sincronizzazione
window-device-review = Rivedi le modifiche
window-device-more = Altro per questo dispositivo
window-device-more-spoken = Altro per { $device }
window-device-menu-sync = Sincronizzazione
window-eject-device = Espelli { $name }
window-importing-calibre = Importazione da calibre in corso
window-quit-importing-title = Vuoi interrompere l’importazione da calibre e uscire?
window-quit-importing-device-title = Vuoi interrompere l’importazione da { $device } e uscire?
window-quit-importing-text = { $count ->
    [one] L’importazione si interrompe dopo il libro attuale. Il libro arrivato resta in “{ $library }”.
    [many] L’importazione si interrompe dopo il libro attuale. I { $count } di libri arrivati restano in “{ $library }”.
   *[other] L’importazione si interrompe dopo il libro attuale. I { $count } libri arrivati restano in “{ $library }”.
}
window-quit-imports-title = Vuoi interrompere le importazioni e uscire?
window-quit-imports-text = Ogni importazione si interrompe dopo il suo libro attuale. I libri arrivati restano nelle loro biblioteche.
window-quit-importing-keep = Continua a importare
window-quit-importing-quit = Interrompi ed esci
window-quit-stopping-import = Interruzione dell’importazione…
window-quit-merge-title = Vuoi interrompere l’unione e uscire?
window-quit-split-title = Vuoi interrompere la divisione e uscire?
window-quit-add-title = Vuoi interrompere l’aggiunta dei libri e uscire?
window-quit-fetch-title = Vuoi interrompere il recupero dei dettagli dei libri e uscire?
window-quit-covers-title = Vuoi interrompere la ricerca delle copertine e uscire?
window-quit-count-title = Vuoi interrompere il conteggio delle parole e uscire?
window-quit-convert-title = Vuoi interrompere la conversione dei libri e uscire?
window-quit-check-title = Vuoi interrompere il controllo dei file dei libri e uscire?
window-quit-sync-title = Vuoi interrompere la sincronizzazione e uscire?
window-quit-send-title = Vuoi interrompere l’invio al dispositivo e uscire?
window-quit-remove-title = Vuoi interrompere la rimozione del libro dal dispositivo e uscire?
window-quit-eject-title = Vuoi interrompere l’espulsione del dispositivo e uscire?
window-quit-restore-title = Vuoi interrompere il ripristino del backup e uscire?
window-quit-goodreads-title = Vuoi interrompere l’importazione da Goodreads e uscire?
window-quit-offline-title = Vuoi interrompere il download del libro e uscire?
window-quit-tasks-title = Vuoi interrompere queste attività e uscire?
window-quit-whole-text = Se l’operazione non è completa, i tuoi libri restano come sono.
window-quit-parts-text = Ciò che è già stato fatto resta.
window-quit-search-text = Ciò che una ricerca ha trovato finora non viene aggiunto ai tuoi libri. Puoi ripetere la ricerca più tardi.
window-quit-device-text = Prima di chiudersi, { -brand-name } finisce di scrivere sul dispositivo, per un minuto al massimo. Tieni il dispositivo collegato fino alla chiusura di { -brand-name }.
window-quit-tasks-device-text = Ciò che è già stato fatto resta. Se un dispositivo è collegato, tienilo collegato fino alla chiusura di { -brand-name }.
window-quit-tasks-keep = Continua a lavorare
window-quit-tasks-quit = Interrompi ed esci
window-quit-stopping-tasks = Interruzione delle attività…
window-quit-lost-notes-title = { $count ->
    [one] La tua nota non è salvata.
    [many] Le tue note non sono salvate.
   *[other] Le tue note non sono salvate.
}
window-quit-lost-notes-text = { $count ->
    [one] { -brand-name } non può salvarla né nella biblioteca né su questo computer. Se esci adesso, la nota andrà persa.
    [many] { -brand-name } non può salvarle né nella biblioteca né su questo computer. Se esci adesso, le note andranno perse.
   *[other] { -brand-name } non può salvarle né nella biblioteca né su questo computer. Se esci adesso, le note andranno perse.
}
window-quit-lost-reviews-title = { $count ->
    [one] La tua recensione non è salvata.
    [many] Le tue recensioni non sono salvate.
   *[other] Le tue recensioni non sono salvate.
}
window-quit-lost-reviews-text = { $count ->
    [one] { -brand-name } non può salvarla né nella biblioteca né su questo computer. Se esci adesso, la recensione andrà persa.
    [many] { -brand-name } non può salvarle né nella biblioteca né su questo computer. Se esci adesso, le recensioni andranno perse.
   *[other] { -brand-name } non può salvarle né nella biblioteca né su questo computer. Se esci adesso, le recensioni andranno perse.
}
window-quit-lost-both-title = Le tue note e recensioni non sono salvate.
window-quit-lost-both-text = { -brand-name } non può salvarle né nella biblioteca né su questo computer. Se esci adesso, le note e le recensioni andranno perse.
window-quit-lost-quit = Esci comunque
window-quit-lost-cancel = Annulla
window-quit-saving-title = Salvataggio delle modifiche ancora in corso
window-quit-saving-text = Se esci adesso, le modifiche non salvate andranno perse.
window-quit-saving-keep = Continua ad aspettare
window-quit-saving-quit = Esci comunque
window-waiting-to-send = In attesa di invio

window-guest-private = Lettura privata
window-guest-badge = OSPITE
window-guest-connected-line = Collegato a { $name }
window-guest-unreachable-line = Impossibile raggiungere { $name }
window-guest-open = Puoi aprire e leggere ogni libro
window-guest-nothing-saved = Non viene salvato nulla: niente avanzamento, evidenziazioni o valutazioni

window-toast-error = Errore
window-toast-dismiss = Chiudi
window-toast-undo = Annulla modifica
window-toast-held-spoken = { $text } Annulla modifica è nell’avviso.
window-toast-more-failures = { $more ->
    [one] { $shown } E 1 altro problema.
    [many] { $shown } E altri { $more } di problemi.
   *[other] { $shown } E altri { $more } problemi.
}
window-chooser-opens = Apertura del selettore di file…
window-chooser-failed = { $system ->
    [mac] Il selettore di file non si è aperto. Riavvia { -brand-name }, poi riprova.
    [windows] { -brand-name } non ha ricevuto alcun file o cartella dal selettore di file. Scegline uno su un disco di questo computer, poi riprova.
   *[other] Il selettore di file non si è aperto. Installa xdg-desktop-portal-gtk, poi riprova.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, biblioteche su { $name }
window-switcher-description-remote-read = Scegli una biblioteca. Con Lettura puoi impostare lo stato di lettura di un libro, conservare il punto di lettura, evidenziare, conservare i libri offline e sincronizzare un e-⁠reader.
window-connection-description = Apre Altri dispositivi nelle Impostazioni: la connessione, il tuo accesso e Scollega.
window-device-status-spoken = { $device }, { $line }. { $action } è nella barra laterale: premi { $back } tre volte dalla ricerca.
window-pair-request-spoken = { $name } chiede di collegarsi, con il numero di abbinamento { $number }. Consenti e Rifiuta sono nella barra laterale: { $back } dalla ricerca porta lì. Puoi scegliere il suo accesso anche in Altri dispositivi nelle Impostazioni.
window-remote-status-spoken = Ora sono mostrate le biblioteche su { $name }.
window-library-opened-spoken = Ora la finestra mostra { $place }.
window-keys-spoken = Tab passa dalla barra laterale alla ricerca e ai libri e { $back } torna indietro. La barra laterale contiene Biblioteca, Quaderno con le tue evidenziazioni e Le mie parole, Statistiche e Sincronizzazione, con la revisione di un e-⁠reader ed Espelli il dispositivo. I tasti freccia passano da un libro all’altro e A capo apre la pagina di un libro. { $menu } apre il menu di un libro. { $search } va alla ricerca. { $add } aggiunge libri. { $settings } apre Impostazioni, con le voci, gli e-⁠reader e gli altri dispositivi. Esc torna alla biblioteca. F1 ripete questi tasti.
window-keys-notebook-spoken = Sulle schede, Freccia sinistra e freccia destra mostrano Evidenziazioni o Le mie parole. Tab passa alla ricerca, ai libri e all’elenco. Nell’elenco, Freccia su e freccia giù passano da un elemento all’altro. Su un’evidenziazione, A capo porta alle sue azioni. Su una parola, A capo mostra la sua voce completa e Tab passa a Rimuovi. Esc torna alla biblioteca. F1 ripete questi tasti.
window-keys-book-spoken = Tab passa tra le azioni del libro e alle sue schede e { $back } torna indietro. Sulle schede, Freccia sinistra e freccia destra mostrano Panoramica, Evidenziazioni, Recensione e Dettagli. Panoramica contiene gli scaffali del libro. Esc torna alla biblioteca. F1 ripete questi tasti.
window-keys-filter-spoken = Tab passa alla casella di controllo o alla sezione successiva e { $back } torna indietro. Spazio spunta una casella di controllo o sceglie un’opzione. In una sezione di opzioni, Freccia sinistra e freccia destra passano da un’opzione all’altra. Esc chiude il filtro. F1 ripete questi tasti.
window-keys-place-spoken = Tab passa attraverso questa pagina e poi la barra laterale e { $back } torna indietro. Esc torna alla biblioteca. { $search } va alla ricerca. { $settings } apre Impostazioni. F1 ripete questi tasti.
window-start-failed-title = Impossibile avviare { -brand-name }
window-start-failed-text = { $reason } Esci da { -brand-name } e aprilo di nuovo.
window-start-failed-quit = Esci
window-start-failed-no-window = Il sistema non ha aperto una finestra per { -brand-name }.
