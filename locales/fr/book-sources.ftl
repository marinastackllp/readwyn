book-sources-back = Retour à la bibliothèque
book-sources-about = Des livres classiques dans des éditions réalisées par Readwyn. { $free }
book-sources-free = Les livres sont gratuits.
book-sources-count = { $count ->
    [one] { $shown } livre · { $size }
    [many] { $shown } livres · { $size }
   *[other] { $shown } livres · { $size }
}
book-sources-count-owned = { $line } · { $owned } dans « { $library } »
book-sources-count-genre = { $count ->
    [one] { $shown } livre sur { $all } · { $size }
    [many] { $shown } des { $all } livres · { $size }
   *[other] { $shown } des { $all } livres · { $size }
}
book-sources-genre = Genre : { $genre }
book-sources-genre-all = Tous
book-sources-genre-menu-spoken = Genre
book-sources-download-all = Tout télécharger…
book-sources-download-genre = { $count ->
    [one] Télécharger { $shown } livre…
    [many] Télécharger { $shown } livres…
   *[other] Télécharger { $shown } livres…
}

book-sources-sentence = { $title }.
book-sources-genre-spoken = { $count ->
    [one] { $shown } livre sur { $all }
    [many] { $shown } des { $all } livres
   *[other] { $shown } des { $all } livres
}
book-sources-books-spoken = { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
book-sources-loading = Chargement…
book-sources-cancelled = Téléchargement annulé

book-sources-download = Télécharger
book-sources-read = Lire
book-sources-try-again = Réessayer
book-sources-skip = Ne pas télécharger
book-sources-stop = Arrêter
book-sources-continue = Continuer
book-sources-open = Ouvrir
book-sources-select = Sélectionner
book-sources-deselect = Désélectionner
book-sources-not-downloaded = Non téléchargé
book-sources-in-library = Dans « { $library } »
book-sources-download-spoken = Télécharger « { $title } »
book-sources-download-size-spoken = Télécharger « { $title } », { $size }
book-sources-read-spoken = Lire « { $title } »
book-sources-try-again-spoken = Réessayer de télécharger « { $title } »
book-sources-skip-spoken = Ne pas télécharger « { $title } »
book-sources-stop-spoken = Arrêter le téléchargement
book-sources-continue-spoken = Continuer le téléchargement
book-sources-menu-spoken = Autres actions pour « { $title } »
book-sources-owned-state = dans « { $library } »
book-sources-waits-state = en attente
book-sources-downloading-state = en cours de téléchargement
book-sources-failed-state = non téléchargé

book-sources-selected = { $count ->
    [one] { $shown } livre sélectionné
    [many] { $shown } livres sélectionnés
   *[other] { $shown } livres sélectionnés
}
book-sources-selected-owned = { $count ->
    [one] { $selected }, dans « { $library } »
    [many] { $selected }, tous dans « { $library } »
   *[other] { $selected }, tous dans « { $library } »
}
book-sources-selected-nothing = { $selected }, plus rien à télécharger
book-sources-download-size = Télécharger · { $size }
book-sources-download-some = { $count ->
    [one] Télécharger { $shown } livre · { $size }
    [many] Télécharger { $shown } livres · { $size }
   *[other] Télécharger { $shown } livres · { $size }
}

book-sources-ask-title = { $count ->
    [one] Télécharger { $shown } livre ?
    [many] Télécharger { $shown } livres ?
   *[other] Télécharger { $shown } livres ?
}
book-sources-ask-size = { $count ->
    [one] Le téléchargement fait { $size }. Le livre est ajouté à « { $library } » dès son arrivée.
    [many] Le téléchargement fait { $size }. Chaque livre est ajouté à « { $library } » dès son arrivée.
   *[other] Le téléchargement fait { $size }. Chaque livre est ajouté à « { $library } » dès son arrivée.
}
book-sources-ask-owned = { $count ->
    [one] Le livre que vous avez déjà reste tel quel.
    [many] Les { $shown } livres que vous avez déjà restent tels quels.
   *[other] Les { $shown } livres que vous avez déjà restent tels quels.
}
book-sources-ask-download = { $count ->
    [one] Télécharger { $shown } livre
    [many] Télécharger { $shown } livres
   *[other] Télécharger { $shown } livres
}
book-sources-ask-cancel = Annuler

book-sources-empty = Aucun livre pour l’instant
book-sources-empty-line = Les premiers livres arriveront bientôt.
book-sources-offline = Aucune connexion
book-sources-offline-line = Voici la liste du { $date }. Pour télécharger un livre, connectez-vous à Internet.
book-sources-offline-line-no-date = Voici la dernière liste reçue. Pour télécharger un livre, connectez-vous à Internet.
book-sources-old-list = Impossible de charger la nouvelle liste
book-sources-old-list-line = Voici la liste du { $date }. Réessayez plus tard.
book-sources-old-list-line-no-date = Voici la dernière liste reçue. Réessayez plus tard.
book-sources-no-list = Impossible de charger les livres
book-sources-no-list-offline = Vérifiez la connexion à Internet.
book-sources-no-list-line = Le serveur n’a pas fourni la liste. Réessayez plus tard.
book-sources-list-try-again = Réessayer

book-sources-translators = Traduit par { $names }
book-sources-words = { $count ->
    [one] { $shown } mot
    [many] { $shown } mots
   *[other] { $shown } mots
}
book-sources-year-bc = { $year } av. J.-C.
book-sources-genres = Genres
book-sources-more = Plus
book-sources-less = Moins

book-sources-running = { $count ->
    [one] Téléchargement du livre { $place } sur { $shown }
    [many] Téléchargement du livre { $place } sur { $shown }
   *[other] Téléchargement du livre { $place } sur { $shown }
}
book-sources-running-to = { $count ->
    [one] Téléchargement du livre { $place } sur { $shown } vers « { $library } »
    [many] Téléchargement du livre { $place } sur { $shown } vers « { $library } »
   *[other] Téléchargement du livre { $place } sur { $shown } vers « { $library } »
}
book-sources-running-one = Téléchargement de « { $title } »
book-sources-running-now = · en cours : { $title }
book-sources-bytes = { $done } sur { $size }
book-sources-line-left = { $line } · { $left }
book-sources-left-minutes = { $minutes ->
    [one] environ { $minutes } min restante
    [many] environ { $minutes } min restantes
   *[other] environ { $minutes } min restantes
}
book-sources-left-hours = { $hours ->
    [one] environ { $hours } h restante
    [many] environ { $hours } h restantes
   *[other] environ { $hours } h restantes
}
book-sources-left-alone-minutes = { $minutes ->
    [one] Environ { $minutes } min restante
    [many] Environ { $minutes } min restantes
   *[other] Environ { $minutes } min restantes
}
book-sources-left-alone-hours = { $hours ->
    [one] Environ { $hours } h restante
    [many] Environ { $hours } h restantes
   *[other] Environ { $hours } h restantes
}
book-sources-bytes-failed = { $count ->
    [one] { $shown } non téléchargé · { $line }
    [many] { $shown } non téléchargés · { $line }
   *[other] { $shown } non téléchargés · { $line }
}

book-sources-stopped = Le téléchargement s’est arrêté
book-sources-stopped-disk-full = Le téléchargement s’est arrêté : le disque est plein.
book-sources-stopped-disk-error = Le téléchargement s’est arrêté : Readwyn ne peut pas écrire sur le disque.
book-sources-stopped-library = Le téléchargement s’est arrêté : impossible de joindre { $computer }.
book-sources-stopped-library-here = Le téléchargement s’est arrêté : impossible d’ouvrir « { $library } ».
book-sources-stopped-network = Le téléchargement s’est arrêté : la connexion a été perdue.
book-sources-stopped-library-full = Le téléchargement s’est arrêté : il ne reste presque plus d’espace sur { $computer }.
book-sources-stopped-access = Le téléchargement s’est arrêté : il vous faut l’accès Admin à { $computer } pour ajouter des livres.
book-sources-stopped-gone = Le téléchargement s’est arrêté : « { $library } » n’existe plus.
book-sources-reason-disk-full = Le disque est plein.
book-sources-reason-disk-error = Readwyn ne peut pas écrire sur le disque.
book-sources-reason-library = Impossible de joindre { $computer }.
book-sources-reason-library-here = Impossible d’ouvrir « { $library } ».
book-sources-reason-network = La connexion a été perdue.
book-sources-reason-library-full = Il ne reste presque plus d’espace sur { $computer }.
book-sources-reason-access = Il vous faut l’accès Admin à { $computer } pour ajouter des livres.
book-sources-reason-gone = « { $library } » n’existe plus.
book-sources-step-space = Libérez de l’espace sur le disque.
book-sources-step-space-there = Libérez-y de l’espace.
book-sources-arrived = { $count ->
    [one] « { $library } » contient { $added } livre sur { $shown }.
    [many] « { $library } » contient { $added } des { $shown } livres.
   *[other] « { $library } » contient { $added } des { $shown } livres.
}
book-sources-arrived-somewhere = { $count ->
    [one] Livre téléchargé : { $added } sur { $shown }.
    [many] Livres téléchargés : { $added } sur { $shown }.
   *[other] Livres téléchargés : { $added } sur { $shown }.
}
book-sources-arrived-one = « { $title } » n’est pas encore dans « { $library } ».
book-sources-wait = { $count ->
    [one] { $shown } livre en attente.
    [many] { $shown } livres en attente.
   *[other] { $shown } livres en attente.
}
book-sources-wait-for = { $count ->
    [one] { $shown } livre en attente pour « { $library } ».
    [many] { $shown } livres en attente pour « { $library } ».
   *[other] { $shown } livres en attente pour « { $library } ».
}
book-sources-lost = { $count ->
    [one] { $shown } livre n’a pas été téléchargé.
    [many] { $shown } livres n’ont pas été téléchargés.
   *[other] { $shown } livres n’ont pas été téléchargés.
}
book-sources-cancel = Annuler le téléchargement

book-sources-failed = { $count ->
    [one] Livre non téléchargé : { $failed } sur { $shown }
    [many] Livres non téléchargés : { $failed } sur { $shown }
   *[other] Livres non téléchargés : { $failed } sur { $shown }
}
book-sources-failed-all = { $count ->
    [one] Le livre n’a pas été téléchargé
    [many] Aucun des { $shown } livres n’a été téléchargé
   *[other] Aucun des { $shown } livres n’a été téléchargé
}
book-sources-failed-one = « { $title } » n’a pas été téléchargé
book-sources-fault-damaged = « { $title } » : le fichier est arrivé endommagé.
book-sources-fault-missing = « { $title } » : le serveur n’a pas le fichier.
book-sources-fault-refused = « { $title } » : « { $library } » n’a pas accepté le fichier.
book-sources-fault-gone = « { $title } » : « { $library } » n’existe plus.
book-sources-fault-access = « { $title } » : il vous faut l’accès Admin à { $computer } pour ajouter des livres.
book-sources-fault-alone-damaged = Le fichier est arrivé endommagé.
book-sources-fault-alone-missing = Le serveur n’a pas le fichier.
book-sources-fault-alone-refused = « { $library } » n’a pas accepté le fichier.
book-sources-fault-alone-gone = « { $library } » n’existe plus.
book-sources-fault-alone-access = Il vous faut l’accès Admin à { $computer } pour ajouter des livres.
book-sources-others = { $count ->
    [one] L’autre livre est dans « { $library } ».
    [many] Les { $shown } autres livres sont dans « { $library } ».
   *[other] Les { $shown } autres livres sont dans « { $library } ».
}
book-sources-others-somewhere = { $count ->
    [one] L’autre livre a été téléchargé.
    [many] Les { $shown } autres livres ont été téléchargés.
   *[other] Les { $shown } autres livres ont été téléchargés.
}
book-sources-try-again-many-spoken = { $count ->
    [one] Réessayer de télécharger { $shown } livre
    [many] Réessayer de télécharger { $shown } livres
   *[other] Réessayer de télécharger { $shown } livres
}

book-sources-card = Téléchargement de livres
book-sources-card-one = Téléchargement d’un livre
book-sources-card-place = { $place } sur { $count }
book-sources-card-place-to = { $place } sur { $count } vers « { $library } »
book-sources-card-opens = Ouvre { $source }.
book-sources-show = Afficher
book-sources-show-spoken = Afficher le téléchargement dans { $source }
book-sources-rail-spoken = Le téléchargement s’est arrêté

book-sources-added = { $count ->
    [one] { $shown } livre ajouté à « { $library } ».
    [many] { $shown } livres ajoutés à « { $library } ».
   *[other] { $shown } livres ajoutés à « { $library } ».
}
book-sources-added-failed = { $count ->
    [one] { $shown } livre n’a pas été téléchargé.
    [many] { $shown } livres n’ont pas été téléchargés.
   *[other] { $shown } livres n’ont pas été téléchargés.
}
book-sources-added-none = { $count ->
    [one] Le livre n’a pas été téléchargé.
    [many] Aucun des { $shown } livres n’a été téléchargé.
   *[other] Aucun des { $shown } livres n’a été téléchargé.
}
book-sources-added-one-failed = « { $title } » n’a pas été téléchargé.

book-sources-waits-for = { $count ->
    [one] En attente derrière { $shown } autre livre
    [many] En attente derrière { $shown } autres livres
   *[other] En attente derrière { $shown } autres livres
}
book-sources-not-loaded = Impossible de charger la page. { $reason }
book-sources-queue-not-changed = Les téléchargements n’ont pas été modifiés. { $reason }
book-sources-queue-not-loaded = { -brand-name } n’a pas pu vérifier les téléchargements. { $reason }
