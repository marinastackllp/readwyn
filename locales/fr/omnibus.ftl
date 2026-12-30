omnibus-books = { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
omnibus-pages = { $count ->
    [one] { $shown } page
    [many] { $shown } pages
   *[other] { $shown } pages
}
omnibus-more-actions = Autres actions
omnibus-cancel = Annuler

omnibus-merge-menu = Fusionner en un seul livre…
omnibus-merge-line = Un nouveau livre à partir des { $books }
omnibus-merge-needs-epub = Chaque livre doit avoir un EPUB
omnibus-merge-needs-two = Sélectionnez au moins deux livres
omnibus-reading-books = Lecture des livres
omnibus-merge-title = Fusionner en un seul livre
omnibus-heading-many-authors = { $books } · { $first }, { $second } et { $others ->
    [one] { $others } autre auteur
    [many] { $others } autres auteurs
   *[other] { $others } autres auteurs
}
omnibus-books-in-order = Livres, dans l’ordre
omnibus-move-up = Déplacer vers le haut
omnibus-move-down = Déplacer vers le bas
omnibus-title = Titre
omnibus-authors = Auteurs
omnibus-add-author = Ajouter un auteur
omnibus-series = Série
omnibus-series-none = Aucune
omnibus-number = Numéro dans la série
omnibus-change-cover = Changer la couverture
omnibus-no-cover = Aucune couverture
omnibus-cover-of = La couverture de « { $title } »
omnibus-cover-pages = Commencer chaque livre par sa couverture
omnibus-cover-pages-line = Chaque livre s’ouvre sur sa propre page de couverture.
omnibus-remove-books = Retirer les livres fusionnés
omnibus-remove-books-on = Activé : les { $count } livres quittent la bibliothèque, avec leurs surlignages, leur progression et leurs lectures.
omnibus-remove-books-off = Désactivé : les { $count } livres restent, avec leurs surlignages, leur progression et leurs lectures.
omnibus-summary = Le nouveau livre reçoit un seul EPUB, avec une entrée de la table des matières pour chaque livre.
omnibus-summary-pages = Le nouveau livre reçoit un seul EPUB, avec une entrée de la table des matières pour chaque livre. Environ { $pages }.
omnibus-merge = Fusionner { $books }
omnibus-title-needed = Donnez un titre au nouveau livre.
omnibus-number-invalid = Le numéro dans la série n’est pas un nombre. Saisissez un nombre, par exemple 2 ou 2.5.
omnibus-merging = Fusion des livres
omnibus-merged = { $books } fusionnés en « { $title } ».

omnibus-reading-contents = Lecture de la table des matières
omnibus-no-entry-to-split = Ce livre n’a aucune entrée de la table des matières où le diviser.
omnibus-split-title = Diviser en livres
omnibus-split-help = Cochez chaque entrée qui commence un nouveau livre. Un livre va jusqu’à l’entrée cochée suivante. Chaque nouveau livre reçoit les auteurs de ce livre, et aucune couverture.
omnibus-part-title = Titre du nouveau livre
omnibus-part-checked-spoken = Entrée cochée. Tab mène au titre du nouveau livre.
omnibus-split-count = Livre { $number } · ~{ $pages }
omnibus-before-entry = L’entrée « { $entry } » précède la première entrée cochée : elle ne figure dans aucun nouveau livre.
omnibus-before-text = Le texte qui précède la première entrée cochée ne figure dans aucun nouveau livre.
omnibus-before-entries = Les entrées qui précèdent la première entrée cochée ne figurent dans aucun nouveau livre.
omnibus-remove-source = Retirer le livre source
omnibus-remove-source-on = Activé : « { $title } » quitte la bibliothèque, avec ses surlignages, sa progression et ses lectures.
omnibus-remove-source-off = Désactivé : « { $title } » reste, avec ses surlignages, sa progression et ses lectures.
omnibus-new-books = { $count ->
    [one] { $shown } nouveau livre.
    [many] { $shown } nouveaux livres.
   *[other] { $shown } nouveaux livres.
}
omnibus-note-source-goes = Le livre source quitte la bibliothèque.
omnibus-note-source-stays = Le livre source ne change pas.
omnibus-split = Diviser en { $books }
omnibus-check-an-entry = Cochez une entrée pour commencer un nouveau livre.
omnibus-part-title-needed = Donnez un titre au livre de l’entrée « { $entry } ».
omnibus-splitting = Division du livre
omnibus-made = Division de « { $title } » terminée : { $books }.
omnibus-contents-not-loaded = Impossible de charger la table des matières du livre. { $reason }
omnibus-not-merged = Les livres n’ont pas été fusionnés. { $reason }
omnibus-not-split = Le livre n’a pas été divisé. { $reason }
