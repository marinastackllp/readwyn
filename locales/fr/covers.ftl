## Find better covers: crates/ryn-view/src/covers/, crates/ryn-ui/src/covers/, and the
## boards CoversFindBetterRunning.dc.html, CoversFindBetterDone.dc.html,
## CoversFindBetter.dc.html, CoversFetch.dc.html, and CoversFetchSmaller.dc.html of
## design/quire/. "shown" is a count with a group separator: "1,204".

# The button of the selection bar and of the check Small cover.
covers-button = Rechercher de meilleures couvertures…
covers-search-error = La recherche de couvertures s’est arrêtée avant la fin. Relancez-la.
# The status while the app starts the search.
covers-starting = Démarrage de la recherche de couvertures
# The status while the app replaces the covers.
covers-replacing = Remplacement des couvertures

### The sizes of a fetched cover: "640 × 1000, now 320 × 500".

# The current cover, if the book has none.
covers-now-none = aucune{ "\u00A0" }couverture
# After the size of the fetched cover. "size" is a size or covers-now-none.
covers-now = , actuellement{ "\u00A0" }{ $size }
covers-smaller = Plus petite que la couverture actuelle.

### The notice of a run.

covers-running-headline = Recherche de meilleures couvertures · { $done } sur { $total ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
# The book that the run looks up now.
covers-running-now = · en cours : { $title }
covers-running-note = Open Library n’accepte qu’une demande par seconde : l’opération prend donc du temps. Aucune couverture ne change tant que vous ne les vérifiez pas.
covers-stop = Arrêter
covers-found-headline = { $covers ->
    [one] { $covers_shown } meilleure couverture trouvée
    [many] { $covers_shown } meilleures couvertures trouvées
   *[other] { $covers_shown } meilleures couvertures trouvées
} pour { $books ->
    [one] { $books_shown } livre
    [many] { $books_shown } livres
   *[other] { $books_shown } livres
}
covers-review = Vérifier les couvertures
# The sentences of the books whose cover stays, one after the other.
covers-kept-chosen = { $count ->
    [one] { $shown } couverture que vous avez choisie reste.
    [many] { $shown } couvertures que vous avez choisies restent.
   *[other] { $shown } couvertures que vous avez choisies restent.
}
covers-kept-no-taller = { $count ->
    [one] { $shown } livre n’a pas de couverture plus haute.
    [many] { $shown } livres n’ont pas de couverture plus haute.
   *[other] { $shown } livres n’ont pas de couverture plus haute.
}
covers-kept-not-found = Aucune source ne connaît { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}.
covers-kept-failed = Les sources n’ont pas répondu pour { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}.
covers-until-review = Aucune couverture ne change tant que vous ne les vérifiez pas.
# The toast of a run that found no better cover. covers-kept-chosen can follow it.
covers-none = { $count ->
    [one] Aucune meilleure couverture pour ce livre.
    [many] Aucune meilleure couverture pour ces { $shown } livres.
   *[other] Aucune meilleure couverture pour ces { $shown } livres.
}

### The review sheet.

covers-review-title = Vérifier les nouvelles couvertures
covers-review-subtitle = { $covers ->
    [one] { $covers_shown } meilleure couverture
    [many] { $covers_shown } meilleures couvertures
   *[other] { $covers_shown } meilleures couvertures
} pour { $books ->
    [one] { $books_shown } livre
    [many] { $books_shown } livres
   *[other] { $books_shown } livres
} · cochez ce qu’il faut remplacer. Aucune couverture ne change tant que vous ne remplacez pas.
# Why the cover of a book stays.
covers-reason-chosen = Vous avez choisi cette couverture. Changez-la dans « Modifier les informations ».
covers-reason-no-taller = Aucune source n’a de couverture plus haute.
covers-reason-not-found = Aucune source ne connaît ce livre.
# $reason is the message of the error of the source, for example core-source-unreachable.
covers-reason-failed = Les sources n’ont pas répondu. { $reason }
covers-ticked = { $ticked } sur { $count ->
    [one] { $shown } couverture cochée
    [many] { $shown } couvertures cochées
   *[other] { $shown } couvertures cochées
}
covers-replace = Remplacer les couvertures
covers-replace-count = Remplacer { $count ->
    [one] { $shown } couverture
    [many] { $shown } couvertures
   *[other] { $shown } couvertures
}
# The toast after "Replace". covers-changed-since can follow it.
covers-replaced = { $count ->
    [one] { $shown } couverture remplacée.
    [many] { $shown } couvertures remplacées.
   *[other] { $shown } couvertures remplacées.
}
covers-changed-since = { $count ->
    [one] { $shown } couverture a changé depuis la recherche et reste.
    [many] { $shown } couvertures ont changé depuis la recherche et restent.
   *[other] { $shown } couvertures ont changé depuis la recherche et restent.
}
