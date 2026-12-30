many-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}

many-selected = Hai selezionato { $books }
many-bar-spoken = Azioni per la selezione: { $books }
many-merge-hint = { $system ->
    [mac] ⌘-clic su altri libri, poi … › Unisci in un libro…
   *[other] Ctrl+clic su altri libri, poi … › Unisci in un libro…
}
many-bar-edit = Modifica dettagli…
many-bar-shelf = Aggiungi a uno scaffale
many-bar-status = Stato
many-bar-remove = Rimuovi…
many-bar-clear = Deseleziona
many-key-esc = Esc
many-selection-cleared = Selezione rimossa
many-status-heading = Stato di { $books }
many-status-set = Stato di { $books } impostato su { $status }
many-no-status = Nessuno stato
many-no-status-line = I libri escono da tutte le schede di stato. L’avanzamento resta.
many-reread-line = I libri al 100% iniziano una nuova lettura dallo 0%
many-shelves-heading = Aggiungi { $books } a uno scaffale
many-shelf-share = { $on } su { $count } libri
many-shelf-add = Aggiungi
many-shelves-after = Dopo gli scaffali: Nuovo scaffale, un campo per il nome di un nuovo scaffale, poi Aggiungi. Freccia giù dopo l’ultimo scaffale porta al campo.
many-shelf-first-share = { $on } su { $count } libri. Dopo gli scaffali: Nuovo scaffale, un campo per il nome di un nuovo scaffale, poi Aggiungi. Freccia giù dopo l’ultimo scaffale porta al campo.
many-shelf-added = Hai aggiunto { $books } allo scaffale { $shelf }
many-cancel = Annulla

many-remove-title = Vuoi rimuovere { $books } da { $library }?
many-the-library = questa biblioteca
many-quoted-title = “{ $title }”
many-remove-others = { $named } e { $others ->
    [one] 1 altro libro
    [many] altri { $others } di libri
   *[other] altri { $others } libri
}
many-remove-go = L’operazione rimuove { $subject } con i loro file.
many-remove-go-highlights = L’operazione rimuove { $subject } con i loro file e { $highlights ->
    [one] 1 evidenziazione
    [many] { $highlights } di evidenziazioni
   *[other] { $highlights } evidenziazioni
}.
many-remove-go-reviews = L’operazione rimuove { $subject } con i loro file e { $reviews ->
    [one] la tua recensione
    [many] le tue recensioni
   *[other] le tue recensioni
}.
many-remove-go-highlights-reviews = L’operazione rimuove { $subject } con i loro file, { $highlights ->
    [one] 1 evidenziazione
    [many] { $highlights } di evidenziazioni
   *[other] { $highlights } evidenziazioni
} e { $reviews ->
    [one] la tua recensione
    [many] le tue recensioni
   *[other] le tue recensioni
}.
many-remove-copies-stay = Le copie sul tuo { $kind } restano.
many-remove-cant-undo = Dopo la rimozione, l’avviso offre Annulla modifica per qualche secondo. Poi non puoi più ripristinarli. I loro dati vengono eliminati dal disco quando liberi lo spazio della biblioteca.
many-remove-button = Rimuovi { $books }
many-removed = { $count ->
    [one] 1 libro rimosso
    [many] { $shown } di libri rimossi
   *[other] { $shown } libri rimossi
}.

many-title = Modifica i dettagli di { $books }
many-more = e { $count } in più
many-authors-others = { $first }, { $second } e { $others ->
    [one] 1 altro autore
    [many] altri { $others } di autori
   *[other] altri { $others } autori
}
many-reading = Lettura dei dettagli
many-authors = Autori
many-genres = Generi
many-tags = Tag
many-series = Serie
many-number = Numero nella serie
many-number-in-order = Numera in ordine
many-number-from = da
many-publisher = Editore
many-published = Pubblicazione
many-language = Lingua
many-section = Sezione nella biblioteca 3D
many-mode-replace = Sostituisci con
many-mode-add = Aggiungi
many-mode-remove = Rimuovi
many-mixed = Valori diversi
many-add-author = Aggiungi autore
many-add-genre = Aggiungi genere
many-add-tag = Aggiungi tag
many-not-set = Nessun valore
many-automatic = Automatica
many-automatic-line = Dai generi e dai tag
many-was = Prima
many-undo = Annulla modifica
many-was-add = { $field ->
    [authors] Ogni libro conserva gli altri autori.
    [genres] Ogni libro conserva gli altri generi.
   *[tags] Ogni libro conserva gli altri tag.
}
many-was-remove = Ogni libro che lo ha lo perde.
many-was-number = Da { $from } a { $last }, nell’ordine della biblioteca: { $order }
many-changes = { $count ->
    [0] Nessuna modifica.
    [one] 1 modifica.
    [many] { $count } di modifiche.
   *[other] { $count } modifiche.
}
many-on-device = { $count ->
    [one] 1 di questi libri è sul tuo { $kind }. Conserva i vecchi dettagli finché non lo invii di nuovo.
    [many] { $count } di questi libri sono sul tuo { $kind }. Conservano i vecchi dettagli finché non li invii di nuovo.
   *[other] { $count } di questi libri sono sul tuo { $kind }. Conservano i vecchi dettagli finché non li invii di nuovo.
}
many-save = Salva { $books }
many-saving = Salvataggio dei dettagli
many-nothing-changed = Non è cambiato nulla.
many-saved = { $count ->
    [one] 1 libro salvato
    [many] { $shown } di libri salvati
   *[other] { $shown } libri salvati
}.

many-discard-title = { $count ->
    [one] Vuoi scartare 1 modifica?
    [many] Vuoi scartare { $count } di modifiche?
   *[other] Vuoi scartare { $count } modifiche?
}
many-field-authors = gli autori
many-field-series = la serie
many-field-number = i numeri nella serie
many-field-publisher = l’editore
many-field-published = la data di pubblicazione
many-field-language = la lingua
many-field-genres = i generi
many-field-tags = i tag
many-field-section = la sezione nella biblioteca 3D
many-fields-others = { $first }, { $second } e { $others ->
    [one] 1 altro campo
    [many] altri { $others } di campi
   *[other] altri { $others } campi
}
many-discard-text = { $fields } { $number ->
    [one] torna com’era.
    [many] tornano com’erano.
   *[other] tornano com’erano.
}
many-keep-editing = Continua a modificare
many-discard = Scarta le modifiche

many-field-mixed-spoken = { $label }, valori diversi
many-from-spoken = Primo numero (1 se lo lasci vuoto)
many-undo-spoken = Annulla modifica: { $field }
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = Lo stato dei libri non è stato salvato. { $reason }
many-shelf-on-not-saved = I libri non sono stati aggiunti a { $shelf }. { $reason }
many-shelf-off-not-saved = I libri non sono stati rimossi da { $shelf }. { $reason }
many-details-not-loaded = Impossibile caricare i dettagli dei libri. { $reason }
many-not-removed = I libri non sono stati rimossi. { $reason }
