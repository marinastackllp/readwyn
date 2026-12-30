import-add-prompt = Aggiungi
import-adding-books = Aggiunta dei libri
import-adding-progress = Aggiunta del libro { $current } di { $total }
import-converting-progress = Conversione del libro { $current } di { $total } in EPUB 3
import-uploading-progress = Caricamento del libro { $current } di { $total }
import-added = { $count ->
    [0] Nessun libro aggiunto.
    [one] 1 libro aggiunto.
    [many] { $count } di libri aggiunti.
   *[other] { $count } libri aggiunti.
}
import-added-to = { $count ->
    [0] Nessun libro aggiunto.
    [one] 1 libro aggiunto alla biblioteca { $library }.
    [many] { $count } di libri aggiunti alla biblioteca { $library }.
   *[other] { $count } libri aggiunti alla biblioteca { $library }.
}
import-files-skipped = { $count ->
    [one] 1 file saltato.
    [many] { $count } di file saltati.
   *[other] { $count } file saltati.
}
import-already = Già nella biblioteca: { $count }.
import-no-pages = File “{ $name }” saltato: non contiene immagini delle pagine.
import-failed = Impossibile aggiungere { $name }: { $reason }
import-more-failed = Altri file non aggiunti: { $count }.
import-not-reviewed = { $count ->
    [one] 1 file sembra un libro che hai già, quindi non è stato aggiunto.
    [many] { $count } di file sembrano libri che hai già, quindi non sono stati aggiunti.
   *[other] { $count } file sembrano libri che hai già, quindi non sono stati aggiunti.
}
import-the-library = senza nome

import-drop-accepted = { -brand-name } aggiunge file EPUB, MOBI, AZW3, PDF e OEB e fumetti CBZ, CB7 e CBT, e converte MOBI, AZW3, PDF e OEB in EPUB 3.
import-drop-unsaved = Prima salva o annulla le modifiche
import-drop-no-library = Apri una biblioteca per aggiungere libri
import-drop-no-library-note = Prima crea una biblioteca o importane una da calibre.
import-drop-cant-add = { -brand-name } non può aggiungere questi file
import-drop-cant-add-books = { $system ->
    [mac] Questo Mac non può aggiungere libri
   *[other] Questo computer non può aggiungere libri
}
import-drop-needs-admin = Per aggiungere libri serve il livello Amministratore su { $name }.
import-drop-add = Rilascia per aggiungere { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
} alla biblioteca { $library }
import-drop-skipped = { $count ->
    [one] 1 file viene saltato.
    [many] { $count } di file vengono saltati.
   *[other] { $count } file vengono saltati.
}
import-drop-details = { $files ->
    [one] { -brand-name } ne legge i dettagli.
    [many] { -brand-name } ne legge i dettagli.
   *[other] { -brand-name } ne legge i dettagli.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } ne legge i dettagli e converte { $formats } in EPUB 3.
    [many] { -brand-name } ne legge i dettagli e converte { $formats } in EPUB 3.
   *[other] { -brand-name } ne legge i dettagli e converte { $formats } in EPUB 3.
}
import-drop-list-and = { $rest } e { $last }
import-drop-row-skipped = Saltato
import-drop-folder = Cartella
import-drop-file = File
import-drop-more = e { $count } in più

import-title = Importa da calibre
import-subtitle = { -brand-name } copia una sola volta la tua biblioteca di calibre. calibre resta esattamente com’è.
import-field-source = Biblioteca di calibre
import-field-into = Importa in
import-field-keeps = Cosa viene copiato
import-keeps-spoken = Cosa viene copiato: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Titoli, autori, serie e tag
import-keep-files = File dei libri e copertine
import-keep-ids = ID dei libri e identificativi
import-keep-ratings = Valutazioni e recensioni
import-keep-kobo = Dati di lettura del Kobo
import-keep-goodreads = Scaffali e date di Goodreads
import-keep-converted = MOBI, AZW3 e PDF convertiti in EPUB 3
import-choose = Scegli…
import-choose-name = Scegli un’altra biblioteca di calibre…
import-choose-spoken = La biblioteca di calibre attuale: { $folder }
import-scan-spoken = { $line } in { $folder }
import-scan-renamed-spoken = { $found }. Ora la nuova biblioteca si chiama { $name }.
import-choose-prompt = Scegli
import-reading = Lettura della biblioteca…
import-new-library = Una nuova biblioteca
import-into-new-spoken = Importa in una nuova biblioteca
import-name-placeholder = Nome della biblioteca
import-empty = Vuota
import-into-empty-spoken = { $name }, vuota
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } di { $count }
import-keep-identifiers = Identificativi
import-field-books = Libri
import-books-comparing = Ricerca dei libri già presenti nella biblioteca { $library }…
import-books-new = { $new ->
    [0] La biblioteca { $library } ha tutti i libri di questa biblioteca di calibre.
    [one] 1 libro non è ancora nella biblioteca { $library }.
    [many] { $new } di libri non sono ancora nella biblioteca { $library }.
   *[other] { $new } libri non sono ancora nella biblioteca { $library }.
}
import-books-have-note = Spunta un libro in fondo all’elenco per importarne un’altra copia.
import-books-have = Già nella biblioteca { $library } · { $count }
import-time-after-choose = Il tempo necessario appare dopo la scelta della biblioteca.
import-keep-using = Puoi continuare a usare { -brand-name } durante l’importazione. I libri appaiono man mano che arrivano.
import-cancel = Annulla
import-starting = Avvio dell’importazione
import-window-shows-library = Ora la finestra mostra la biblioteca in cui vanno i libri.
import-sandbox-choose = Scegli la cartella della tua biblioteca di calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } può aprire solo una cartella che scegli tu. Il Finder si apre in { $default }.
   *[other] { -brand-name } può aprire solo una cartella che scegli tu. La finestra per scegliere la cartella si apre in { $default }.
}
import-sandbox-button = Scegli la biblioteca di calibre…

import-device-title = Importa da { $device }
import-device-menu = Importa da { $device }…
import-device-welcome-line = Copia i suoi libri in questa biblioteca. L’e-⁠reader resta com’è.
import-device-subtitle = { -brand-name } copia i libri. L’e-⁠reader resta com’è.
import-device-books = Libri
import-device-reading = Lettura dell’e-⁠reader…
import-device-new = { $count ->
    [one] 1 libro dell’e-⁠reader non è nella biblioteca { $library }.
    [many] { $count } di libri dell’e-⁠reader non sono nella biblioteca { $library }.
   *[other] { $count } libri dell’e-⁠reader non sono nella biblioteca { $library }.
}
import-device-have = { $count ->
    [one] 1 altro c’è già.
    [many] Altri { $count } ci sono già.
   *[other] Altri { $count } ci sono già.
}
import-device-all = Tutti i libri
import-device-chosen = { $chosen } di { $total } scelti
import-device-cannot = Questi libri non si possono importare · { $count }
import-device-protected = Ha una protezione dalla copia
import-device-needs-password = Richiede una password
import-device-cloud = Solo nel cloud, non sull’e-⁠reader
import-device-format = { -brand-name } non legge i file { $format }
import-device-gone = Il file non è più sull’e-⁠reader
import-device-damaged = Il file è danneggiato
import-device-read = letto: { $percent }
import-device-finished = finito
import-device-not-opened = non aperto
import-device-row-spoken = di { $author }. { $facts }
import-device-sync = L’avanzamento, le evidenziazioni e le note arrivano con una sincronizzazione.
import-device-sync-offer = Quando i libri sono qui, { -brand-name } te la propone.
import-device-none = Tutti i libri di { $device } sono già nella biblioteca { $library }.
import-device-no-books = Non ci sono libri su { $device }.
import-device-cancel = Annulla
import-device-done = Fine
import-device-running = Importazione da { $device } in corso
import-device-note = Tieni collegato { $device }. Puoi leggere durante l’importazione.
import-device-imported = Hai importato { $books } da { $device } nella biblioteca { $library }.
import-device-imported-none = Nessun nuovo libro è arrivato da { $device }.
import-device-left-out = { $count ->
    [one] 1 libro non è stato importato.
    [many] { $count } di libri non sono stati importati.
   *[other] { $count } libri non sono stati importati.
}
import-device-why-protected = { $title }: ha una protezione dalla copia
import-device-why-needs-password = { $title }: richiede una password
import-device-why-cloud = { $title }: solo nel cloud, non sull’e-⁠reader
import-device-why-format = { $title }: { -brand-name } non legge i file { $format }
import-device-why-gone = { $title }: il file non è più sull’e-⁠reader
import-device-why-damaged = { $title }: il file è danneggiato
import-device-more = { $count ->
    [one] 1 altro libro non è stato importato.
    [many] Altri { $count } di libri non sono stati importati.
   *[other] Altri { $count } libri non sono stati importati.
}
import-device-show = Mostra i nuovi libri
import-device-bring = Porta avanzamento ed evidenziazioni…
import-device-unplugged = L’importazione si è interrotta: l’e-⁠reader è stato scollegato.
import-device-stopped = L’importazione si è interrotta.
import-device-connect-again = La biblioteca { $library } contiene { $done } di { $books }. Collega l’e-⁠reader e importa di nuovo per portare il resto.
import-device-again = La biblioteca { $library } contiene { $done } di { $books }. Importa di nuovo per portare il resto.

import-goodreads-title = Importa da Goodreads
import-goodreads-subtitle = Scaffali, valutazioni, recensioni e date di lettura da un’esportazione di Goodreads.
import-goodreads-step-open = Su goodreads.com, apri { $books }, poi { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Fai clic su { $button }. Quando l’esportazione è pronta, scaricala.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Scegli qui il file. Si chiama { $file }.
import-goodreads-notice = Cambiano solo i libri già presenti nella biblioteca { $library }.
import-goodreads-notice-note = Vedrai prima ogni modifica. Le recensioni arrivano intere, anche quelle lunghe.
import-goodreads-choose = Scegli file…
import-goodreads-prompt = Scegli
import-goodreads-not-read = { -brand-name } non è riuscito a leggere questo file. Scegli il file generato da Export Library.
import-goodreads-too-large = Questo file è troppo grande per un’importazione: { -brand-name } legge al massimo { $size } MB. Non è stato importato nulla. Dividi il file, poi importa ogni parte.
import-goodreads-not-text = Questo file non è un’esportazione della biblioteca di Goodreads: non è un file di testo. Scegli il file generato da Export Library.
import-goodreads-reading = Lettura dell’esportazione…
import-goodreads-reading-note = { -brand-name } cerca ogni libro dell’esportazione nella biblioteca { $library }.
import-goodreads-review-subtitle = { $file } · spunta le modifiche da importare. Non cambia nulla finché non importi.
import-goodreads-found-by-id = trovato tramite ID Goodreads
import-goodreads-found-by-isbn = trovato tramite ISBN
import-goodreads-found-by-title = trovato tramite titolo e autore
import-goodreads-whole-review = La recensione intera, { $length } caratteri. La biblioteca { $library } ne ha i primi { $start }: la sincronizzazione con Goodreads non ne fornisce di più.
import-goodreads-linked = Queste modifiche arrivano insieme.
import-goodreads-import-changes = { $count ->
    [one] Importa 1 modifica
    [many] Importa { $count } di modifiche
   *[other] Importa { $count } modifiche
}
import-goodreads-import = Importa
import-goodreads-importing = Importazione in corso…
import-goodreads-not-imported = Non importati
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 libro dell’esportazione
    [many] { $count } di libri dell’esportazione
   *[other] { $count } libri dell’esportazione
}
import-goodreads-not-in-library = Non presente nella biblioteca { $library }
import-goodreads-several-books = Corrisponde a { $count } libri nella biblioteca { $library }
import-goodreads-another-edition = Un’altra edizione nell’esportazione corrisponde a questo libro
import-goodreads-same = { $count ->
    [one] 1 altro libro dell’esportazione è uguale nella biblioteca { $library }.
    [many] Altri { $count } di libri dell’esportazione sono uguali nella biblioteca { $library }.
   *[other] Altri { $count } libri dell’esportazione sono uguali nella biblioteca { $library }.
}
import-goodreads-nothing = Niente da importare
import-goodreads-nothing-other-same = { $count ->
    [one] L’altro libro dell’esportazione è uguale nella biblioteca { $library }.
    [many] Gli altri { $count } di libri dell’esportazione sono uguali nella biblioteca { $library }.
   *[other] Gli altri { $count } libri dell’esportazione sono uguali nella biblioteca { $library }.
}
import-goodreads-nothing-all-same = { $count ->
    [one] Il libro dell’esportazione è uguale nella biblioteca { $library }.
    [many] I { $count } di libri dell’esportazione sono uguali nella biblioteca { $library }.
   *[other] I { $count } libri dell’esportazione sono uguali nella biblioteca { $library }.
}
import-goodreads-nothing-none = Nessun libro dell’esportazione è nella biblioteca { $library }.
import-goodreads-nothing-reasons = Nessun libro dell’esportazione può essere importato nella biblioteca { $library }. L’elenco indica i motivi.
import-goodreads-done-title = Importazione da Goodreads completata
import-goodreads-done-changed = { $count ->
    [one] 1 libro modificato nella biblioteca { $library }
    [many] { $count } di libri modificati nella biblioteca { $library }
   *[other] { $count } libri modificati nella biblioteca { $library }
}
import-goodreads-done-nothing = Nessuna modifica nella biblioteca { $library }.
import-goodreads-done-didnt-come = { " " }· questi elementi non sono stati importati
import-goodreads-left-unticked = Non spuntato.
import-goodreads-state-imported = { $count ->
    [one] Hai importato le modifiche di 1 libro da Goodreads.
    [many] Hai importato le modifiche di { $count } di libri da Goodreads.
   *[other] Hai importato le modifiche di { $count } libri da Goodreads.
}
import-device-not-loaded = Impossibile caricare i libri del dispositivo. { $reason }
import-goodreads-not-complete = L’importazione da Goodreads non è stata completata. { $reason }
import-library-not-read = La biblioteca di calibre non è stata letta. { $reason }
import-not-compared = I libri non sono stati confrontati con la biblioteca. { $reason }
import-not-started = L’importazione non è stata avviata. { $reason }
import-not-stopped = L’importazione non è stata interrotta. { $reason }
