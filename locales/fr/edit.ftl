edit-title = Modifier les informations
edit-fetch-metadata = Récupérer les informations
edit-fetching-metadata = Récupération des informations
edit-cancel = Annuler
edit-saving = Enregistrement des informations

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
edit-placeholder-none = Non défini
edit-placeholder-count-words = Compter d’abord les mots
edit-placeholder-description = Aucune description
edit-placeholder-author = Ajouter un auteur
edit-placeholder-genre = Ajouter un genre
edit-placeholder-tag = Ajouter une étiquette
edit-add-name-hint = Retour ajoute le nom. Tab l’ajoute aussi, et passe à la suite.
edit-remove-name = Retirer { $name }
edit-not-set = Non défini
edit-automatic = Automatique
edit-section-automatic = Automatique ({ $section })
edit-automatic-line = D’après les genres et les étiquettes
edit-pages-from-word-count = { $pages } d’après le nombre de mots
edit-note-word-count = D’après le nombre de mots

edit-more-details = Plus d’informations
edit-more-details-changes = Plus d’informations · { $count ->
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
}
edit-more-details-changes-spoken = Plus d’informations, { $count ->
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
}

edit-was = Avant
edit-added = Ajouts : { $names }
edit-undo = Restaurer

edit-voice-note = Lit le livre à voix haute et énonce les mots cherchés.
edit-system-voice = Voix du système
edit-voice-name = { $language } ({ $region })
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
edit-voice-automatic-from = Automatique · { $source }
edit-voice-from-setting = d’après le lieu de l’histoire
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
edit-voice-automatic = Automatique · { $voice }
edit-voice-line-settings = La voix ({ $language }) définie dans les Réglages
edit-voice-line-accent = L’accent le plus proche de celui du livre
edit-voice-line-none = { $system ->
    [mac] Aucune voix ({ $language }) sur ce Mac pour l’instant
   *[other] Aucune voix ({ $language }) sur cet ordinateur pour l’instant
}
edit-voice-system-line = Uniquement pour les mots cherchés · { $accent }

edit-change-cover = Changer la couverture
edit-choose-image = Choisir une image…
edit-choose-prompt = Choisir
edit-paste-image = Coller l’image
edit-clipboard-no-image = Le presse-papiers ne contient aucune image.
edit-cover-from-file = Utiliser la couverture du fichier du livre
edit-fetch-cover = Récupérer une couverture
edit-cover-from-open-library = Depuis Open Library
edit-cover-from-google = Depuis Google Books
edit-fetching-cover = Récupération d’une couverture
edit-remove-cover = Retirer la couverture
edit-no-cover = Aucune couverture
edit-new-cover = Nouvelle couverture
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

edit-fetch-nothing-new = Rien de nouveau depuis { $sources }.
edit-fetch-nothing-new-line = Les champs conservent leurs valeurs.
edit-fetched = Informations récupérées depuis { $sources }. { $count ->
    [one] { $count } champ changé
    [many] { $count } champs changés
   *[other] { $count } champs changés
}.
edit-fetched-line = Vérifiez-les, restaurez ceux que vous ne voulez pas, puis enregistrez. Une récupération ne change jamais les étiquettes.

edit-summary = { $count ->
    [0] Aucune modification
    [one] { $count } modification
    [many] { $count } modifications
   *[other] { $count } modifications
}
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

edit-discard-title = { $count ->
    [one] Abandonner { $count } modification ?
    [many] Abandonner { $count } modifications ?
   *[other] Abandonner { $count } modifications ?
}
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
edit-field-identifier = l’ID { $scheme }
edit-identifier-spoken = Identifiant, { $scheme }
edit-fields-others = { $first }, { $second } et { $others ->
    [one] { $others } autre champ
    [many] { $others } autres champs
   *[other] { $others } autres champs
}
edit-discard-text = { $fields } { $number ->
    [one] reprend sa valeur précédente.
    [many] reprennent leur valeur précédente.
   *[other] reprennent leur valeur précédente.
}
edit-keep-editing = Continuer à modifier
edit-discard = Abandonner les modifications

edit-label-with-note = { $label } ({ $note })
edit-choice-spoken = { $label } : { $value }
edit-voice-spoken = { $voice }, { $note }
edit-undo-spoken = Restaurer { $field }
edit-was-spoken = Avant : { $old }
edit-added-spoken = Ajouts : { $names }
edit-name-added-spoken = Ajout dans { $field } : { $name }
edit-name-removed-spoken = { $name } ne figure plus parmi { $field }
edit-fetched-spoken = { $title } { $line }
edit-name-place-spoken = { $kind ->
    [authors] Auteur
    [genres] Genre
   *[tags] Étiquette
} { $index } sur { $count }
edit-note-number-default = 1 si vous le laissez vide
edit-saved-with-number = { $saved } Le numéro dans la série est { $number }.
edit-dialog-spoken = Modifier les informations de « { $title } », par { $authors }
edit-dialog-spoken-no-author = Modifier les informations de « { $title } »
edit-reader-closed-spoken = Le lecteur s’est fermé. « Modifier les informations » s’ouvre au-dessus de la page du livre.
edit-dialog-keys = Retour dans un champ enregistre. Plus d’informations, après la description, affiche les autres champs. Après Enregistrer, Tab passe à Récupérer les informations et à la couverture.
edit-not-saved = Les informations n’ont pas été enregistrées. { $reason }
edit-cover-not-loaded = Impossible de charger la couverture. { $reason }
edit-spine-not-loaded = Impossible de charger le dos du livre. { $reason }
