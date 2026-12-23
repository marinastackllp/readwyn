## The selection of many books and the sheet that edits their details:
## crates/ryn-view/src/many/, crates/ryn-ui/src/many/, and the boards LibrarySelect*.dc.html
## and EditDetailsMany*.dc.html of design/quire/. "shown" is a count with a group
## separator.

# A count of books, in the other texts.
many-books = { $count ->
    [one] { $count } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}

### The selection bar.

many-selected = { $books } sélectionnés
# The name of the selection bar for a screen reader: "Actions for the 2 books selected".
many-bar-spoken = Actions pour la sélection : { $books }
# The hint of the selection bar after "Merge with other books…" of the "…" menu of a book,
# while that book is the only selected book. "…" is the button "More actions" of the bar, and
# "Merge into one book…" is its item (omnibus-merge-menu).
many-merge-hint = { $system ->
    [mac] ⌘-clic sur d’autres livres, puis … › Fusionner en un seul livre…
   *[other] Ctrl+clic sur d’autres livres, puis … › Fusionner en un seul livre…
}
many-bar-edit = Modifier les informations…
many-bar-shelf = Ajouter à une étagère
many-bar-status = Statut
many-bar-remove = Retirer…
# The button that ends the selection: no book stays selected. It removes no book.
many-bar-clear = Désélectionner
# The key cap after "Clear".
many-key-esc = Échap
# What a screen reader hears after Escape or "Clear" dropped the selection.
many-selection-cleared = Sélection effacée
many-status-heading = Statut de { $books }
# What a screen reader hears after "Status" of the selection bar set the status of the
# selected books: "Status of 2 books set to Next up". "status" is the name of a reading
# status, or "No status".
many-status-set = Statut de { $books } défini sur « { $status } »
many-no-status = Aucun statut
many-no-status-line = Les livres quittent tous les onglets de statut. La progression reste.
# The second line of Reading in the menu Status, if a selected book is read to its end (100 %):
# Reading starts a new read of that book, and its progress goes to 0 %. A read is one reading
# of a book (a noun).
many-reread-line = Les livres à 100 % commencent une nouvelle lecture à 0 %
many-shelves-heading = Ajouter { $books } à une étagère
# The books of the selection on a shelf: "2 of the 5 books".
many-shelf-share = { $on } sur les { $count } livres
many-shelf-add = Ajouter
# What a screen reader hears after the name of the first shelf of the menu "Add to shelf",
# on which the menu opens: what comes after the shelves. "New shelf" is the hint of the
# field (window-shelf-name-placeholder), and "Add" is many-shelf-add. It names the key that
# reaches the field.
many-shelves-after = Après les étagères : Nouvelle étagère, un champ pour le nom d’une nouvelle étagère, puis Ajouter. Flèche bas après la dernière étagère mène au champ.
# The same, when some of the selected books are on the first shelf: "2 of the 5 books.
# After the shelves: …". The first sentence is many-shelf-share.
many-shelf-first-share = { $on } sur les { $count } livres. Après les étagères : Nouvelle étagère, un champ pour le nom d’une nouvelle étagère, puis Ajouter. Flèche bas après la dernière étagère mène au champ.
# After a new shelf took the selected books: "Added 2 books to Saga".
many-shelf-added = Livres ajoutés à l’étagère « { $shelf } » : { $books }
many-cancel = Annuler

### The alert of "Remove…".

many-remove-title = Retirer { $books } de « { $library } » ?
# A library without a name. It takes the place of the name of the library in
# many-remove-title, after "from": "Remove 3 books from the library?".
many-the-library = la bibliothèque
# A title of a book in the text of the alert.
many-quoted-title = « { $title } »
# The first three books and the others: "“A”, “B”, “C” and 2 other books".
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
# The kind is the kind of the device: "Kobo".
many-remove-copies-stay = Les copies sur votre { $kind } restent.
# The toast after "Remove…" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
many-remove-cant-undo = Après le retrait, la notification propose Annuler pendant quelques secondes. Ensuite, vous ne pourrez plus restaurer ces livres. Leurs données quittent le disque quand vous libérez l’espace de la bibliothèque.
many-remove-button = Retirer { $books }
# The held toast after "Remove…", with Undo and Dismiss.
many-removed = { $count ->
    [one] { $count } livre retiré
    [many] { $shown } livres retirés
   *[other] { $shown } livres retirés
}.

### The sheet "Edit details of many books".

many-title = Modifier les informations de { $books }
# The books after the first covers: "and 7 more".
many-more = et { $count } de plus
# The authors in the heading: "Ann, Bo and 3 other authors".
many-authors-others = { $first }, { $second } et { $others ->
    [one] { $others } autre auteur
    [many] { $others } autres auteurs
   *[other] { $others } autres auteurs
}
# The status while the app reads the details.
many-reading = Lecture des informations
many-authors = Auteurs
many-genres = Genres
many-tags = Étiquettes
many-series = Série
many-number = Numéro dans la série
# The check box under "Number in series". A verb: give the books numbers in the order of
# the library, from the number in the field after it.
many-number-in-order = Numéroter dans l’ordre
# The word between the check box "Number in order" and the field of the first number:
# "Number in order from [1]".
many-number-from = à partir de
many-publisher = Éditeur
many-published = Date de publication
many-language = Langue
many-section = Section dans la bibliothèque 3D
# The modes of a list field.
many-mode-replace = Remplacer par
many-mode-add = Ajouter
many-mode-remove = Retirer
# The placeholders of the fields.
many-mixed = Valeurs multiples
many-add-author = Ajouter un auteur
many-add-genre = Ajouter un genre
many-add-tag = Ajouter une étiquette
many-not-set = Non défini
many-automatic = Automatique
# The second line of Automatic in the section menu.
many-automatic-line = D’après les genres et les étiquettes
# The line under a changed field: "Was Mixed values · Undo".
many-was = Avant
many-undo = Restaurer
# The note of a list field in the mode Add. "field" is authors, genres, or tags.
many-was-add = { $field ->
    [authors] Chaque livre conserve ses autres auteurs.
    [genres] Chaque livre conserve ses autres genres.
   *[tags] Chaque livre conserve ses autres étiquettes.
}
many-was-remove = Chaque livre qui a cette valeur la perd.
# The note of "Number in order": "1 to 5, in the order of the library: Title".
many-was-number = { $from } à { $last }, dans l’ordre de la bibliothèque : { $order }
many-changes = { $count ->
    [0] Aucune modification.
    [one] { $count } modification.
    [many] { $count } modifications.
   *[other] { $count } modifications.
}
# The kind is the kind of the device: "Kobo".
many-on-device = { $count ->
    [one] { $count } de ces livres est sur votre { $kind }. Il conserve les anciennes informations jusqu’à ce que vous le renvoyiez.
    [many] { $count } de ces livres sont sur votre { $kind }. Ils conservent les anciennes informations jusqu’à ce que vous les renvoyiez.
   *[other] { $count } de ces livres sont sur votre { $kind }. Ils conservent les anciennes informations jusqu’à ce que vous les renvoyiez.
}
many-save = Enregistrer { $books }
# The status while the app saves.
many-saving = Enregistrement des informations
many-nothing-changed = Rien n’a changé.
many-saved = { $count ->
    [one] { $count } livre enregistré
    [many] { $shown } livres enregistrés
   *[other] { $shown } livres enregistrés
}.

### The alert of Cancel with changes.

many-discard-title = { $count ->
    [one] Abandonner { $count } modification ?
    [many] Abandonner { $count } modifications ?
   *[other] Abandonner { $count } modifications ?
}
# The fields in the text of the alert.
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
# The text of the alert. The app writes its first letter as a capital. "number" is one
# for one field with a name in the singular, else other.
many-discard-text = { $fields } { $number ->
    [one] reprend sa valeur précédente.
    [many] reprennent leur valeur précédente.
   *[other] reprennent leur valeur précédente.
}
many-keep-editing = Continuer à modifier
many-discard = Abandonner les modifications

### The sheet "Edit details of many books" for a screen reader.

# The name of an empty field of books with different values: "Series, mixed values". The
# label is a text of the labels above, or a text of many-add-*.
many-field-mixed-spoken = { $label }, valeurs multiples
# The name of the field after "Number in order": the number of the first book.
many-from-spoken = Premier numéro (1 si vous le laissez vide)
# The name of an Undo. "field" is a text of the labels above: "Undo the change of Series".
many-undo-spoken = Restaurer la valeur précédente : { $field }
# The books of the sheet in its description: "Middlemarch, Walden and 7 more". "all" is
# the titles before, "title" the next title, and "more" a text of many-more.
many-titles-and = { $all }, { $title }
many-titles-more = { $all } { $more }
