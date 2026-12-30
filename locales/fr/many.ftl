many-books = { $count ->
    [one] { $count } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}

many-selected = { $books } sélectionnés
many-bar-spoken = Actions pour la sélection : { $books }
many-merge-hint = { $system ->
    [mac] ⌘-clic sur d’autres livres, puis … › Fusionner en un seul livre…
   *[other] Ctrl+clic sur d’autres livres, puis … › Fusionner en un seul livre…
}
many-bar-edit = Modifier les informations…
many-bar-shelf = Ajouter à une étagère
many-bar-status = Statut
many-bar-remove = Retirer…
many-bar-clear = Désélectionner
many-key-esc = Échap
many-selection-cleared = Sélection effacée
many-status-heading = Statut de { $books }
many-status-set = Statut de { $books } défini sur « { $status } »
many-no-status = Aucun statut
many-no-status-line = Les livres quittent tous les onglets de statut. La progression reste.
many-reread-line = Les livres à 100 % commencent une nouvelle lecture à 0 %
many-shelves-heading = Ajouter { $books } à une étagère
many-shelf-share = { $on } sur les { $count } livres
many-shelf-add = Ajouter
many-shelves-after = Après les étagères : Nouvelle étagère, un champ pour le nom d’une nouvelle étagère, puis Ajouter. Flèche bas après la dernière étagère mène au champ.
many-shelf-first-share = { $on } sur les { $count } livres. Après les étagères : Nouvelle étagère, un champ pour le nom d’une nouvelle étagère, puis Ajouter. Flèche bas après la dernière étagère mène au champ.
many-shelf-added = Livres ajoutés à l’étagère « { $shelf } » : { $books }
many-cancel = Annuler

many-remove-title = Retirer { $books } de « { $library } » ?
many-the-library = la bibliothèque
many-quoted-title = « { $title } »
many-remove-others = { $named } et { $others ->
    [one] { $others } autre livre
    [many] { $others } autres livres
   *[other] { $others } autres livres
}
many-remove-go = { $subject } sont retirés, avec leurs fichiers.
many-remove-go-highlights = { $subject } sont retirés, avec leurs fichiers et { $highlights ->
    [one] { $highlights } surlignage
    [many] { $highlights } surlignages
   *[other] { $highlights } surlignages
}.
many-remove-go-reviews = { $subject } sont retirés, avec leurs fichiers et { $reviews ->
    [one] votre avis
    [many] vos avis
   *[other] vos avis
}.
many-remove-go-highlights-reviews = { $subject } sont retirés, avec leurs fichiers, { $highlights ->
    [one] { $highlights } surlignage
    [many] { $highlights } surlignages
   *[other] { $highlights } surlignages
} et { $reviews ->
    [one] votre avis
    [many] vos avis
   *[other] vos avis
}.
many-remove-copies-stay = Les copies sur votre { $kind } restent.
many-remove-cant-undo = Après le retrait, la notification propose Annuler pendant quelques secondes. Ensuite, vous ne pourrez plus restaurer ces livres. Leurs données quittent le disque quand vous libérez l’espace de la bibliothèque.
many-remove-button = Retirer { $books }
many-removed = { $count ->
    [one] { $count } livre retiré
    [many] { $shown } livres retirés
   *[other] { $shown } livres retirés
}.

many-title = Modifier les informations de { $books }
many-more = et { $count } de plus
many-authors-others = { $first }, { $second } et { $others ->
    [one] { $others } autre auteur
    [many] { $others } autres auteurs
   *[other] { $others } autres auteurs
}
many-reading = Lecture des informations
many-authors = Auteurs
many-genres = Genres
many-tags = Étiquettes
many-series = Série
many-number = Numéro dans la série
many-number-in-order = Numéroter dans l’ordre
many-number-from = à partir de
many-publisher = Éditeur
many-published = Date de publication
many-language = Langue
many-section = Section dans la bibliothèque 3D
many-mode-replace = Remplacer par
many-mode-add = Ajouter
many-mode-remove = Retirer
many-mixed = Valeurs multiples
many-add-author = Ajouter un auteur
many-add-genre = Ajouter un genre
many-add-tag = Ajouter une étiquette
many-not-set = Non défini
many-automatic = Automatique
many-automatic-line = D’après les genres et les étiquettes
many-was = Avant
many-undo = Restaurer
many-was-add = { $field ->
    [authors] Chaque livre conserve ses autres auteurs.
    [genres] Chaque livre conserve ses autres genres.
   *[tags] Chaque livre conserve ses autres étiquettes.
}
many-was-remove = Chaque livre qui a cette valeur la perd.
many-was-number = { $from } à { $last }, dans l’ordre de la bibliothèque : { $order }
many-changes = { $count ->
    [0] Aucune modification.
    [one] { $count } modification.
    [many] { $count } modifications.
   *[other] { $count } modifications.
}
many-on-device = { $count ->
    [one] { $count } de ces livres est sur votre { $kind }. Il conserve les anciennes informations jusqu’à ce que vous le renvoyiez.
    [many] { $count } de ces livres sont sur votre { $kind }. Ils conservent les anciennes informations jusqu’à ce que vous les renvoyiez.
   *[other] { $count } de ces livres sont sur votre { $kind }. Ils conservent les anciennes informations jusqu’à ce que vous les renvoyiez.
}
many-save = Enregistrer { $books }
many-saving = Enregistrement des informations
many-nothing-changed = Rien n’a changé.
many-saved = { $count ->
    [one] { $count } livre enregistré
    [many] { $shown } livres enregistrés
   *[other] { $shown } livres enregistrés
}.

many-discard-title = { $count ->
    [one] Abandonner { $count } modification ?
    [many] Abandonner { $count } modifications ?
   *[other] Abandonner { $count } modifications ?
}
many-field-authors = les auteurs
many-field-series = la série
many-field-number = les numéros dans la série
many-field-publisher = l’éditeur
many-field-published = la date de publication
many-field-language = la langue
many-field-genres = les genres
many-field-tags = les étiquettes
many-field-section = la section dans la bibliothèque 3D
many-fields-others = { $first }, { $second } et { $others ->
    [one] { $others } autre champ
    [many] { $others } autres champs
   *[other] { $others } autres champs
}
many-discard-text = { $fields } { $number ->
    [one] reprend sa valeur précédente.
    [many] reprennent leur valeur précédente.
   *[other] reprennent leur valeur précédente.
}
many-keep-editing = Continuer à modifier
many-discard = Abandonner les modifications

many-field-mixed-spoken = { $label }, valeurs multiples
many-from-spoken = Premier numéro (1 si vous le laissez vide)
many-undo-spoken = Restaurer la valeur précédente : { $field }
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
many-status-not-saved = Le statut des livres n’a pas été enregistré. { $reason }
many-shelf-on-not-saved = Les livres n’ont pas été ajoutés à l’étagère { $shelf }. { $reason }
many-shelf-off-not-saved = Les livres n’ont pas été retirés de l’étagère { $shelf }. { $reason }
many-details-not-loaded = Impossible de charger les informations des livres. { $reason }
many-not-removed = Les livres n’ont pas été retirés. { $reason }
