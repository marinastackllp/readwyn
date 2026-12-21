## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Modifica dettagli
edit-fetch-metadata = Recupera dettagli
# The status while the app fetches.
edit-fetching-metadata = Recupero dei dettagli
edit-cancel = Annulla
# The status while the app saves.
edit-saving = Salvataggio dei dettagli

### The labels and the placeholders of the fields.

edit-label-title = Titolo
edit-authors = Autori
edit-genres = Generi
edit-tags = Tag
edit-label-series = Serie
edit-label-number = Numero nella serie
edit-label-publisher = Editore
edit-label-published = Pubblicazione
edit-label-language = Lingua
edit-label-pages = Pagine
edit-label-voice = Voce
edit-label-section = Sezione nella biblioteca 3D
edit-label-description = Descrizione
edit-identifiers = Identificativi
edit-identifiers-none = Nessun identificativo
edit-add-identifier = Aggiungi identificativo
edit-placeholder-title = Titolo
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Nessun valore
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Prima conta le parole
edit-placeholder-description = Nessuna descrizione
edit-placeholder-author = Aggiungi autore
edit-placeholder-genre = Aggiungi genere
edit-placeholder-tag = Aggiungi tag
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = A capo aggiunge il nome. Anche Tab lo aggiunge e passa oltre.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = Rimuovi { $name }
edit-not-set = Nessun valore
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automatica
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automatica ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = Dai generi e dai tag
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } dal numero di parole
# The note under the page count.
edit-note-word-count = Dal numero di parole

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = Altri dettagli
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = Altri dettagli · { $count ->
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = Altri dettagli, { $count ->
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Prima
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = Ora include { $names }
edit-undo = Annulla modifica

### The voice.

edit-voice-note = Legge ad alta voce il libro e le parole cercate.
edit-system-voice = Voce di sistema
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
edit-region-au = Australia
edit-region-gb = Regno Unito
edit-region-us = Stati Uniti
edit-region-ca = Canada
edit-region-in = India
edit-region-ie = Irlanda
edit-region-nz = Nuova Zelanda
edit-region-za = Sudafrica
edit-region-fr = Francia
edit-region-be = Belgio
edit-region-ch = Svizzera
edit-region-es = Spagna
edit-region-mx = Messico
edit-region-br = Brasile
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automatica · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = in base al luogo della storia
# The spelling of the text, for example "colour" or "color".
edit-voice-from-spelling = in base alla grafia
edit-voice-from-isbn = in base all’ISBN
edit-voice-from-publisher = in base all’editore
edit-voice-from-language-tag = in base al codice della lingua
edit-voice-from-settings = Automatica · in base alle Impostazioni
edit-voice-automatic-none = { $system ->
    [mac] Automatica · ancora nessuna voce in { $language } su questo Mac
   *[other] Automatica · ancora nessuna voce in { $language } su questo computer
}
edit-voice-chosen = Scelta da te
edit-voice-chosen-lookup = Scelta da te · solo per le parole cercate
# The items of the Voice menu.
edit-voice-automatic = Automatica · { $voice }
edit-voice-line-settings = La voce in { $language } nelle Impostazioni
edit-voice-line-accent = L’accento più vicino a quello del libro
edit-voice-line-none = { $system ->
    [mac] Ancora nessuna voce in { $language } su questo Mac
   *[other] Ancora nessuna voce in { $language } su questo computer
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Solo per le parole cercate · { $accent }

### The cover and the spine.

edit-change-cover = Cambia copertina
edit-choose-image = Scegli un’immagine…
# The button of the file dialog.
edit-choose-prompt = Scegli
edit-paste-image = Incolla immagine
edit-clipboard-no-image = Gli appunti non contengono immagini.
edit-cover-from-file = Usa la copertina del file del libro
edit-fetch-cover = Recupera una copertina
edit-cover-from-open-library = Da Open Library
edit-cover-from-google = Da Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Recupero di una copertina
edit-remove-cover = Rimuovi copertina
edit-no-cover = Nessuna copertina
edit-new-cover = Nuova copertina
# The source has no-break spaces: "New cover · Open Library".
edit-new-cover-from = Nuova copertina · { $source }
edit-spine = Dorso
edit-change-spine = Cambia dorso
edit-spine-from-file = Usa il dorso del file del libro
edit-remove-spine = Rimuovi dorso
edit-no-spine = Nessuna immagine del dorso
edit-new-spine = Nuovo dorso
edit-spine-chosen = Immagine scelta
edit-spine-book-file = Dal file del libro
edit-spine-from-cover = Creato dalla copertina

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Niente di nuovo da { $sources }.
edit-fetch-nothing-new-line = I campi conservano i loro valori.
edit-fetched = Dettagli recuperati da { $sources }. { $count ->
    [one] 1 campo modificato
    [many] { $count } di campi modificati
   *[other] { $count } campi modificati
}.
edit-fetched-line = Controllali, annulla le modifiche che non vuoi, poi salva. Un recupero non cambia mai i tag.

### The foot of the sheet.

edit-summary = { $count ->
    [0] Nessuna modifica
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
}
# The kind is the kind of the device: "Kobo".
edit-summary-device = { $count ->
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
} · il tuo { $kind } conserva i vecchi dettagli finché non invii di nuovo il libro
edit-save = { $count ->
    [0] Salva
    [one] Salva 1 modifica
    [many] Salva { $count } di modifiche
   *[other] Salva { $count } modifiche
}
edit-changes = { $count ->
    [0] Nessuna modifica.
    [one] 1 modifica.
    [many] { $count } di modifiche.
   *[other] { $count } modifiche.
}
edit-device-keeps = Il tuo { $kind } conserva i vecchi dettagli finché non invii di nuovo il libro.
edit-saved = { $count ->
    [0] Nessuna modifica.
    [one] 1 modifica salvata.
    [many] { $count } di modifiche salvate.
   *[other] { $count } modifiche salvate.
}

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] Vuoi scartare 1 modifica?
    [many] Vuoi scartare { $count } di modifiche?
   *[other] Vuoi scartare { $count } modifiche?
}
# The fields in the text of the alert.
edit-field-title = il titolo
edit-field-authors = gli autori
edit-field-series = la serie
edit-field-number = il numero nella serie
edit-field-publisher = l’editore
edit-field-published = la data di pubblicazione
edit-field-language = la lingua
edit-field-pages = il numero di pagine
edit-field-voice = la voce
edit-field-genres = i generi
edit-field-tags = i tag
edit-field-section = la sezione nella biblioteca 3D
edit-field-description = la descrizione
edit-field-cover = la copertina
edit-field-spine = il dorso
edit-field-isbn = l’ISBN
# Another identifier: "the Goodreads ID".
edit-field-identifier = l’identificativo { $scheme }
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Identificativo, { $scheme }
edit-fields-others = { $first }, { $second } e { $others ->
    [one] 1 altro campo
    [many] altri { $others } di campi
   *[other] altri { $others } campi
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] torna com’era.
    [many] tornano com’erano.
   *[other] tornano com’erano.
}
edit-keep-editing = Continua a modificare
edit-discard = Scarta le modifiche

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label } ({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label }: { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = Annulla modifica: { $field }
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Prima: { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = Ora include { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = Hai aggiunto { $name } tra { $field }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = Hai rimosso { $name }: non è più tra { $field }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Autore
    [genres] Genere
   *[tags] Tag
} { $index } di { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1 se lo lasci vuoto
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } Il numero nella serie è { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Modifica dettagli: { $title }, di { $authors }
edit-dialog-spoken-no-author = Modifica dettagli: { $title }
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = Il lettore si è chiuso. Modifica dettagli si apre sopra la pagina del libro.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = A capo in un campo salva. Altri dettagli, dopo la descrizione, mostra gli altri campi. Dopo Salva, Tab passa a Recupera dettagli e alla copertina.
