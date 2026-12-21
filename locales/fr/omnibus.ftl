## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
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

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = Fusionner en un seul livre…
omnibus-merge-line = Un nouveau livre à partir des { $books }
omnibus-merge-needs-epub = Chaque livre doit avoir un EPUB
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = Sélectionnez au moins deux livres
# The status while the app reads the books.
omnibus-reading-books = Lecture des livres
omnibus-merge-title = Fusionner en un seul livre
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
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
# The placeholder of the series.
omnibus-series-none = Aucune
omnibus-number = Numéro dans la série
omnibus-change-cover = Changer la couverture
omnibus-no-cover = Aucune couverture
omnibus-cover-of = La couverture de « { $title } »
omnibus-cover-pages = Commencer chaque livre par sa couverture
omnibus-cover-pages-line = Chaque livre s’ouvre sur sa propre page de couverture.
omnibus-remove-books = Retirer les livres fusionnés
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = Activé : les { $count } livres quittent la bibliothèque, avec leurs surlignages, leur progression et leurs lectures.
omnibus-remove-books-off = Désactivé : les { $count } livres restent, avec leurs surlignages, leur progression et leurs lectures.
omnibus-summary = Le nouveau livre reçoit un seul EPUB, avec une entrée de la table des matières pour chaque livre.
omnibus-summary-pages = Le nouveau livre reçoit un seul EPUB, avec une entrée de la table des matières pour chaque livre. Environ { $pages }.
# The button: "Merge 3 books".
omnibus-merge = Fusionner { $books }
omnibus-title-needed = Donnez un titre au nouveau livre.
omnibus-number-invalid = Le numéro dans la série n’est pas un nombre. Saisissez un nombre, par exemple 2 ou 2.5.
# The status while the app merges.
omnibus-merging = Fusion des livres
omnibus-merged = { $books } fusionnés en « { $title } ».

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = Lecture de la table des matières
omnibus-no-entry-to-split = Ce livre n’a aucune entrée de la table des matières où le diviser.
omnibus-split-title = Diviser en livres
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = Cochez chaque entrée qui commence un nouveau livre. Un livre va jusqu’à l’entrée cochée suivante. Chaque nouveau livre reçoit les auteurs de ce livre, et aucune couverture.
# The placeholder of the title of a new book.
omnibus-part-title = Titre du nouveau livre
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = Livre { $number } · ~{ $pages }
omnibus-before-entry = L’entrée « { $entry } » précède la première entrée cochée : elle ne figure dans aucun nouveau livre.
omnibus-before-text = Le texte qui précède la première entrée cochée ne figure dans aucun nouveau livre.
omnibus-before-entries = Les entrées qui précèdent la première entrée cochée ne figurent dans aucun nouveau livre.
omnibus-remove-source = Retirer le livre source
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = Activé : « { $title } » quitte la bibliothèque, avec ses surlignages, sa progression et ses lectures.
omnibus-remove-source-off = Désactivé : « { $title } » reste, avec ses surlignages, sa progression et ses lectures.
omnibus-new-books = { $count ->
    [one] { $shown } nouveau livre.
    [many] { $shown } nouveaux livres.
   *[other] { $shown } nouveaux livres.
}
omnibus-note-source-goes = Le livre source quitte la bibliothèque.
omnibus-note-source-stays = Le livre source ne change pas.
# The button: "Split into 3 books".
omnibus-split = Diviser en { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = Cochez une entrée pour commencer un nouveau livre.
omnibus-part-title-needed = Donnez un titre au livre de l’entrée « { $entry } ».
# The status while the app splits.
omnibus-splitting = Division du livre
omnibus-made = Division de « { $title } » terminée : { $books }.
