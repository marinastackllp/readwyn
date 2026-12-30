smart-field-status = Statut
smart-field-pages = Pages
smart-field-language = Langue
smart-field-author = Auteur
smart-field-genre = Genre
smart-field-rating = Évaluation
smart-field-last-read = Dernière lecture
smart-field-date-added = Date d’ajout
smart-field-tag = Étiquette
smart-field-shelf = Étagère
smart-field-series = Série
smart-field-format = Format
smart-condition-is = est
smart-condition-is-not = n’est pas
smart-condition-contains = contient
smart-condition-is-under = est inférieur à
smart-condition-is-over = est supérieur à
smart-condition-in-last-days = au cours des derniers
smart-condition-not-in-last-days = pas au cours des derniers
smart-condition-not-rated = n’est pas évalué
smart-condition-never = jamais

smart-title-new = Nouvelle étagère intelligente
smart-title-edit = Modifier l’étagère intelligente
smart-sheet-line = Les livres rejoignent et quittent cette étagère d’eux-mêmes.
smart-title-shelf = Modifier l’étagère
smart-sheet-line-hand = Vous avez placé vous-même les livres sur cette étagère.
smart-name = Nom
smart-name-placeholder = Nommer cette étagère
smart-name-taken = Une étagère porte déjà ce nom. Choisissez un autre nom.
smart-matching-before = Livres qui correspondent à
smart-matching-after = règles
smart-match-all = toutes ces
smart-match-any = au moins une de ces
smart-matching-spoken =
    Livres qui correspondent à { $matching ->
        [all] toutes ces
        [any] au moins une de ces
       *[other] { $matching }
    } règles
smart-rule-field-spoken = Règle { $number }, champ : { $value }
smart-rule-condition-spoken = Règle { $number }, condition : { $value }
smart-rule-value-spoken = Règle { $number }, valeur : { $value }
smart-choice-description = Ouvre un menu de choix
smart-rule-value-field-spoken = Règle { $number }, valeur
smart-remove-rule-spoken = Retirer la règle { $number }
smart-add-rule = Ajouter une règle
smart-rule-unknown = Une version plus récente de { -brand-name } a créé cette règle. Elle ne correspond à aucun livre ici.
smart-rule-days-unit = { $count ->
    [one] jour
    [many] jours
   *[other] jours
}
smart-value-none = Rien pour l’instant
smart-no-status = Aucun statut
smart-placeholder-days = Nombre
smart-placeholder-pages = Nombre de pages
smart-placeholder-status = Choisir un statut
smart-placeholder-language = Choisir une langue
smart-placeholder-genre = Choisir un genre
smart-placeholder-rating = Choisir une évaluation
smart-placeholder-shelf = Choisir une étagère
smart-placeholder-format = Choisir un format
smart-placeholder-author = Un nom
smart-placeholder-tag = Une étiquette
smart-placeholder-series = Une série
smart-rating-stars = { $count ->
    [one] { $stars } étoile
    [many] { $stars } étoiles
   *[other] { $stars } étoiles
}
smart-rating-stars-half = { $whole ->
    [one] { $stars } étoile
    [many] { $stars } étoiles
   *[other] { $stars } étoiles
}
smart-save = Enregistrer
smart-create = Créer l’étagère
smart-cancel = Annuler
smart-delete = Supprimer l’étagère…

smart-panel-no-rules = Aucune règle pour l’instant
smart-panel-no-rules-line = Ajoutez une règle pour voir les livres qui correspondent.
smart-panel-none-complete = Aucune règle n’est encore complète
smart-panel-none-complete-line = Terminez une règle pour voir les livres qui correspondent.
smart-panel-counting = Comptage…
smart-panel-failed = Impossible de compter les livres pour le moment.
smart-panel-failed-line = Réessayez dans un instant.
smart-panel-no-match = Aucun livre ne correspond
smart-panel-match = { $count ->
    [one] { $shown } livre correspond
    [many] { $shown } livres correspondent
   *[other] { $shown } livres correspondent
}
smart-panel-not-complete = { $count ->
    [one] { $count } règle est incomplète. Elle ne compte pas encore.
    [many] { $count } règles sont incomplètes. Elles ne comptent pas encore.
   *[other] { $count } règles sont incomplètes. Elles ne comptent pas encore.
}
smart-panel-finishing-leaves = Un livre terminé quitte cette étagère.
smart-no-match = Un livre rejoint cette étagère dès qu’il correspond.
smart-no-match-unknown = { $system ->
    [mac] Cette étagère exige toutes les règles, et ce Mac ne peut pas lire l’une d’elles. Mettez à jour { -brand-name }, ou modifiez la règle.
   *[other] Cette étagère exige toutes les règles, et cet ordinateur ne peut pas lire l’une d’elles. Mettez à jour { -brand-name }, ou modifiez la règle.
}

smart-delete-title = Supprimer « { $name } » ?
smart-delete-message = { $count ->
    [0] Vos livres restent dans votre bibliothèque.
    [one] Le livre reste dans votre bibliothèque.
    [many] Les { $shown } livres restent dans votre bibliothèque.
   *[other] Les { $shown } livres restent dans votre bibliothèque.
} { $system ->
    [mac] Seule cette étagère disparaît, sur chaque Mac.
   *[other] Seule cette étagère disparaît, sur chaque ordinateur.
} Cette action est irréversible.
smart-delete-hand-message = { $count ->
    [0] Vos livres restent dans votre bibliothèque et quittent cette étagère
    [one] Le livre reste dans votre bibliothèque et quitte cette étagère
    [many] Les { $shown } livres restent dans votre bibliothèque et quittent cette étagère
   *[other] Les { $shown } livres restent dans votre bibliothèque et quittent cette étagère
}, { $system ->
    [mac] sur chaque Mac
   *[other] sur chaque ordinateur
}. Cette action est irréversible.
smart-delete-confirm = Supprimer l’étagère
smart-not-saved = L’étagère n’a pas été enregistrée. { $reason }
smart-not-deleted = L’étagère n’a pas été supprimée. { $reason }
