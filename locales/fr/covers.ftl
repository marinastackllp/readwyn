covers-button = Rechercher de meilleures couvertures…
covers-search-error = La recherche de couvertures s’est arrêtée avant la fin. Relancez-la.
covers-starting = Démarrage de la recherche de couvertures
covers-replacing = Remplacement des couvertures

covers-now-none = aucune{ "\u00A0" }couverture
covers-now = , actuellement{ "\u00A0" }{ $size }
covers-smaller = Plus petite que la couverture actuelle.

covers-running-headline = Recherche de meilleures couvertures · { $done } sur { $total ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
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
covers-none = { $count ->
    [one] Aucune meilleure couverture pour ce livre.
    [many] Aucune meilleure couverture pour ces { $shown } livres.
   *[other] Aucune meilleure couverture pour ces { $shown } livres.
}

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
covers-reason-chosen = Vous avez choisi cette couverture. Changez-la dans « Modifier les informations ».
covers-reason-no-taller = Aucune source n’a de couverture plus haute.
covers-reason-not-found = Aucune source ne connaît ce livre.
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
covers-gone = { $count ->
    [one] { $shown } couverture n’a pas pu être enregistrée. Récupérez-la à nouveau.
    [many] { $shown } couvertures n’ont pas pu être enregistrées. Récupérez-les à nouveau.
   *[other] { $shown } couvertures n’ont pas pu être enregistrées. Récupérez-les à nouveau.
}
covers-not-replaced = Les couvertures n’ont pas été remplacées. { $reason }
covers-not-loaded = Impossible de charger les couvertures. { $reason }
covers-search-stopped = La recherche de couvertures s’est arrêtée. { $reason }
