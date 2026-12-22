## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Testo
settings-accessibility-seeing = Visione
settings-accessibility-motion = Movimento
settings-accessibility-sound = Suono
settings-larger-text = Testo più grande
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Testo più grande nell’app e nei libri. Anche nel menu Vista.
   *[other] Testo più grande nell’app e nei libri. Anche { $larger } e { $smaller } lo cambiano.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Disattivo
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent }%
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } di { $count }
settings-easy-books = Libri facili da leggere
settings-easy-books-explanation = I libri si aprono nello stile di lettura Leggibile: un font nitido con più spazio. Un altro font, un’altra spaziatura o un altro margine lo disattiva.
settings-stronger-contrast = Contrasto più forte
settings-stronger-contrast-explanation = Bordi e linee più marcati e la pagina Contrasto elevato nel lettore.
settings-shapes = Forme, non solo colori
settings-shapes-explanation = Lo stato di lettura e gli errori mostrano una forma o una parola.
settings-less-motion = Meno movimento
settings-less-motion-explanation = Nessuna piega di pagina e nessuno scivolamento. La biblioteca 3D passa in dissolvenza invece di scivolare.
settings-sound-cues = Segnali sonori nella biblioteca 3D
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Senti il bordo di un ripiano, la fine di una fila e una porta, dal punto in cui si trovano.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] All’inizio segue l’impostazione “Aumenta contrasto” di questo Mac.
    [windows] All’inizio segue l’impostazione “Temi a contrasto” di questo computer.
   *[other] All’inizio segue l’impostazione “Contrasto elevato” di questo computer.
}
settings-motion-system = { $system ->
    [mac] All’inizio segue l’impostazione “Riduci movimento” di questo Mac.
    [windows] All’inizio segue l’impostazione “Effetti di animazione” di questo computer.
   *[other] All’inizio segue le animazioni impostate nel desktop.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = All’inizio segue l’impostazione “Differenzia senza colore” di questo Mac.
# The line at the foot of the tab.
settings-accessibility-foot = Le modifiche si applicano subito.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Naturale
settings-voice-standard = Standard

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Nome
settings-mod-save = Salva
settings-mod-cancel = Annulla
settings-mod-settings = Impostazioni
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Apre un menu di scelte.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Salvato. Una modifica nelle Impostazioni si applica subito.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Tema
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = I colori delle finestre. Anche un libro li usa, a meno che tu non lo apra e scelga un altro colore della pagina in Testo.
settings-appearance-accent-colour = Colore principale
settings-appearance-show-progress-under-covers = Mostra l’avanzamento sotto le copertine
settings-appearance-bar-under-each-book-you = Una barra sotto ogni libro che stai leggendo.
settings-appearance-show-counts-sidebar = Mostra i conteggi nella barra laterale
settings-appearance-show-covers-larger = Mostra copertine più grandi
settings-appearance-fewer-books-row-more-each = Meno libri per riga, più spazio per ogni copertina.
settings-appearance-library = Biblioteca
settings-appearance-changes-apply-right-away = Le modifiche si applicano subito.
settings-appearance-about-app = Informazioni su { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Scorciatoie da tastiera
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = Aiuto di { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = Introduzione a { -brand-name }

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = aperta ora
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Apri
settings-libraries-rename = Rinomina…
settings-libraries-stop = Interrompi
settings-libraries-compact = Libera spazio
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Elimina…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Mostra nel Finder
    [windows] Mostra in Esplora file
   *[other] Mostra nella cartella
}
settings-libraries-create = Crea
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Nome della nuova biblioteca
settings-libraries-new-name-hint-spoken = Digita il nome, poi premi A capo per creare la biblioteca.
settings-libraries-cancel = Annulla
settings-libraries-create-library = Crea biblioteca…
settings-libraries-import-from-calibre = Importa da calibre…
settings-libraries-libraries = Biblioteche
settings-libraries-storage = Archiviazione
settings-libraries-app-keeps-every-change-log = { -brand-name } conserva ogni modifica in un registro, così gli altri dispositivi possono mettersi in pari. Un libro rimosso resta nel registro, con i suoi file, finché non liberi lo spazio della sua biblioteca.
settings-libraries-compact-deletes-removed-books = Fai clic su Libera spazio nella riga di una biblioteca qui sopra. L’operazione elimina definitivamente i libri rimossi. Gli altri libri, le evidenziazioni e le note restano.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Servizi di lettura
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = La sincronizzazione con un servizio di lettura si avvia dalla schermata Sincronizzazione, in Servizi di lettura.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Riga di comando
settings-command-line-intro = Usa le tue biblioteche dal Terminale, o lascia che le usi un agente IA, con readwyn-cli.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Installa…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = Installa readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = Installazione…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = Installa mette readwyn-cli in { $folder }, così il Terminale lo trova con il suo nome. macOS ti chiede la password.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } è un altro programma. Installa lo sostituisce.
# The line of the group when the link leads to this app.
settings-command-line-installed = Installato. Digita readwyn-cli help nel Terminale per vedere i comandi.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Copia comando
settings-command-line-copied = Copiato
settings-command-line-copy-note = Esegui questo comando nel Terminale, così il Terminale trova readwyn-cli con il suo nome.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli legge i libri nella tua cartella Download. Aggiungi una cartella per consentirgli di leggere e scrivere i file al suo interno.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Aggiungi cartella…
settings-command-line-allow-folder = Consenti
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Rimuovi
settings-command-line-remove-folder-spoken = Rimuovi { $folder }
settings-libraries-disconnect = Scollega…
settings-libraries-allow-access-browser-then-click = Consenti l’accesso nel browser, poi fai clic su Completa il collegamento.
settings-libraries-finish-connecting = Completa il collegamento
settings-libraries-not-connected = Non collegato
settings-libraries-connect = Collega…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Serve una chiave sviluppatore
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Aggiungi chiave…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Chiave sviluppatore…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = Chiave sviluppatore di { $service }
settings-service-key-intro = { $service } non rilascia nuove chiavi sviluppatore. Se hai una chiave e il suo segreto, { -brand-name } li usa per sincronizzare il tuo account { $service }.
# The label of the field of the key.
settings-service-key-key = Chiave
# The label of the field of the secret of the key.
settings-service-key-secret = Segreto
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } verifica la chiave con { $service } e la conserva nel Portachiavi di questo Mac.
   *[other] { -brand-name } verifica la chiave con { $service } e la conserva nell’archivio delle credenziali di questo computer.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } verifica la chiave con { $service } e la conserva su { $name }.
# The note of a connected account.
settings-service-key-disconnects = Il tuo account { $service } è collegato con la chiave in uso. Un’altra chiave lo scollega: collegalo di nuovo dopo aver salvato.
settings-service-key-remove = Rimuovi chiave
settings-service-key-cancel = Annulla
settings-service-key-save = Salva
# The button Save while the app checks the key with the service.
settings-service-key-checking = Verifica in corso…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Spazio
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = Lo spazio di ogni biblioteca
settings-library3d-look-speed = Velocità dello sguardo
settings-library3d-slower = Più lenta
settings-library3d-faster = Più veloce
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Spostamento
settings-library3d-materials = Materiali
settings-library3d-changes-apply-right-away = Le modifiche si applicano subito.
settings-library3d-remove = Rimuovi…
settings-library3d-stop = Interrompi
settings-library3d-automatic-chooses-space-from-number = L’opzione Automatico sceglie lo spazio in base al numero di libri. Puoi scegliere uno spazio più grande, non uno più piccolo: ogni libro ha sempre il suo posto.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …perché il bene crescente del mondo dipende in parte da atti che la storia non ricorda; e se le cose non vanno così male per te e per me come sarebbero potute andare, lo dobbiamo per metà ai molti che vissero fedelmente una vita nascosta e riposano in tombe che nessuno visita.
settings-reading-text = Testo
settings-reading-two-pages-when-window-wide = Due pagine quando la finestra è larga
settings-reading-side-by-side-from-1000 = Affiancate da 1000 px, come un libro aperto.
settings-reading-always-one-page = Sempre una pagina
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Pagine
settings-reading-turning-pages = Cambio pagina
settings-reading-animation = Animazione
settings-reading-slide-cover-fade-curl-flip = Scivolamento, Sovrapposizione, Dissolvenza, Piega, Ribaltamento o Nessuna
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = Con Meno movimento attivo, le pagine cambiano in dissolvenza.
settings-reading-turn-page-click-its-left = Gira la pagina con un clic sul lato sinistro o destro
settings-reading-look-up = Cerca
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = Il primo che contiene la parola
settings-reading-speak = Ascolto
settings-reading-one-voice-each-language = Una voce per ogni lingua
settings-reading-font = Font
settings-reading-size = Dimensione
settings-reading-line-spacing = Interlinea
settings-reading-margins = Margini
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Dimensione del testo in punti
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } di { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Colore della pagina
settings-reading-look-speed = Velocità dello sguardo
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Passo { $stop } di { $count }, da più lenta a più veloce
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Pronto
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = I tasti freccia su e giù lo spostano nell’elenco
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Pronto
settings-reading-remove = Rimuovi…
settings-reading-stop = Interrompi

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Cambia…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Voci…
settings-speak-another-language = Un’altra lingua…
settings-speak-open-spoken-content-settings = Apri le impostazioni di Contenuto letto ad alta voce
settings-speak-stop = Interrompi
settings-speak-remove = Rimuovi…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = le voci naturali

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = Nessun e-⁠reader è stato ancora sincronizzato. Collega un Kobo o un Kindle con un cavo USB per sincronizzarlo.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = { $name } è collegato. Comparirà qui dopo la prima sincronizzazione o il primo invio.
settings-ereaders-connected = ● Collegato
settings-ereaders-rename = Rinomina…
settings-ereaders-forget = Dimentica…
settings-ereaders-your-e-readers = I tuoi e-⁠reader
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = Mostra Sincronizzazione con il conteggio delle modifiche
settings-ereaders-stay-where-i-am = Non cambiare schermata
settings-ereaders-sidebar-still-shows-device-its = La barra laterale mostra comunque il dispositivo e le sue modifiche.
settings-ereaders-when-e-reader-connects = Quando si collega un e-⁠reader
settings-ereaders-sending-books = Invio dei libri
settings-ereaders-convert-epub-kepub-kobo-e = Converti EPUB in KEPUB durante l’invio
settings-ereaders-same-text-kobos-page-numbers = Stesso testo, con i numeri di pagina e le statistiche di lettura di Kobo.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Invia i libri Kindle come
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Libri
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = Il Kindle li elenca in Libri.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = Il Kindle mostra la copertina del file del libro.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Documenti personali
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = Il Kindle li elenca in Documenti.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = Il Kindle mostra la copertina del file del libro.
settings-ereaders-syncing = Sincronizzazione
settings-ereaders-defaults-each-review-can-change = Valori predefiniti; ogni revisione può cambiarli
settings-ereaders-merge-highlights-notes-words-instead = Unisci evidenziazioni, note e parole
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Se disattivato, le sostituisce, così ogni libro nella destinazione diventa identico all’origine.
settings-ereaders-keep-finished-books = Lascia invariati i libri finiti
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = Dispositivo → { -brand-name } non modifica lo stato, l’avanzamento né il tempo di lettura di un libro letto al 100% in { -brand-name }.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Se disattivato, le sostituisce, così ogni libro nella destinazione diventa identico all’origine.
settings-ereaders-backups = Backup
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Prima che una sincronizzazione scriva su un e-⁠reader, o che un invio modifichi il database di un Kobo, { -brand-name } salva su questo Mac una copia di ogni file che la scrittura modifica.
   *[other] Prima che una sincronizzazione scriva su un e-⁠reader, o che un invio modifichi il database di un Kobo, { -brand-name } salva su questo computer una copia di ogni file che la scrittura modifica.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Mostra i backup nel Finder
    [windows] Mostra i backup in Esplora file
   *[other] Mostra la cartella dei backup
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = Non collegato. Collegalo per ripristinare un backup.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Altri backup { $maker }
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = Il database del Kobo
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] 1 file: { $names }
    [many] { $count } di file: { $names }
   *[other] { $count } file: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } e altri { $more }
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Mostra tutti i { $count } backup
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Ripristina…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Ripristina il backup ({ $time }) su { $device }…
# The button while its restore runs.
settings-ereaders-restoring = Ripristino…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Collega { $device } per ripristinare questo backup.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Collega il { $maker } di questo backup per ripristinarlo.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Collega un solo { $maker } per ripristinare questo backup.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } è collegato, ma { -brand-name } ora non può leggerlo. Apri Sincronizzazione per vedere il motivo.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = Ripristinare il backup ({ $time }) su { $device }?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = Il database del backup sostituisce il database su { $device }: il Kobo perde l’avanzamento, le evidenziazioni e le note che ha ricevuto dopo il backup. { -brand-name } salva prima il database del Kobo in un nuovo backup, in cima a questo elenco. Per annullare il ripristino, ripristina quel backup.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = Il backup rimette i suoi file su { $device }: { $files }. Il { $maker } perde l’avanzamento, le evidenziazioni e le note di questi file che ha ricevuto dopo il backup. { -brand-name } salva prima i file che il ripristino sostituisce in un nuovo backup, in cima a questo elenco. Per annullare il ripristino, ripristina quel backup.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = Per conservare la tua lettura in { -brand-name }, esegui prima la sincronizzazione Dispositivo → { -brand-name }.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Prima sincronizza, poi ripristina
settings-ereaders-restore-now = Ripristina senza sincronizzare
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Ripristina
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = Backup ({ $time }) ripristinato su { $device }. Il backup ({ $new }) contiene ciò che il ripristino ha sostituito: ripristinalo per annullare il ripristino.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } aveva già i file del backup ({ $time }). Non è cambiato nulla.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = Server di { -brand-name }
settings-devices-show-libraries-from = Mostra le biblioteche di
settings-devices-your-access = Il tuo accesso
settings-devices-offline-books = Libri offline
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Disattivo mentre questo Mac mostra le biblioteche di un altro dispositivo.
   *[other] Disattivo mentre questo computer mostra le biblioteche di un altro dispositivo.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] Il server condivide le biblioteche di questo Mac. Scegli Questo Mac qui sopra per attivarlo e abbinare dispositivi.
   *[other] Il server condivide le biblioteche di questo computer. Scegli Questo computer qui sopra per attivarlo e abbinare dispositivi.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] Attivo. Altri dispositivi possono ancora aprire le biblioteche di questo Mac.
   *[other] Attivo. Altri dispositivi possono ancora aprire le biblioteche di questo computer.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] Il server condivide le biblioteche di questo Mac. Scegli Questo Mac qui sopra per disattivarlo o per abbinare dispositivi.
   *[other] Il server condivide le biblioteche di questo computer. Scegli Questo computer qui sopra per disattivarlo o per abbinare dispositivi.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Rete
settings-devices-paired-devices = Dispositivi abbinati
settings-devices-reader-apps = App di lettura
settings-devices-while-server-shows-who-connected = Mentre il server è attivo. Mostra chi è collegato e ti consente di abbinare un dispositivo.
settings-devices-loading = Caricamento…
settings-devices-on = Attivo
settings-devices-off = Disattivo
settings-devices-no-other-device-can-open = { $system ->
    [mac] Nessun altro dispositivo può aprire le biblioteche di questo Mac. Attivalo per condividerle con i dispositivi che abbini.
   *[other] Nessun altro dispositivo può aprire le biblioteche di questo computer. Attivalo per condividerle con i dispositivi che abbini.
}
settings-devices-this-mac = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}
settings-devices-another-device = Un altro dispositivo
settings-devices-address = Indirizzo
settings-devices-connect = Collega
settings-devices-pair = Abbina
settings-devices-choose-allow-there-notification-settings = Scegli Consenti lì, nella notifica o in Impostazioni › Altri dispositivi.
settings-devices-pairing-number = Numero di abbinamento
settings-devices-cancel = Annulla
settings-devices-try-again = Riprova
settings-devices-disconnect = Scollega…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Rimuovi tutti…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Porta per i dispositivi
settings-devices-turn-app-server-let-other = Attiva il server di { -brand-name } per consentire ad altri dispositivi di collegarsi.
settings-devices-devices-below-connect-again-when = I dispositivi qui sotto si ricollegano quando il server è attivo.
settings-devices-turn-on = Attiva
settings-devices-deny = Rifiuta
settings-devices-allow = Consenti
settings-devices-no-device-paired-yet = Ancora nessun dispositivo abbinato.
settings-devices-pair-a-device = Abbina un dispositivo…
settings-devices-remove = Rimuovi…
settings-devices-copy = Copia
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] Questo Mac è in ascolto solo per sé stesso. Prima scegli una rete in “Rete”.
   *[other] Questo computer è in ascolto solo per sé stesso. Prima scegli una rete in “Rete”.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Funziona una volta, nei prossimi 10 minuti, anche dopo aver fatto clic su Fine.
settings-devices-new-code = Nuovo codice
settings-devices-pair-a-device-2 = Abbina un dispositivo
settings-devices-other-device-connect-then-code = Sull’altro dispositivo, apri { -brand-name } › Impostazioni › Altri dispositivi, scegli Un altro dispositivo, digita l’indirizzo e fai clic su Collega. Poi digita il codice.
settings-devices-code = Codice
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Accesso
settings-devices-done = Fine

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Caricamento…
settings-reader-apps-share-reader-apps-opds = Condividi con le app di lettura (OPDS)
settings-reader-apps-address = Indirizzo
settings-reader-apps-copy = Copia
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Porta del catalogo
settings-reader-apps-other-names = Altri nomi
settings-reader-apps-other-names-example = Per esempio: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] Per un’app di lettura che raggiunge questo Mac con un altro nome, per esempio un nome del tuo router. Separa i nomi con virgole. L’indirizzo e il nome .local di questo Mac funzionano sempre.
   *[other] Per un’app di lettura che raggiunge questo computer con un altro nome, per esempio un nome del tuo router. Separa i nomi con virgole. L’indirizzo e il nome .local di questo computer funzionano sempre.
}
settings-reader-apps-no-reader-apps-yet-add = Ancora nessuna app di lettura. Aggiungine una per ottenere il suo nome utente e la sua password.
settings-reader-apps-add-a-reader-app = Aggiungi un’app di lettura…
settings-reader-apps-currently-reading = In lettura ora
settings-reader-apps-remove = Rimuovi…
settings-reader-apps-name = Nome
settings-reader-apps-name-helps-you-tell-reader = Il nome ti aiuta a distinguere le app di lettura.
settings-reader-apps-show-currently-reading = Mostra In lettura ora
settings-reader-apps-reader-app-also-lists-books = L’app di lettura elenca anche i libri che stai leggendo ora. Non riceve mai l’avanzamento, le valutazioni o le recensioni.
settings-reader-apps-add = Aggiungi
settings-reader-apps-cancel = Annulla
settings-reader-apps-add-a-reader-app-2 = Aggiungi un’app di lettura
settings-reader-apps-app-makes-user-name-password = { -brand-name } crea un nome utente e una password per un’app di lettura. Rimuovi l’app qui per bloccarla subito.
settings-reader-apps-catalogue-off-turn-share-reader = Il catalogo è disattivato. Prima attiva Condividi con le app di lettura.
settings-reader-apps-user-name = Nome utente
settings-reader-apps-password = Password
settings-reader-apps-shows-only-now-if-you = Viene mostrata solo ora. Se la perdi, rimuovi l’app di lettura e aggiungila di nuovo.
settings-reader-apps-done = Fine
settings-reader-apps-reader-app-add-opds-catalogue = Nell’app di lettura, aggiungi un catalogo OPDS e digita:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Aspetto
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = La lingua dell’app e i font per le lingue dei tuoi libri.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = Tema, colore principale e la biblioteca: avanzamento sotto le copertine, conteggi nella barra laterale e copertine più grandi.
settings-state-reading = Lettura
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Testo, pagine, cambio pagina, Cerca e Ascolto, con le voci che leggono i libri ad alta voce. Per un altro colore della pagina, apri un libro e sceglilo in Testo.
settings-state-accessibility = Accessibilità
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Testo più grande, libri facili da leggere, contrasto più forte, forme, meno movimento e i segnali sonori della biblioteca 3D.
settings-state-libraries = Biblioteche
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Rinominare e aprire le biblioteche, liberarne lo spazio sul disco, crearle ed eliminarle, mostrarne le cartelle e importare da calibre.
settings-state-3d-library = Biblioteca 3D
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = Lo spazio di ogni biblioteca, velocità dello sguardo, spostamento e materiali. I segnali sonori sono in Accessibilità.
settings-state-e-readers = E-⁠reader
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = Rinominare o dimenticare un e-⁠reader, cosa succede quando si collega un e-⁠reader, l’invio dei libri, i valori predefiniti della sincronizzazione e i backup.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Servizi di lettura
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Collegare o scollegare Goodreads e gestirne la chiave sviluppatore. La sincronizzazione si avvia dalla pagina Sincronizzazione.
settings-state-other-devices = Altri dispositivi
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = Le biblioteche di un altro computer, l’abbinamento, il server di { -brand-name } di questo computer e le app di lettura.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Barra dei menu
    [windows] Area di notifica
   *[other] Area di notifica
}
settings-state-tray-option = { $system ->
    [mac] Mostra l’icona di { -brand-name } nella barra dei menu
    [windows] Mostra l’icona di { -brand-name } nell’area di notifica
   *[other] Mostra l’icona di { -brand-name } nell’area di notifica
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] L’icona nella barra dei menu è nascosta. Per mostrarla di nuovo, attiva “Mostra l’icona di { -brand-name } nella barra dei menu”.
    [windows] L’icona nell’area di notifica è nascosta. Per mostrarla di nuovo, attiva “Mostra l’icona di { -brand-name } nell’area di notifica”.
   *[other] L’icona nell’area di notifica è nascosta. Per mostrarla di nuovo, attiva “Mostra l’icona di { -brand-name } nell’area di notifica”.
}
settings-state-colours-main-button-current-place = Colora il pulsante principale, la posizione attuale e l’avanzamento.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Colora il pulsante principale, la posizione attuale, l’avanzamento e l’icona dell’app nel Dock.
settings-state-how-far-view-turns-when = Quanto ruota la visuale quando muovi il mouse, o un dito sul touchpad, mentre il puntatore è bloccato.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = Quanto ruota la visuale quando muovi il mouse, o un dito sul trackpad, mentre il puntatore è bloccato.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] Con Riduci movimento attivo in Impostazioni di Sistema › Accessibilità › Monitor, lo spostamento verso un libro è una breve dissolvenza.
    [windows] Con Effetti di animazione disattivati in Impostazioni, lo spostamento verso un libro è una breve dissolvenza.
   *[other] Con le animazioni disattivate nelle impostazioni del desktop, lo spostamento verso un libro è una breve dissolvenza.
}
settings-state-nothing-to-free = Niente da liberare
settings-state-never-compacted = spazio mai liberato
settings-state-on-this-mac-2 = { $system ->
    [mac] Su questo Mac
   *[other] Su questo computer
}
settings-state-not-on-this-mac = { $system ->
    [mac] Non su questo Mac
   *[other] Non su questo computer
}
settings-state-off = Disattivo
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] Altri dispositivi possono aprire le biblioteche di questo Mac. Il server resta attivo quando esci da { -brand-name } e si avvia all’accesso.
   *[other] Altri dispositivi possono aprire le biblioteche di questo computer. Il server resta attivo quando esci da { -brand-name } e si avvia all’accesso.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] Altri dispositivi possono aprire le biblioteche di questo Mac mentre { -brand-name } è in esecuzione. Disattiva e riattiva il server di { -brand-name } perché resti attivo quando esci.
   *[other] Altri dispositivi possono aprire le biblioteche di questo computer mentre { -brand-name } è in esecuzione. Disattiva e riattiva il server di { -brand-name } perché resti attivo quando esci.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Ora solo questo Mac può raggiungere il server. Per condividere le biblioteche con un altro dispositivo, scegli la rete di questo Mac in “Rete”.
   *[other] Ora solo questo computer può raggiungere il server. Per condividere le biblioteche con un altro dispositivo, scegli la rete di questo computer in “Rete”.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] La condivisione è in pausa: questo Mac è su una rete su cui non hai scelto di condividere. Gli altri dispositivi su questa rete non possono raggiungerlo.
   *[other] La condivisione è in pausa: questo computer è su una rete su cui non hai scelto di condividere. Gli altri dispositivi su questa rete non possono raggiungerlo.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = Condividi su questa rete
settings-state-connected = Collegato
settings-state-never-connected = Mai collegato
settings-state-1-week-ago = 1 settimana fa
settings-state-just-now = Proprio ora
settings-state-no-code-is-open = Nessun codice attivo.
settings-state-waiting-other-device = In attesa dell’altro dispositivo…
settings-state-no-libraries-yet = Ancora nessuna biblioteca
settings-state-shelves-ratings-reviews-progress-dates = scaffali, valutazioni, recensioni e date di lettura
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = Non potrà aprire queste biblioteche finché non viene abbinato di nuovo. Ciò che ha salvato resta qui.
settings-state-remove-device = Rimuovi dispositivo
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = Non potrà più aprire il catalogo. I libri che ha scaricato restano sul dispositivo.
settings-state-remove-reader-app = Rimuovi app di lettura
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = Le sue sincronizzazioni e le sue opzioni vengono eliminate. I suoi libri, le evidenziazioni e i dati di lettura restano nelle tue biblioteche. Alla prossima sincronizzazione l’e-⁠reader viene aggiunto di nuovo.
settings-state-forget-e-reader = Dimentica e-⁠reader
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] Viene rimosso da questo Mac. Puoi scaricarlo di nuovo.
   *[other] Viene rimosso da questo computer. Puoi scaricarlo di nuovo.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Rimuovi
settings-state-disconnect = Scollega
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] Questo Mac mostra di nuovo le sue biblioteche. Per ricollegarti, inserisci l’indirizzo del dispositivo.
   *[other] Questo computer mostra di nuovo le sue biblioteche. Per ricollegarti, inserisci l’indirizzo del dispositivo.
}
settings-state-forget = Dimentica
settings-state-remove-all-offline-books = Vuoi rimuovere tutti i libri offline?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Rimuovi tutti
settings-state-remove-materials-3d-library = Vuoi rimuovere i materiali della biblioteca 3D?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Elimina biblioteca
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = Non contiene libri. Questa azione non può essere annullata.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = Impossibile eliminare l’unica biblioteca. Prima crea un’altra biblioteca.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Attendi la fine dell’operazione di questa biblioteca.
settings-state-this-mac = { $system ->
    [mac] Questo Mac
   *[other] Questo computer
}
settings-state-wood-plaster-furniture-3d-libraries = Il legno, l’intonaco e i mobili delle tue biblioteche 3D. Una biblioteca più grande scarica solo ciò che aggiunge.
settings-state-not-downloaded-3d-library-asks = Non scaricati. La biblioteca 3D li chiede quando la apri.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] Solo questo Mac
   *[other] Solo questo computer
}
settings-devices-all-networks = Tutte le reti
settings-devices-port-number-from-1-65535 = La porta è un numero da 1 a 65535.
settings-devices-read-from-device-that-keeps = Leggi da un dispositivo che conserva le tue biblioteche. Le biblioteche qui restano come sono.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Leggi da un dispositivo che conserva le tue biblioteche. Il server di { -brand-name } non deve essere attivo.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Avvio in corso…
settings-devices-stopping = Arresto in corso…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] App di lettura come KOReader, Thorium o Moon+ Reader possono sfogliare le biblioteche di questo Mac e scaricare libri. Non modificano nulla.
   *[other] App di lettura come KOReader, Thorium o Moon+ Reader possono sfogliare le biblioteche di questo computer e scaricare libri. Non modificano nulla.
}
settings-reader-apps-turn-app-server-share-reader = Attiva il server di { -brand-name } per condividere con le app di lettura.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Scarica
settings-reading-try-again = Riprova

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = Sposta { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Font: { $font }
settings-reading-page-turn-spoken = Animazione del cambio pagina: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = L’animazione del cambio pagina e il cambio pagina con un clic su un lato della pagina.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = Il valore predefinito per ogni e-⁠reader. “Opzioni per questo dispositivo” nella pagina Sincronizzazione di un e-⁠reader lo cambia per quell’e-⁠reader.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } di { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } di { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = Per una colonna che scorre, apri un libro e scegli Scorrimento in Testo, Personalizza, Impaginazione.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Affiancate, come un libro aperto.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = Una voce per ogni lingua.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } cerca una parola nel primo dizionario dell’elenco che la contiene.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Aperta ora. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Aperta ora. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, collegato. { $line }.
settings-reading-remove-spoken = Rimuovi { $name }…
settings-reading-stop-spoken = Interrompi il download di { $name }
settings-reading-download-spoken = Scarica { $name }
settings-reading-try-again-spoken = Riprova il download di { $name }
settings-speak-change-spoken = Cambia la voce per la lingua { $language }…
settings-speak-play-sample = Riproduci un esempio della voce in { $language }
settings-speak-stop-sample = Interrompi l’esempio della voce in { $language }
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }: { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }: { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = Apri { $name }
settings-libraries-rename-spoken = Rinomina { $name }…
settings-libraries-compact-spoken = Libera spazio in { $name }
settings-libraries-delete-spoken = Elimina { $name }…
settings-libraries-stop-spoken = Interrompi la liberazione dello spazio in { $name }
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Mostra { $name } nel Finder
   *[other] Mostra la cartella di { $name }
}
settings-libraries-disconnect-spoken = Scollega { $name }…
settings-libraries-connect-spoken = Collega { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = Spazio 3D di { $name }: { $tier }
settings-ereaders-rename-spoken = Rinomina { $name }…
settings-ereaders-forget-spoken = Dimentica { $name }…
settings-devices-listen-on-spoken = Rete: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Accesso di { $name }: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Accesso di { $name }
settings-devices-deny-spoken = Rifiuta { $name }
settings-devices-allow-spoken = Consenti a { $name }
settings-devices-remove-spoken = Rimuovi { $name }…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Scollega { $name }…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Codice di abbinamento
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Sei cifre. L’abbinamento inizia dopo la sesta cifra.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Vuoto. Per esempio, { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = Se l’altro dispositivo lo richiede, subito dopo compare il codice di abbinamento.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Collegato
settings-devices-unreachable-spoken = Impossibile raggiungerlo

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] Questo Mac:{ "\u00A0" }
   *[other] Questo computer:{ "\u00A0" }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }chiede di collegarsi

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] 1 biblioteca
    [many] { $shown } di biblioteche
   *[other] { $shown } biblioteche
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · su “{ $volume }”
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } da liberare
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = spazio liberato: { $date }
settings-state-compacting = Liberazione dello spazio · { $percent }%
# A day in a line, in lower case.
settings-state-today = oggi
settings-state-yesterday = ieri
settings-state-days-ago = { $days } giorni fa
settings-state-weeks-ago = { $weeks } settimane fa
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Ultima connessione: { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · ultima sincronizzazione: { $date }
settings-state-ereader-since = { $books } · prima sincronizzazione: { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } su questo Mac
   *[other] { $size } su questo computer
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = ultimo aggiornamento: { $date }
settings-state-kept = Dati conservati: { $size }. Il download riprende da lì.
settings-state-offline-size = Circa { $size } per l’uso offline
settings-state-getting-ready = Preparazione in corso · { $percent }%
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Nuovo tentativo…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } I dati scaricati finora ({ $size }) sono conservati.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } di { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = In esecuzione · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = In esecuzione. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = Su { $name }
settings-state-connected-scope = Collegato · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = Vuoi rimuovere “{ $name }”?
settings-state-forget-quoted-title = Vuoi dimenticare “{ $name }”?
settings-state-remove-title = Vuoi rimuovere { $name }?
settings-state-dictionary-leaves = { $system ->
    [mac] Libera { $size } su questo Mac. Puoi scaricarlo di nuovo.
   *[other] Libera { $size } su questo computer. Puoi scaricarlo di nuovo.
}
settings-state-voices-leave = { $system ->
    [mac] Liberano { $size } su questo Mac. Puoi scaricarle di nuovo.
   *[other] Liberano { $size } su questo computer. Puoi scaricarle di nuovo.
}
settings-state-disconnect-service-title = Vuoi scollegare { $name }?
settings-state-disconnect-service = { -brand-name } interrompe la sincronizzazione con { $name }. I libri e i loro dati di lettura restano.
settings-state-disconnect-title = Vuoi scollegarti da “{ $name }”?
settings-state-forget-server = { $system ->
    [mac] Questo Mac dimentica la chiave di { $name }. Ripeti l’abbinamento per usare le sue biblioteche. Fallo solo se { $name } ha ricevuto una nuova chiave, per esempio dopo una reinstallazione.
   *[other] Questo computer dimentica la chiave di { $name }. Ripeti l’abbinamento per usare le sue biblioteche. Fallo solo se { $name } ha ricevuto una nuova chiave, per esempio dopo una reinstallazione.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. Le modifiche fatte offline arrivano comunque a { $name } quando torna raggiungibile.
settings-state-materials-leave = { $system ->
    [mac] Liberano { $size } su questo Mac. La biblioteca 3D li chiede di nuovo quando le servono.
   *[other] Liberano { $size } su questo computer. La biblioteca 3D li chiede di nuovo quando le servono.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Reimposta…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Reimposta
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = Vuoi reimpostare le impostazioni del server di { -brand-name }?
settings-state-reset-server-settings = Il server di { -brand-name } torna alle impostazioni predefinite: è disattivato, e gli altri dispositivi non possono collegarsi finché non lo attivi. I dispositivi abbinati e le app di lettura restano. { -brand-name } conserva il vecchio file con un nuovo nome nella stessa cartella.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = Vuoi reimpostare la chiave di questo server?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } crea una nuova chiave per questo Mac. Poi ogni dispositivo abbinato rifiuta questo Mac: su ognuno, scegli Dimentica e abbinalo di nuovo. Le app di lettura restano. { -brand-name } conserva la vecchia chiave con un nuovo nome.
   *[other] { -brand-name } crea una nuova chiave per questo computer. Poi ogni dispositivo abbinato rifiuta questo computer: su ognuno, scegli Dimentica e abbinalo di nuovo. Le app di lettura restano. { -brand-name } conserva la vecchia chiave con un nuovo nome.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = Vuoi reimpostare l’accesso alle tue cartelle?
settings-state-reset-folder-access = { -brand-name } dimentica le cartelle, le biblioteche di calibre e gli e-⁠reader che hai consentito. Selezionali di nuovo uno per uno quando { -brand-name } li chiede. { -brand-name } conserva il vecchio file con un nuovo nome nella stessa cartella.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = Vuoi eliminare “{ $name }”?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] Il suo unico libro viene eliminato definitivamente, con le evidenziazioni, le note e l’avanzamento, su ogni dispositivo. Libera { $size }. Questa azione non può essere annullata.
    [many] I suoi { $books } vengono eliminati definitivamente, con le evidenziazioni, le note e l’avanzamento, su ogni dispositivo. Libera { $size }. Questa azione non può essere annullata.
   *[other] I suoi { $books } vengono eliminati definitivamente, con le evidenziazioni, le note e l’avanzamento, su ogni dispositivo. Libera { $size }. Questa azione non può essere annullata.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = Sposta { $name }

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Scelto su { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] Dispositivo trovato: { $name }. Deve prima conoscere questo Mac.
   *[other] Dispositivo trovato: { $name }. Deve prima conoscere questo computer.
}
settings-devices-forget-device = Dimentica { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] Chiedi invece a { $name } di consentire l’accesso a questo Mac
   *[other] Chiedi invece a { $name } di consentire l’accesso a questo computer
}
settings-devices-waiting-for = In attesa di { $name }
settings-devices-unreachable-at = Non raggiungibile · { $address }
settings-devices-connected-at = Collegato · { $address }
settings-devices-asked = Hai chiesto { $access } a { $name }. La risposta arriva lì.
settings-devices-offline-note = Attiva “Disponibile offline” nel menu … di un libro. L’avanzamento, le evidenziazioni e le note fatte offline arrivano a { $name } quando torna raggiungibile.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }chiede { $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = Attuale: { $level } · { $when }
settings-devices-paired = Abbinamento con { $name } completato.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } chiede di collegarsi. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Numero di abbinamento { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } chiede { $access }. { $when }. Accesso attuale: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Il tuo accesso: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = Abbinamento con { $name } completato: ha { $access }.
settings-devices-answer-not-paired-spoken = Nessun abbinamento con { $name }.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = Ora { $name } ha { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } conserva { $access }.
