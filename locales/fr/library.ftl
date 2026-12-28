library-title = Bibliothèque
library-add-books = Ajouter des livres
library-add-books-more = Autres façons d’ajouter des livres
library-add-choose-files = Choisir des fichiers…
library-add-import-calibre = Importer depuis calibre…
library-add-import-goodreads = Importer depuis Goodreads…
library-browse-source = Parcourir { $source }
library-menu-open = Ouvrir
library-loading = Chargement…
library-enter-3d = Entrer dans la bibliothèque 3D
library-try-again = Réessayer
library-empty = Aucun livre ne correspond.
library-empty-on-device = Aucun livre de cette liste n’est sur l’appareil.

library-filter = Filtrer
library-filter-spoken = { $count ->
    [0] Filtrer
    [one] Filtrer, { $count } filtre actif
    [many] Filtrer, { $count } filtres actifs
   *[other] Filtrer, { $count } filtres actifs
}
library-filter-description = Étagères et étagères intelligentes, genres, étiquettes, auteurs, séries, langues et formats
library-sort-button = Tri : { $key }
library-sort-by = Trier par
library-sort-newest = Plus récents d’abord
library-sort-oldest = Plus anciens d’abord
library-sort-most-read = Plus avancés d’abord
library-sort-least-read = Moins avancés d’abord
library-sort-highest = Mieux évalués d’abord
library-sort-lowest = Moins bien évalués d’abord
library-sort-z-a = De Z à A
library-sort-a-z = De A à Z
library-sorted-default = Tri par date d’ajout, plus récents d’abord
library-group-series = Regrouper les séries
library-group-series-line = Une vignette par série
library-layout-grid = Grille
library-layout-list = Liste
library-status-tabs = Statut de lecture
library-tab-all = Tous
library-tab-reading = En cours
library-tab-next-up = À suivre
library-tab-to-read = À lire
library-tab-read = Lus
library-tab-did-not-finish = Abandonnés
library-status-tab-spoken = { $label }, { $books }
library-status-tab-spoken-filtered = { $label }, { $books } avec les filtres
library-offline-all = Tous
library-offline-only = Disponibles hors ligne
library-column-title = Titre
library-column-author = Auteur
library-column-status = Statut
library-column-progress = Progression
library-column-rating = Évaluation
library-column-last-read = Dernière lecture
library-column-added = Ajouté
library-column-sorted = tri : { $order }
library-layout-tabs = Affichage
library-sort-description = Choisit l’ordre des livres, et si les livres d’une série s’affichent en un seul groupe

library-book-no-status = aucun statut de lecture
library-book-language = langue : { $language }
library-book-comic = Bande dessinée
library-book-series = numéro { $number } de la série « { $series } »
library-book-facts-and = { $facts }, { $fact }
library-book-spoken-status = { $book }, statut { $status }
library-book-selected = sélectionné
library-book-place = position { $index } sur { $count }
library-book-series-group = { $books } de ses { $size ->
    [one] { $size } livre
    [many] { $size } livres
   *[other] { $size } livres
} ici
library-book-series-group-books = { $books }
library-book-series-group-read = { $group }, lus : { $read }
library-book-kept = disponible hors ligne
library-book-only-on = uniquement sur { $device }
library-book-audiobook-making = livre audio en préparation
library-book-audiobook-ready = livre audio prêt
library-book-opens-page = Retour ouvre sa page
library-series-opens-page = Retour ouvre la page de la série
library-series-item = Série « { $series } »
library-book-last-read = Dernière lecture : { $date }
library-book-not-read = Pas encore lu
library-book-no-last-read = Dernière lecture : aucune date
library-book-added = Ajouté : { $date }
library-filter-option-spoken = { $name }, { $books }
library-filter-language-spoken = { $name }, { $own }

library-clear-search = Effacer la recherche
library-search-books = Livres
library-search-authors = Auteurs
library-search-series = Séries
library-search-hint = { $system ->
    [mac] ↑ ↓ pour se déplacer · Retour pour ouvrir · Échap pour fermer
   *[other] ↑ ↓ pour se déplacer · Entrée pour ouvrir · Échap pour fermer
}
library-key-return = { $system ->
    [mac] Retour
   *[other] Entrée
}
library-search-line = { $count ->
    [0] Aucun livre ne correspond
    [one] { $count } livre correspond
    [many] { $shown } livres correspondent
   *[other] { $shown } livres correspondent
} à « { $query } » dans les titres, les auteurs et les séries
library-search-name-line = { $books } · n’afficher que ceux-ci
library-search-spoken = { $words }, résultat { $place } sur { $count }
library-search-spoken-keys-book = { $result }. Flèche bas et Flèche haut parcourent les résultats, Retour ouvre sa page
library-search-spoken-keys-name = { $result }. Flèche bas et Flèche haut parcourent les résultats, Retour n’affiche que ces livres
library-search-spoken-book = { $title }, livre
library-search-spoken-book-sub = { $title }, { $sub }, livre
library-search-spoken-name = { $name }, { $kind ->
    [author] auteur
   *[series] série
}, { $books }

library-filter-title = Filtres
library-filters-on = actifs : { $count }
library-clear-all = Tout effacer
library-new-smart-shelf = Nouvelle étagère intelligente
library-filter-shelf = Étagère
library-filter-genre = Genre
library-filter-tag = Étiquette
library-filter-author = Auteur
library-filter-series = Série
library-filter-language = Langue
library-filter-format = Format
library-filter-no-tag = Aucune étiquette ne porte ce nom.
library-filter-no-author = Aucun auteur ne porte ce nom.
library-filter-find-author-cut = { $find }. Auteurs affichés : { $shown } sur { $total }. Saisissez du texte pour rechercher les autres.
library-filter-find-tag-cut = { $find }. Étiquettes affichées : { $shown } sur { $total }. Saisissez du texte pour rechercher les autres.
library-filter-chip-place = { $index } sur { $count }
library-filter-chip-first = 1 sur { $count }, Flèche gauche et Flèche droite pour atteindre les autres
library-filter-check-first = 1 sur { $count }, Flèche haut et Flèche bas pour atteindre les autres
library-filter-checked-first = { $kind ->
    [shelf] Étagères cochées
    [tag] Étiquettes cochées
   *[author] Auteurs cochés
} en premier
library-filter-smart-shelf = étagère intelligente
library-filter-one-chosen = 1 choisie
library-filter-none-chosen = Aucune choisie
library-filter-any-series = Toutes les séries
library-show-all-shelves = Afficher toutes les { $count } étagères
library-edit-smart-shelf = Modifier l’étagère intelligente « { $name } »
library-filter-more-tags = { $count ->
    [one] { $shown } sur { $total } étiquette · saisissez du texte pour en voir plus
    [many] { $shown } sur { $total } étiquettes · saisissez du texte pour en voir plus
   *[other] { $shown } sur { $total } étiquettes · saisissez du texte pour en voir plus
}
library-filter-more-authors = { $count ->
    [one] { $shown } sur { $total } auteur · saisissez du texte pour en voir plus
    [many] { $shown } sur { $total } auteurs · saisissez du texte pour en voir plus
   *[other] { $shown } sur { $total } auteurs · saisissez du texte pour en voir plus
}
library-all-genres = Tous les { $count }
library-only-on-device = Uniquement les livres sur { $name }
library-on-device = Sur { $name }
library-on-the-device = Sur l’appareil
library-send-to = Envoyer vers { $maker }
library-send-to-device = Envoyer vers l’appareil
library-send-short = Envoyer
library-chip-shelf = Étagère : { $value }
library-chip-author = Auteur : { $value }
library-chip-series = Série : { $value }
library-chip-language = Langue : { $value }
library-chip-format = Format : { $value }
library-chip-genre = Genre : { $value }
library-chip-tag = Étiquette : { $value }
library-showing = Affichage de { $shown } sur { $books } :
library-showing-spoken = { $line } { $filters }
library-showing-tab = Onglet « { $tab } »
library-filter-chip-description = Retire ce filtre

library-series-of = { $books } sur { $size }
library-with-read = { $count } · lus : { $read }
library-series-page-of = { $books } sur { $size } livres ici
library-series-page-here = { $books } ici
library-series-start = Commencer « { $title } »
library-series-continue = Continuer « { $title } »
library-series-read-again = Relire « { $title } »
library-series-gap-book = Tome { $number }
library-series-gap-books = Tomes { $from } à { $to }

library-welcome = Bienvenue dans { -brand-name }
library-welcome-lead = Vos livres, vos surlignages et votre liseuse, au même endroit. Commencez par les livres que vous avez déjà.
library-welcome-add = Ajouter des livres
library-welcome-add-line = Fichiers EPUB, MOBI, AZW3, PDF et OEB, et bandes dessinées CBZ, CB7 et CBT. Les formats plus anciens reçoivent une copie EPUB 3 pour la lecture.
library-welcome-choose = Choisir des fichiers…
library-welcome-import = Importer depuis calibre
library-welcome-import-line = Conserve les couvertures, les séries, les étiquettes, les évaluations, les avis, les étagères Goodreads et vos données Kobo. Une seule fois, et calibre reste tel quel.
library-welcome-remote = Utiliser les bibliothèques d’un autre ordinateur
library-welcome-remote-line = { $system ->
    [mac] Vos livres sont sur un autre ordinateur ; lisez-les aussi sur ce Mac.
   *[other] Vos livres sont sur un autre ordinateur ; lisez-les aussi sur cet ordinateur.
}
library-welcome-drop = Ou déposez des fichiers de livres n’importe où dans cette fenêtre.
library-welcome-spoken = { $name }, { $line }
library-welcome-add-spoken = { $place }. { $line }

library-scan-none = Aucun livre trouvé
library-scan = Résultat : { $books }, { $size }
library-estimate-short = Moins d’une minute pour cette bibliothèque.
library-estimate-minutes = { $minutes ->
    [one] Environ { $minutes } minute pour cette bibliothèque.
    [many] Environ { $minutes } minutes pour cette bibliothèque.
   *[other] Environ { $minutes } minutes pour cette bibliothèque.
}
library-estimate-hours = { $hours ->
    [one] Environ { $hours } heure pour cette bibliothèque.
    [many] Environ { $hours } heures pour cette bibliothèque.
   *[other] Environ { $hours } heures pour cette bibliothèque.
}
library-estimate-hours-minutes = Environ { $hours ->
    [one] { $hours } heure
    [many] { $hours } heures
   *[other] { $hours } heures
} { $minutes ->
    [one] { $minutes } minute
    [many] { $minutes } minutes
   *[other] { $minutes } minutes
} pour cette bibliothèque.
library-import = Importer
library-import-books = Importer { $books }
library-done-of-total = { $done } sur { $total }
library-import-headline = Importation de { $done } sur { $total } { $count ->
    [one] livre
    [many] livres
   *[other] livres
}
library-import-now = en cours : « { $title } »
library-import-now-copying = en cours : « { $title } », copie
library-import-now-converting = en cours : « { $title } », conversion du fichier { $format } en EPUB 3
library-import-note = Les livres apparaissent ci-dessous à mesure qu’ils arrivent. Vous pouvez lire et synchroniser pendant l’importation.
library-stop-import = Arrêter l’importation
library-left-short = Moins d’une minute restante
library-left-about = Temps restant : environ { $time }
library-time-minutes = { $minutes } min
library-time-hours = { $hours } h
library-time-hours-minutes = { $hours } h { $minutes } min
library-stack-left = { $progress } · temps restant : { $time }
library-stack-left-short = { $progress } · moins d’une minute restante
library-importing = Importation · { $progress }
library-job-failed = { $kind ->
    [import] L’importation depuis calibre s’est arrêtée.
    [compact] La libération d’espace s’est arrêtée.
    [covers] La recherche de couvertures s’est arrêtée.
   *[details] La recherche d’informations s’est arrêtée.
} { $reason }
library-import-stopped = Importation arrêtée. { $done } sur { $books } sont dans « { $library } ».
library-imported = Importation terminée : { $books } dans « { $library } ».
library-import-problems = { $count ->
    [one] { $count } livre a rencontré des problèmes.
    [many] { $count } livres ont rencontré des problèmes.
   *[other] { $count } livres ont rencontré des problèmes.
}
library-import-more-warnings = { $count ->
    [one] { $count } autre problème.
    [many] { $count } autres problèmes.
   *[other] { $count } autres problèmes.
}
library-compact-stopped = Libération d’espace arrêtée. Rien n’a changé.
library-compacted = Espace de la bibliothèque « { $library } » libéré.
library-covers-stopped = La recherche de couvertures s’est arrêtée.
library-covers-ended = La recherche de couvertures est terminée.
library-details-stopped = La recherche d’informations s’est arrêtée.
library-details-ended = La recherche d’informations est terminée.

library-unreachable = Impossible de joindre { $name }.
library-unreachable-text = Les livres disponibles hors ligne s’ouvrent toujours. Votre progression et vos surlignages sont envoyés à { $name } à son retour. { -brand-name } réessaie toutes les 30 secondes.
library-connection-unread = { -brand-name } ne peut pas ouvrir vos bibliothèques
library-connection-unread-text = { $system ->
    [mac] { -brand-name } ne change rien d’ici là. Vous pouvez aussi utiliser les bibliothèques de ce Mac.
   *[other] { -brand-name } ne change rien d’ici là. Vous pouvez aussi utiliser les bibliothèques de cet ordinateur.
}
library-connection-unread-here = { $system ->
    [mac] Utiliser les bibliothèques de ce Mac
   *[other] Utiliser les bibliothèques de cet ordinateur
}
library-sync-needs = La synchronisation nécessite { $name }
library-sending-to = Envoi vers { $name }
library-sending = { $sent } sur { $count ->
    [one] { $count } modification
    [many] { $shown } modifications
   *[other] { $shown } modifications
} hors ligne
library-access-request = Demande l’accès { $level }. Niveau actuel : { $current }.
library-pair-request = Demande à ouvrir vos bibliothèques. Il obtiendra le niveau { $level } ; vous pouvez le changer dans les Réglages.
library-libraries-on = Bibliothèques sur { $name }
library-connection-to = Connexion à { $name }…
library-libraries = { $count ->
    [0] Aucune bibliothèque pour l’instant
    [one] { $count } bibliothèque
    [many] { $shown } bibliothèques
   *[other] { $shown } bibliothèques
}
library-offline-count = { $count } hors ligne
