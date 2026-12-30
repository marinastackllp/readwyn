edit-title = Modifica dettagli
edit-fetch-metadata = Recupera dettagli
edit-fetching-metadata = Recupero dei dettagli
edit-cancel = Annulla
edit-saving = Salvataggio dei dettagli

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
edit-placeholder-none = Nessun valore
edit-placeholder-count-words = Prima conta le parole
edit-placeholder-description = Nessuna descrizione
edit-placeholder-author = Aggiungi autore
edit-placeholder-genre = Aggiungi genere
edit-placeholder-tag = Aggiungi tag
edit-add-name-hint = A capo aggiunge il nome. Anche Tab lo aggiunge e passa oltre.
edit-remove-name = Rimuovi { $name }
edit-not-set = Nessun valore
edit-automatic = Automatica
edit-section-automatic = Automatica ({ $section })
edit-automatic-line = Dai generi e dai tag
edit-pages-from-word-count = { $pages } dal numero di parole
edit-note-word-count = Dal numero di parole

edit-more-details = Altri dettagli
edit-more-details-changes = Altri dettagli · { $count ->
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
}
edit-more-details-changes-spoken = Altri dettagli, { $count ->
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
}

edit-was = Prima
edit-added = Ora include { $names }
edit-undo = Annulla modifica

edit-voice-note = Legge ad alta voce il libro e le parole cercate.
edit-system-voice = Voce di sistema
edit-voice-name = { $language } ({ $region })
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
edit-voice-automatic-from = Automatica · { $source }
edit-voice-from-setting = in base al luogo della storia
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
edit-voice-automatic = Automatica · { $voice }
edit-voice-line-settings = La voce in { $language } nelle Impostazioni
edit-voice-line-accent = L’accento più vicino a quello del libro
edit-voice-line-none = { $system ->
    [mac] Ancora nessuna voce in { $language } su questo Mac
   *[other] Ancora nessuna voce in { $language } su questo computer
}
edit-voice-system-line = Solo per le parole cercate · { $accent }

edit-change-cover = Cambia copertina
edit-choose-image = Scegli un’immagine…
edit-choose-prompt = Scegli
edit-paste-image = Incolla immagine
edit-clipboard-no-image = Gli appunti non contengono immagini.
edit-cover-from-file = Usa la copertina del file del libro
edit-fetch-cover = Recupera una copertina
edit-cover-from-open-library = Da Open Library
edit-cover-from-google = Da Google Books
edit-fetching-cover = Recupero di una copertina
edit-remove-cover = Rimuovi copertina
edit-no-cover = Nessuna copertina
edit-new-cover = Nuova copertina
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

edit-fetch-nothing-new = Niente di nuovo da { $sources }.
edit-fetch-nothing-new-line = I campi conservano i loro valori.
edit-fetched = Dettagli recuperati da { $sources }. { $count ->
    [one] 1 campo modificato
    [many] { $count } di campi modificati
   *[other] { $count } campi modificati
}.
edit-fetched-line = Controllali, annulla le modifiche che non vuoi, poi salva. Un recupero non cambia mai i tag.

edit-summary = { $count ->
    [0] Nessuna modifica
    [one] 1 modifica
    [many] { $count } di modifiche
   *[other] { $count } modifiche
}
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

edit-discard-title = { $count ->
    [one] Vuoi scartare 1 modifica?
    [many] Vuoi scartare { $count } di modifiche?
   *[other] Vuoi scartare { $count } modifiche?
}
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
edit-field-identifier = l’identificativo { $scheme }
edit-identifier-spoken = Identificativo, { $scheme }
edit-fields-others = { $first }, { $second } e { $others ->
    [one] 1 altro campo
    [many] altri { $others } di campi
   *[other] altri { $others } campi
}
edit-discard-text = { $fields } { $number ->
    [one] torna com’era.
    [many] tornano com’erano.
   *[other] tornano com’erano.
}
edit-keep-editing = Continua a modificare
edit-discard = Scarta le modifiche

edit-label-with-note = { $label } ({ $note })
edit-choice-spoken = { $label }: { $value }
edit-voice-spoken = { $voice }, { $note }
edit-undo-spoken = Annulla modifica: { $field }
edit-was-spoken = Prima: { $old }
edit-added-spoken = Ora include { $names }
edit-name-added-spoken = Hai aggiunto { $name } tra { $field }
edit-name-removed-spoken = Hai rimosso { $name }: non è più tra { $field }
edit-fetched-spoken = { $title } { $line }
edit-name-place-spoken = { $kind ->
    [authors] Autore
    [genres] Genere
   *[tags] Tag
} { $index } di { $count }
edit-note-number-default = 1 se lo lasci vuoto
edit-saved-with-number = { $saved } Il numero nella serie è { $number }.
edit-dialog-spoken = Modifica dettagli: { $title }, di { $authors }
edit-dialog-spoken-no-author = Modifica dettagli: { $title }
edit-reader-closed-spoken = Il lettore si è chiuso. Modifica dettagli si apre sopra la pagina del libro.
edit-dialog-keys = A capo in un campo salva. Altri dettagli, dopo la descrizione, mostra gli altri campi. Dopo Salva, Tab passa a Recupera dettagli e alla copertina.
edit-not-saved = I dettagli non sono stati salvati. { $reason }
edit-cover-not-loaded = Impossibile caricare la copertina. { $reason }
edit-spine-not-loaded = Impossibile caricare il dorso. { $reason }
