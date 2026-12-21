## Smart shelves: crates/ryn-ui/src/smart/, crates/ryn-view/src/smart/, the words of the
## rules of crates/ryn-api/src/smart.rs, and the boards LibrarySmartShelf*.dc.html of
## design/quire/.

### The fields and the conditions of a rule (crates/ryn-api/src/smart.rs).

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
# The conditions follow the field: "Rating is over 3".
smart-condition-is = est
smart-condition-is-not = n’est pas
smart-condition-contains = contient
smart-condition-is-under = est inférieur à
smart-condition-is-over = est supérieur à
smart-condition-in-last-days = au cours des derniers
smart-condition-not-in-last-days = pas au cours des derniers
smart-condition-not-rated = n’est pas évalué
smart-condition-never = jamais

### The sheet of a smart shelf (crates/ryn-view/src/smart/, crates/ryn-ui/src/smart/).

smart-title-new = Nouvelle étagère intelligente
smart-title-edit = Modifier l’étagère intelligente
# The line under the title.
smart-sheet-line = Les livres rejoignent et quittent cette étagère d’eux-mêmes.
# The title of the sheet of a shelf by hand, which the pencil of the shelf in the Filter
# menu opens (LibraryShelfEdit.dc.html). The sheet has only the name.
smart-title-shelf = Modifier l’étagère
# The line under the title of the sheet of a shelf by hand: the user put each book on it.
smart-sheet-line-hand = Vous avez placé vous-même les livres sur cette étagère.
smart-name = Nom
smart-name-placeholder = Nommer cette étagère
smart-name-taken = Une étagère porte déjà ce nom. Choisissez un autre nom.
# The match line: "Books that match [all] of these rules". The menu of all and any is
# between the two texts.
smart-matching-before = Livres qui correspondent à
smart-matching-after = ces règles
# The match line for a screen reader, in the name of its choice: "Books that match all of
# these rules". The choice is "all" or "any".
smart-matching-spoken = Livres qui correspondent à { $matching } ces règles
# The parts of a rule for a screen reader: "Rule 1, field: Status", "Rule 1, condition:
# is", "Rule 1, value: Choose a status". The value is the chosen value or the placeholder.
smart-rule-field-spoken = Règle { $number }, champ : { $value }
smart-rule-condition-spoken = Règle { $number }, condition : { $value }
smart-rule-value-spoken = Règle { $number }, valeur : { $value }
# What a choice of a rule does, for a screen reader: it read as a plain push button with no
# hint of its other values.
smart-choice-description = Ouvre un menu de choix
# The field of a value that the reader types, for a screen reader: "Rule 2, value".
smart-rule-value-field-spoken = Règle { $number }, valeur
# The button that removes a rule, for a screen reader: "Remove rule 2".
smart-remove-rule-spoken = Retirer la règle { $number }
smart-add-rule = Ajouter une règle
# A rule that this version cannot read.
smart-rule-unknown = Une version plus récente de { -brand-name } a créé cette règle. Elle ne correspond à aucun livre ici.
# The menu of the values of a rule without a value.
smart-value-none = Rien pour l’instant
# The status "none" in the values of a Status rule.
smart-no-status = Aucun statut
# The placeholders of the value of a rule.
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
# A value of the menu of the Rating rule, for whole stars: "1 star", "3 stars". "stars" and
# "count" are the number of stars.
smart-rating-stars = { $count ->
    [one] { $stars } étoile
    [many] { $stars } étoiles
   *[other] { $stars } étoiles
}
# A value of the menu of the Rating rule with a half star: "½ star", "1½ stars", "3½ stars".
# "stars" is the number with "½". "whole" is the number of whole stars (0 for "½"), for the
# plural: French writes "1½ étoile", Polish "4½ gwiazdki".
smart-rating-stars-half = { $whole ->
    [one] { $stars } étoile
    [many] { $stars } étoiles
   *[other] { $stars } étoiles
}
smart-save = Enregistrer
smart-create = Créer l’étagère
smart-cancel = Annuler
smart-delete = Supprimer l’étagère…

### The panel of the books that match.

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
# The line under "23 books match": a Status rule of this shelf leaves out the books with
# the status Read, so a book that the reader finishes reading leaves this shelf. "Finish
# one" means "finish reading one of these books".
smart-panel-finishing-leaves = Un livre terminé quitte cette étagère.
# Why no book matches.
smart-no-match = Un livre rejoint cette étagère dès qu’il correspond.
smart-no-match-unknown = { $system ->
    [mac] Cette étagère exige toutes les règles, et ce Mac ne peut pas lire l’une d’elles. Mettez à jour { -brand-name }, ou modifiez la règle.
   *[other] Cette étagère exige toutes les règles, et cet ordinateur ne peut pas lire l’une d’elles. Mettez à jour { -brand-name }, ou modifiez la règle.
}

### The alert of "Delete shelf…".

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
# The alert of "Delete shelf…" of a shelf by hand (LibraryShelfDelete.dc.html): every book
# goes off the shelf, and the shelf goes with the last one. $count is the number of books
# on the shelf, and $shown is that number as the app shows it ("1,200").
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
