## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Biblioteca
window-place-notebook = Quaderno
window-place-stats = Statistiche
window-place-health = Pulizia
window-place-sync = Sincronizzazione
window-place-settings = Impostazioni
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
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
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 parola
    [many] { $shown } di parole
   *[other] { $shown } parole
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = Le mie parole e le tue note sui libri
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] 1 libro finito. Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
    [many] { $count } di libri finiti. Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
   *[other] { $count } libri finiti. Una breve storia del tuo anno, scheda per scheda. Ogni anno è in Statistiche.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] 1 libro · Guarda l’anno
    [many] { $count } di libri · Guarda l’anno
   *[other] { $count } libri · Guarda l’anno
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = Guarda il tuo anno
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: Espelli il dispositivo, le opzioni di questo dispositivo e la revisione delle sue modifiche.
window-place-health-spoken = { $count ->
    [one] Pulizia, 1 risultato
    [many] Pulizia, { $shown } di risultati
   *[other] Pulizia, { $shown } risultati
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Mostra barra laterale
window-sidebar = Barra laterale
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Cerca titoli, autori, serie
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Cerca titoli, autori, serie
window-shelf-name-placeholder = Nuovo scaffale
window-find-author-placeholder = Trova un autore
window-find-tag-placeholder = Trova un tag
window-review-placeholder = Cosa ne hai pensato del libro?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 elenca i tasti della finestra.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = Nessuna biblioteca
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, una biblioteca di { $device }, accesso: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Passa a un’altra o creane una nuova
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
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
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Gestisci biblioteche…
# The title of the device card without a device.
window-no-device = Nessun dispositivo
# The buttons of a request to pair.
window-pair-deny = Rifiuta
window-pair-allow = Consenti
window-device-access = Consenti l’accesso…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Apri Sincronizzazione
window-device-review = Rivedi le modifiche
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = Altro per questo dispositivo
window-device-more-spoken = Altro per { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Sincronizzazione
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = Espelli { $name }
window-importing-calibre = Importazione da calibre in corso
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = Vuoi interrompere l’importazione da calibre e uscire?
# The same question for an import from an e-reader.
window-quit-importing-device-title = Vuoi interrompere l’importazione da { $device } e uscire?
window-quit-importing-text = { $count ->
    [one] L’importazione si interrompe dopo il libro attuale. Il libro arrivato resta in “{ $library }”.
    [many] L’importazione si interrompe dopo il libro attuale. I { $count } di libri arrivati restano in “{ $library }”.
   *[other] L’importazione si interrompe dopo il libro attuale. I { $count } libri arrivati restano in “{ $library }”.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = Vuoi interrompere le importazioni e uscire?
window-quit-imports-text = Ogni importazione si interrompe dopo il suo libro attuale. I libri arrivati restano nelle loro librerie.
window-quit-importing-keep = Continua a importare
window-quit-importing-quit = Interrompi ed esci
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = Interruzione dell’importazione…
window-waiting-to-send = In attesa di invio

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Lettura privata
# The badge of the card. It shows in capitals.
window-guest-badge = OSPITE
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Collegato a { $name }
window-guest-unreachable-line = Impossibile raggiungere { $name }
window-guest-open = Puoi aprire e leggere ogni libro
window-guest-nothing-saved = Non viene salvato nulla: niente avanzamento, evidenziazioni o valutazioni

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Errore
window-toast-dismiss = Chiudi
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Annulla modifica
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } Annulla modifica è nell’avviso.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Apertura del selettore di file…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, biblioteche su { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Scegli una biblioteca. Con Lettura puoi impostare lo stato di lettura di un libro, conservare il punto di lettura, evidenziare, conservare i libri offline e sincronizzare un Kobo.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Apre Altri dispositivi nelle Impostazioni: la connessione, il tuo accesso e Scollega.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. { $action } è nella barra laterale: premi { $back } tre volte dalla ricerca.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } chiede di collegarsi, con il numero di abbinamento { $number }. Consenti e Rifiuta sono nella barra laterale: { $back } dalla ricerca porta lì. Puoi scegliere il suo accesso anche in Altri dispositivi nelle Impostazioni.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = Ora sono mostrate le biblioteche su { $name }.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = Ora la finestra mostra { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab passa dalla barra laterale alla ricerca e ai libri e { $back } torna indietro. La barra laterale contiene Biblioteca, Quaderno con le tue evidenziazioni e Le mie parole, Statistiche e Sincronizzazione, con la revisione di un e-⁠reader ed Espelli il dispositivo. I tasti freccia passano da un libro all’altro e A capo apre la pagina di un libro. { $menu } apre il menu di un libro. { $search } va alla ricerca. { $add } aggiunge libri. { $settings } apre Impostazioni, con le voci, gli e-⁠reader e gli altri dispositivi. Esc torna alla biblioteca. F1 ripete questi tasti.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = Sulle schede, Freccia sinistra e freccia destra mostrano Evidenziazioni o Le mie parole. Tab passa alla ricerca, ai libri e all’elenco. Nell’elenco, Freccia su e freccia giù passano da un elemento all’altro. Su un’evidenziazione, A capo porta alle sue azioni. Su una parola, A capo mostra la sua voce completa e Tab passa a Rimuovi. Esc torna alla biblioteca. F1 ripete questi tasti.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab passa tra le azioni del libro e alle sue schede e { $back } torna indietro. Sulle schede, Freccia sinistra e freccia destra mostrano Panoramica, Evidenziazioni, Recensione e Dettagli. Panoramica contiene gli scaffali del libro. Esc torna alla biblioteca. F1 ripete questi tasti.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab passa alla casella di controllo o alla sezione successiva e { $back } torna indietro. Spazio spunta una casella di controllo o sceglie un’opzione. In una sezione di opzioni, Freccia sinistra e freccia destra passano da un’opzione all’altra. Esc chiude il filtro. F1 ripete questi tasti.
# What a screen reader hears after F1 on Stats, Clean up, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab passa attraverso questa pagina e poi la barra laterale e { $back } torna indietro. Esc torna alla biblioteca. { $search } va alla ricerca. { $settings } apre Impostazioni. F1 ripete questi tasti.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = Impossibile avviare { -brand-name }
window-start-failed-text = { $reason } Esci da { -brand-name } e aprilo di nuovo.
window-start-failed-quit = Esci
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = Il sistema non ha aperto una finestra per { -brand-name }.
