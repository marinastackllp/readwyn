## The sheet Edit details of one book: crates/ryn-view/src/edit/, crates/ryn-ui/src/edit/,
## and the boards EditDetails*.dc.html of design/quire/.

edit-title = Modifier les informations
edit-fetch-metadata = Récupérer les informations
# The status while the app fetches.
edit-fetching-metadata = Récupération des informations
edit-cancel = Annuler
# The status while the app saves.
edit-saving = Enregistrement des informations

### The labels and the placeholders of the fields.

edit-label-title = Titre
edit-authors = Auteurs
edit-genres = Genres
edit-tags = Étiquettes
edit-label-series = Série
edit-label-number = Numéro dans la série
edit-label-publisher = Éditeur
edit-label-published = Date de publication
edit-label-language = Langue
edit-label-pages = Pages
edit-label-voice = Voix
edit-label-section = Section dans la bibliothèque 3D
edit-label-description = Description
edit-identifiers = Identifiants
edit-identifiers-none = Aucun identifiant
edit-add-identifier = Ajouter un identifiant
edit-placeholder-title = Titre
# The placeholder of the empty Series field and of the empty Publisher field.
edit-placeholder-none = Non défini
# The placeholder of the page count of a book without a page count.
edit-placeholder-count-words = Compter d’abord les mots
edit-placeholder-description = Aucune description
edit-placeholder-author = Ajouter un auteur
edit-placeholder-genre = Ajouter un genre
edit-placeholder-tag = Ajouter une étiquette
# The description of the fields Add author, Add genre and Add tag, for a screen reader.
edit-add-name-hint = Retour ajoute le nom. Tab l’ajoute aussi, et passe à la suite.
# The name of a chip in a list field, for a screen reader: "Remove George Eliot".
edit-remove-name = Retirer { $name }
edit-not-set = Non défini
# The automatic voice of the book: the value of the Voice field, its item in the Voice
# menu, and its note.
edit-automatic = Automatique
# The automatic section: "Automatic (Fantasy)".
edit-section-automatic = Automatique ({ $section })
# The second line of Automatic in the section menu.
edit-automatic-line = D’après les genres et les étiquettes
# An estimated page count: "312 from the word count".
edit-pages-from-word-count = { $pages } d’après le nombre de mots
# The note under the page count.
edit-note-word-count = D’après le nombre de mots

### More details: the button after the description that shows or hides the other fields.

# The other fields are the publisher, the date, the language, the pages, the voice, the
# section, the spine and the identifiers.
edit-more-details = Plus d’informations
# The button while the other fields are hidden and some of them have a change: "More
# details · 2 changes".
edit-more-details-changes = Plus d’informations · { $count ->
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
}
# The name of that button for a screen reader: "More details, 2 changes".
edit-more-details-changes-spoken = Plus d’informations, { $count ->
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
}

### The line under a changed field.

# The label before the old value of a changed field: "Was 2000".
edit-was = Avant
# The line over a list field of the values that it gained: "Added Victorian and Romance".
# "names" is the names, joined as book-list-and joins them; the line draws them in bold.
edit-added = Ajouts : { $names }
edit-undo = Restaurer

### The voice.

edit-voice-note = Lit le livre à voix haute et énonce les mots cherchés.
edit-system-voice = Voix du système
# A voice with its region: "English (Australia)".
edit-voice-name = { $language } ({ $region })
# The regions of the voices.
edit-region-au = Australie
edit-region-gb = Royaume-Uni
edit-region-us = États-Unis
edit-region-ca = Canada
edit-region-in = Inde
edit-region-ie = Irlande
edit-region-nz = Nouvelle-Zélande
edit-region-za = Afrique du Sud
edit-region-fr = France
edit-region-be = Belgique
edit-region-ch = Suisse
edit-region-es = Espagne
edit-region-mx = Mexique
edit-region-br = Brésil
# Where the automatic voice comes from: "Automatic · from the ISBN".
edit-voice-automatic-from = Automatique · { $source }
# "the place of the story" is where the story takes place: words of a place in the text,
# for example "arvo" (Australia) or "lakh" (India). It is not a setting of the app.
edit-voice-from-setting = d’après le lieu de l’histoire
# The spelling of the text, for example "colour" or "color".
edit-voice-from-spelling = d’après l’orthographe
edit-voice-from-isbn = d’après l’ISBN
edit-voice-from-publisher = d’après l’éditeur
edit-voice-from-language-tag = d’après la balise de langue
edit-voice-from-settings = Automatique · d’après les Réglages
edit-voice-automatic-none = { $system ->
    [mac] Automatique · aucune voix ({ $language }) sur ce Mac pour l’instant
   *[other] Automatique · aucune voix ({ $language }) sur cet ordinateur pour l’instant
}
edit-voice-chosen = Choisie par vous
edit-voice-chosen-lookup = Choisie par vous · uniquement pour les mots cherchés
# The items of the Voice menu.
edit-voice-automatic = Automatique · { $voice }
edit-voice-line-settings = La voix ({ $language }) définie dans les Réglages
edit-voice-line-accent = L’accent le plus proche de celui du livre
edit-voice-line-none = { $system ->
    [mac] Aucune voix ({ $language }) sur ce Mac pour l’instant
   *[other] Aucune voix ({ $language }) sur cet ordinateur pour l’instant
}
# The second line of System voice. "accent" is a text of edit-voice-name.
edit-voice-system-line = Uniquement pour les mots cherchés · { $accent }

### The cover and the spine.

edit-change-cover = Changer la couverture
edit-choose-image = Choisir une image…
# The button of the file dialog.
edit-choose-prompt = Choisir
edit-paste-image = Coller l’image
edit-clipboard-no-image = Le presse-papiers ne contient aucune image.
edit-cover-from-file = Utiliser la couverture du fichier du livre
edit-fetch-cover = Récupérer une couverture
edit-cover-from-open-library = Depuis Open Library
edit-cover-from-google = Depuis Google Books
# The status while the app fetches a cover.
edit-fetching-cover = Récupération d’une couverture
edit-remove-cover = Retirer la couverture
edit-no-cover = Aucune couverture
edit-new-cover = Nouvelle couverture
# The source has no-break spaces: "New cover · Open Library".
edit-new-cover-from = Nouvelle couverture · { $source }
edit-spine = Dos
edit-change-spine = Changer le dos
edit-spine-from-file = Utiliser le dos du fichier du livre
edit-remove-spine = Retirer le dos
edit-no-spine = Aucune image du dos
edit-new-spine = Nouveau dos
edit-spine-chosen = Image choisie
edit-spine-book-file = Depuis le fichier du livre
edit-spine-from-cover = D’après la couverture

### The fetch of metadata.

# "sources" names the sources: "Open Library and Google Books".
edit-fetch-nothing-new = Rien de nouveau depuis { $sources }.
edit-fetch-nothing-new-line = Les champs conservent leurs valeurs.
edit-fetched = Informations récupérées depuis { $sources }. { $count ->
    [one] { $count } champ changé
    [many] { $count } champs changés
   *[other] { $count } champs changés
}.
edit-fetched-line = Vérifiez-les, restaurez ceux que vous ne voulez pas, puis enregistrez. Une récupération ne change jamais les étiquettes.

### The foot of the sheet.

edit-summary = { $count ->
    [0] Aucune modification
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
}
# The kind is the kind of the device: "Kobo".
edit-summary-device = { $count ->
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
} · votre { $kind } conserve les anciennes informations jusqu’à ce que vous renvoyiez le livre
edit-save = { $count ->
    [0] Enregistrer
    [one] Enregistrer { $count } modification
    [many] Enregistrer { $count } modifications
   *[other] Enregistrer { $count } modifications
}
edit-changes = { $count ->
    [0] Aucune modification.
    [one] { $count } modification.
    [many] { $count } modifications.
   *[other] { $count } modifications.
}
edit-device-keeps = Votre { $kind } conserve les anciennes informations jusqu’à ce que vous renvoyiez le livre.
edit-saved = { $count ->
    [0] Rien n’a changé.
    [one] { $count } modification enregistrée.
    [many] { $count } modifications enregistrées.
   *[other] { $count } modifications enregistrées.
}

### The alert of Cancel with changes.

edit-discard-title = { $count ->
    [one] Abandonner { $count } modification ?
    [many] Abandonner { $count } modifications ?
   *[other] Abandonner { $count } modifications ?
}
# The fields in the text of the alert.
edit-field-title = le titre
edit-field-authors = les auteurs
edit-field-series = la série
edit-field-number = le numéro dans la série
edit-field-publisher = l’éditeur
edit-field-published = la date de publication
edit-field-language = la langue
edit-field-pages = le nombre de pages
edit-field-voice = la voix
edit-field-genres = les genres
edit-field-tags = les étiquettes
edit-field-section = la section dans la bibliothèque 3D
edit-field-description = la description
edit-field-cover = la couverture
edit-field-spine = le dos
edit-field-isbn = l’ISBN
# Another identifier: "the Goodreads ID".
edit-field-identifier = l’ID { $scheme }
# The name of the field of an identifier for a screen reader. "scheme" is the label of the
# identifier, or its scheme: "Identifier, ISBN", "Identifier, uri".
edit-identifier-spoken = Identifiant, { $scheme }
edit-fields-others = { $first }, { $second } et { $others ->
    [one] { $others } autre champ
    [many] { $others } autres champs
   *[other] { $others } autres champs
}
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
edit-discard-text = { $fields } { $number ->
    [one] reprend sa valeur précédente.
    [many] reprennent leur valeur précédente.
   *[other] reprennent leur valeur précédente.
}
edit-keep-editing = Continuer à modifier
edit-discard = Abandonner les modifications

### What a screen reader hears in the sheet. The sheet shows these texts in other words,
### or not at all.

# The name of a field with the note under it: "Pages (From the word count)".
edit-label-with-note = { $label } ({ $note })
# A field that opens a menu says its label and its value: "Language: English".
edit-choice-spoken = { $label } : { $value }
# The value of the Voice field with where the voice comes from: "Heart, Automatic · from
# the spelling".
edit-voice-spoken = { $voice }, { $note }
# The name of an Undo. "field" is a text of edit-field-*: "Undo the change of the title".
edit-undo-spoken = Restaurer { $field }
# What an Undo takes back: "Was Middlemarch".
edit-was-spoken = Avant : { $old }
# What an Undo of a list takes back: "Added Victorian and Romance".
edit-added-spoken = Ajouts : { $names }
# A name went into a list. "field" is a text of edit-field-*: "Added Mira Sato to the
# authors".
edit-name-added-spoken = Ajout dans { $field } : { $name }
# A name left a list: "Removed Unknown from the authors".
edit-name-removed-spoken = { $name } ne figure plus parmi { $field }
# The end of Fetch details: the notice and its line, "Fetched from Open Library. 1 field
# changed. Check them, undo what you don’t want, then save. …".
edit-fetched-spoken = { $title } { $line }
# Where a name is in its list, after the name of its button "Remove Unknown". "kind" is
# authors, genres, or tags: "Author 1 of 2".
edit-name-place-spoken = { $kind ->
    [authors] Auteur
    [genres] Genre
   *[tags] Étiquette
} { $index } sur { $count }
# The note of an empty number in the series, in the name of the field: "Number in series
# (1 if you leave it empty)". A save gives a series without a number the number 1.
edit-note-number-default = 1 si vous le laissez vide
# The message after a save that gave a series without a number the number 1. "saved" is a
# text of edit-saved: "Saved 1 change. The number in the series is 1."
edit-saved-with-number = { $saved } Le numéro dans la série est { $number }.
# The name of the sheet, with the book that it edits: "Edit details of Walden, by Thoreau,
# Henry David". The sheet shows "Edit details" under the book.
edit-dialog-spoken = Modifier les informations de « { $title } », par { $authors }
edit-dialog-spoken-no-author = Modifier les informations de « { $title } »
# What a screen reader hears when Ctrl+E in the reader closes the reader and opens Edit
# details over the page of the book.
edit-reader-closed-spoken = Le lecteur s’est fermé. « Modifier les informations » s’ouvre au-dessus de la page du livre.
# The description of the sheet, for a screen reader: the keys, and the Tab order. "More
# details" (edit-more-details) comes after the description and shows the other fields.
# Fetch details and Change cover come after Save. Add author, Add genre and Add tag say
# their own rule of Return as they take the focus (edit-add-name-hint).
edit-dialog-keys = Retour dans un champ enregistre. Plus d’informations, après la description, affiche les autres champs. Après Enregistrer, Tab passe à Récupérer les informations et à la couverture.
