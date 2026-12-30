listen-narration = Narration
listen-narration-source = Fournie par le livre
listen-narration-line = Narration · Fournie par le livre
listen-narration-spoken = Narration, fournie par le livre
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
listen-voice-automatic = { $voice } (Automatique)

listen-getting-ready = Préparation en cours · { $percent } %
listen-download = Télécharger
listen-try-again = Réessayer
listen-no-voices = { $language } : aucune voix pour l’instant.
listen-credit = { $voices } : { $source }, sous{ " " }
listen-credit-end = .
listen-picker-title = Voix : { $language }
listen-picker-note = { $language } : les livres de cette langue utilisent la voix cochée. Un livre peut avoir sa propre voix dans « Modifier les informations ».
listen-picker-note-book = { $language } : les livres de cette langue utilisent la voix cochée, « { $title } » aussi. Un livre peut avoir sa propre voix dans « Modifier les informations ».
listen-picker-note-own-voice = { $language } : les livres de cette langue utilisent la voix cochée. « { $title } » a sa propre voix, { $voice } : changez-la dans le menu Voix de la barre de lecture.
listen-picker-voice-reads = { $voice } lit « { $title } » en ce moment.
listen-picker-narration-plays = « { $title } » utilise sa propre narration.
listen-natural-note = { $size } · ajoute aussi : { $languages }
listen-standard-note = { $sizes } par voix
listen-prepares-ahead = { $system ->
    [mac] Plus lente sur ce Mac : peut faire une pause pendant la préparation
   *[other] Plus lente sur cet ordinateur : peut faire une pause pendant la préparation
}
listen-speak-note = { $system ->
    [mac] Les livres sont lus à voix haute sur ce Mac, sans réseau.
   *[other] Les livres sont lus à voix haute sur cet ordinateur, sans réseau.
}
listen-words-note = Les mots cherchés utilisent aussi ces voix. À défaut, ils utilisent la voix du système. Un mot allemand ou une courte expression en allemand utilise toujours la voix du système.

listen-chapter-left-under-minute = Moins d’1 min avant la fin du chapitre
listen-chapter-left-hours = { $hours } h { $minutes } min avant la fin du chapitre
listen-chapter-left-minutes = { $minutes } min avant la fin du chapitre
listen-preparing = Préparation de la voix…
listen-offer-title = { $quality ->
    [natural] Écouter avec une voix naturelle ({ $language }) ?
   *[standard] Écouter avec une voix standard ({ $language }) ?
}
listen-offer-note = { $system ->
    [mac] Elle lit sur ce Mac, sans réseau.
   *[other] Elle lit sur cet ordinateur, sans réseau.
}
listen-offer-note-adds = { $system ->
    [mac] Elle lit sur ce Mac, sans réseau, et ajoute ces langues : { $languages }.
   *[other] Elle lit sur cet ordinateur, sans réseau, et ajoute ces langues : { $languages }.
}
listen-downloading-title = { $quality ->
    [natural] Téléchargement d’une voix naturelle ({ $language })
   *[standard] Téléchargement d’une voix standard ({ $language })
}

listen-audiobook-creating = Création du livre audio · { $percent } %
listen-audiobook-starting = Démarrage…
listen-audiobook-left-hours = { $hours ->
    [one] Environ { $hours } h restante
    [many] Environ { $hours } h restantes
   *[other] Environ { $hours } h restantes
}
listen-audiobook-left-minutes = { $minutes ->
    [one] Environ { $minutes } min restante
    [many] Environ { $minutes } min restantes
   *[other] Environ { $minutes } min restantes
}
listen-audiobook-stopped = { $percent ->
    [0] Livre audio arrêté près du début
   *[other] Livre audio arrêté à { $percent } %
}
listen-audiobook-stopped-note = L’audio déjà créé est conservé.
listen-audiobook-continue = Continuer
listen-audiobook-ready = Livre audio prêt · { $size }
listen-audiobook-creating-spoken = Création du livre audio
listen-audiobook-ready-spoken = Le livre audio de tout le livre est prêt : { $size }. Le bouton « Écouter dans le lecteur » le lit.
listen-audiobook-ready-of = Le livre audio de « { $title } » est prêt : { $size }. Le bouton « Écouter dans le lecteur » de sa page le lit.
listen-audiobook-failed-of = Le livre audio de « { $title } » n’a pas été créé. { $reason }
listen-audiobook-ready-note = Il ne se lit que dans { -brand-name }, pas dans d’autres apps.
listen-audiobook-voice-note = Le livre audio ne se lit qu’avec la voix { $voice }. Une autre voix lit sans lui.
listen-read-by = Lu par { $voice }
listen-voice-spoken = voix : { $voice }
listen-voice-automatic-spoken = voix : { $voice } (Automatique)
listen-create-audiobook-spoken = { $label }, { $line }
listen-first-download-voice = Téléchargez d’abord une voix dans les Réglages
listen-create-audiobook-ask = Créer un livre audio…
listen-create-audiobook = Créer un livre audio
listen-audiobook-remove-title = Retirer le livre audio de « { $title } » ?
listen-audiobook-remove-text = { $system ->
    [mac] Ses { $size } seront supprimés de ce Mac. Vous pourrez le créer de nouveau.
   *[other] Ses { $size } seront supprimés de cet ordinateur. Vous pourrez le créer de nouveau.
}
listen-audiobook-stop = Arrêter
listen-audiobook-listen = Écouter dans le lecteur
listen-audiobook-remove = Retirer…
listen-audiobook-alert-remove = Retirer le livre audio
listen-audiobook-alert-cancel = Annuler
listen-voice-sheet-title = Créer un livre audio
listen-voice-sheet-note = { -brand-name } lit tout le livre à l’avance avec cette voix, pour que le bouton « Écouter dans le lecteur » démarre aussitôt, même hors ligne. Le livre audio ne se lit que dans { -brand-name }. Le livre utilise aussi cette voix dans le lecteur.
listen-voice-sheet-note-kept = { -brand-name } lit tout le livre à l’avance avec cette voix, pour que le bouton « Écouter dans le lecteur » démarre aussitôt, même hors ligne. Le livre audio ne se lit que dans { -brand-name }. Le livre utilise aussi cette voix dans le lecteur. Une autre voix recommence le livre audio, et la partie déjà créée avec la voix { $voice } ({ $percent } %) est supprimée.
listen-voice-sheet-other = Autres voix : Réglages › Lecture › Écouter.
listen-voice-sheet-cancel = Annuler
listen-voice-sheet-create = Créer un livre audio
listen-voice-sheet-spoken = { $book }. La voix qui lit le livre audio. Le livre l’utilise aussi dans le lecteur. Le livre audio contient tout le livre. Les touches fléchées choisissent la voix. Autres voix : Réglages › Lecture › Écouter.
listen-voice-sheet-create-spoken = Crée un livre audio de tout le livre, avec la voix cochée.

listen-picker-stop = Arrêter
listen-picker-remove-ask = Retirer { $size } ?
listen-picker-cancel = Annuler
listen-picker-remove = Retirer
listen-picker-remove-group = { $quality ->
    [natural] Retirer les voix naturelles…
   *[standard] Retirer les voix standard…
}
listen-picker-remove-voice = Retirer la voix { $voice }…
listen-voices-not-removed = Les voix n’ont pas été retirées. { $reason }
listen-language-not-added = La langue n’a pas été ajoutée. { $reason }
listen-audiobook-not-removed = Le livre audio n’a pas été retiré. { $reason }
listen-picker-ready = Prête
listen-picker-stop-sample = Arrêter l’extrait
listen-picker-play-sample = Lire un extrait
listen-picker-stop-sample-spoken = Arrêter l’extrait de la voix { $voice }
listen-picker-play-sample-spoken = Lire un extrait de la voix { $voice }
listen-picker-voice-spoken = { $voice }, { $accent }
listen-picker-voice-not-ready = Pas encore téléchargée. Tab mène à son bouton Télécharger.
listen-picker-download-voice-spoken = Télécharger la voix { $voice }, { $size }
listen-picker-try-again-voice-spoken = Réessayer de télécharger la voix { $voice }
listen-picker-note-spoken = { $language } : les livres de cette langue utilisent la voix { $voice }, { $accent }, sauf si un livre a sa propre voix.
listen-picker-note-none-spoken = { $language } : aucune voix n’est encore prête.
listen-picker-keys-spoken = Flèche haut et Flèche bas passent d’une voix à l’autre, et Espace en choisit une. Le bouton avant une voix lit son extrait.
listen-picker-automatic-spoken = Tant que vous ne choisissez pas de voix ici, un livre écrit dans une autre orthographe reçoit la voix de son accent.
listen-picker-natural-spoken = Voix naturelles : un seul téléchargement de { $size }, qui ajoute aussi ces langues : { $languages }
listen-picker-natural-alone-spoken = Voix naturelles : un seul téléchargement de { $size }
listen-picker-standard-spoken = Voix standard : { $sizes } par voix
listen-picker-natural-ready-spoken = Voix naturelles : prêtes
listen-picker-done = Terminé
listen-audiobook-not-made = Le livre audio n’a pas été créé. { $reason }
listen-audiobook-not-stopped = La création du livre audio n’a pas été arrêtée. { $reason }
listen-audiobook-not-loaded = { -brand-name } n’a pas pu vérifier le livre audio. { $reason }
listen-sample-not-played = L’extrait n’a pas été lu. { $reason }
listen-sample-not-stopped = L’extrait n’a pas été arrêté. { $reason }
listen-voices-not-loaded = Impossible de charger les voix. { $reason }
