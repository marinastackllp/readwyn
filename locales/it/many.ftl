## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] 1 libro
    [many] { $shown } di libri
   *[other] { $shown } libri
}

### The selection bar.

many-selected = Hai selezionato { $books }
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Azioni per la selezione: { $books }
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘-clic su altri libri, poi … › Unisci in un libro…
   *[other] Ctrl+clic su altri libri, poi … › Unisci in un libro…
}
many-bar-edit = Modifica dettagli…
many-bar-shelf = Aggiungi a uno scaffale
many-bar-status = Stato
many-bar-remove = Rimuovi…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Deseleziona
# The key cap after "Clear".
many-key-esc = Esc
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Selezione rimossa
many-status-heading = Stato di { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Stato di { $books } impostato su { $status }
many-no-status = Nessuno stato
many-no-status-line = I libri escono da tutte le schede di stato. L’avanzamento resta.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = I libri al 100% iniziano una nuova lettura dallo 0%
many-shelves-heading = Aggiungi { $books } a uno scaffale
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } su { $count } libri
many-shelf-add = Aggiungi
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = Dopo gli scaffali: Nuovo scaffale, un campo per il nome di un nuovo scaffale, poi Aggiungi. Freccia giù dopo l’ultimo scaffale porta al campo.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } su { $count } libri. Dopo gli scaffali: Nuovo scaffale, un campo per il nome di un nuovo scaffale, poi Aggiungi. Freccia giù dopo l’ultimo scaffale porta al campo.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = Hai aggiunto { $books } allo scaffale { $shelf }
many-cancel = Annulla

### The alert of "Remove…".

many-remove-title = Vuoi rimuovere { $books } da { $library }?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = questa biblioteca
# A title of a book in the text of the alert.
many-quoted-title = “{ $title }”
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = Le copie sul tuo { $kind } restano.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = Dopo la rimozione, l’avviso offre Annulla modifica per qualche secondo. Poi non puoi più ripristinarli. I loro dati vengono eliminati dal disco quando liberi lo spazio della biblioteca.
many-remove-button = Rimuovi { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
    [one] 1 libro rimosso
    [many] { $shown } di libri rimossi
   *[other] { $shown } libri rimossi
}.

### The sheet "Edit details of many books".

many-title = Modifica i dettagli di { $books }
# The books after the first covers: "and 7 more".
many-more = e { $count } in più
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } e { $others ->
    [one] 1 altro autore
    [many] altri { $others } di autori
   *[other] altri { $others } autori
}
# The status while the app reads the details.
many-reading = Lettura dei dettagli
many-authors = Autori
many-genres = Generi
many-tags = Tag
many-series = Serie
many-number = Numero nella serie
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = Numera in ordine
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = da
many-publisher = Editore
many-published = Pubblicazione
many-language = Lingua
many-section = Sezione nella biblioteca 3D
# The modes of a list field.
many-mode-replace = Sostituisci con
many-mode-add = Aggiungi
many-mode-remove = Rimuovi
# The placeholders of the fields.
many-mixed = Valori diversi
many-add-author = Aggiungi autore
many-add-genre = Aggiungi genere
many-add-tag = Aggiungi tag
many-not-set = Nessun valore
many-automatic = Automatica
# The second line of Automatic in the section menu.
many-automatic-line = Dai generi e dai tag
# The line under a changed field: "Was Mixed values · Undo".
many-was = Prima
many-undo = Annulla modifica
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Ogni libro conserva gli altri autori.
    [genres] Ogni libro conserva gli altri generi.
   *[tags] Ogni libro conserva gli altri tag.
}
many-was-remove = Ogni libro che lo ha lo perde.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = Da { $from } a { $last }, nell’ordine della biblioteca: { $order }
many-changes = { $count ->
    [0] Nessuna modifica.
    [one] 1 modifica.
    [many] { $count } di modifiche.
   *[other] { $count } modifiche.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] 1 di questi libri è sul tuo { $kind }. Conserva i vecchi dettagli finché non lo invii di nuovo.
    [many] { $count } di questi libri sono sul tuo { $kind }. Conservano i vecchi dettagli finché non li invii di nuovo.
   *[other] { $count } di questi libri sono sul tuo { $kind }. Conservano i vecchi dettagli finché non li invii di nuovo.
}
many-save = Salva { $books }
# The status while the app saves.
many-saving = Salvataggio dei dettagli
many-nothing-changed = Non è cambiato nulla.
many-saved = { $count ->
    [one] 1 libro salvato
    [many] { $shown } di libri salvati
   *[other] { $shown } libri salvati
}.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] Vuoi scartare 1 modifica?
    [many] Vuoi scartare { $count } di modifiche?
   *[other] Vuoi scartare { $count } modifiche?
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] torna com’era.
    [many] tornano com’erano.
   *[other] tornano com’erano.
}
many-keep-editing = Continua a modificare
many-discard = Scarta le modifiche

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, valori diversi
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = Primo numero (1 se lo lasci vuoto)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Annulla modifica: { $field }
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
