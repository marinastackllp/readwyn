notebook-format-markdown = Markdown
notebook-format-plain-text = Texte brut
notebook-export-file = { $title } - Surlignages.{ $extension }
notebook-untitled = Sans titre
notebook-word-in-book = , dans « { $title } »

notebook-title = Carnet
notebook-tab-highlights = Surlignages
notebook-tab-words = Mes mots
notebook-search-highlights = Rechercher surlignages et notes
notebook-search-words = Rechercher dans mes mots
notebook-export = Exporter
notebook-exported = Exporté.
notebook-exported-file = « { $file } » exporté.
notebook-show-in-folder = { $system ->
    [mac] Afficher dans le Finder
    [windows] Afficher dans l’Explorateur de fichiers
   *[other] Afficher dans le dossier
}
notebook-exported-spoken = Fichier « { $file } » enregistré dans { $folder }.
notebook-export-chooser-opens = Ouverture du sélecteur de fichiers dans { $folder }…
notebook-could-not-save = Le fichier n’a pas été enregistré. Choisissez un autre dossier, puis réessayez.
notebook-copy-all-highlights = Tout copier
notebook-open-book = Ouvrir le livre
notebook-opening-book = Ouverture du livre
notebook-not-offline = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.

notebook-book-line = { $highlights ->
    [one] { $highlights } surlignage
    [many] { $highlights } surlignages
   *[other] { $highlights } surlignages
}
notebook-book-line-with-notes = { $highlights ->
    [one] { $highlights } surlignage
    [many] { $highlights } surlignages
   *[other] { $highlights } surlignages
} · { $notes ->
    [one] { $notes } note
    [many] { $notes } notes
   *[other] { $notes } notes
}
notebook-chip-all = Tous { $count }
notebook-source-this-mac = { $system ->
    [mac] ce Mac
   *[other] cet ordinateur
}
notebook-from-a-kobo = une liseuse { $maker }
notebook-unplaced = { $system ->
    [mac] Ces surlignages ont été synchronisés depuis { $from }. La copie sur ce Mac est une autre édition et ne contient pas leur texte : ils n’ont donc ni page ni contexte. Ils restent dans le Carnet et sur l’appareil.
   *[other] Ces surlignages ont été synchronisés depuis { $from }. La copie sur cet ordinateur est une autre édition et ne contient pas leur texte : ils n’ont donc ni page ni contexte. Ils restent dans le Carnet et sur l’appareil.
}
notebook-unplaced-tolino = Ces surlignages viennent d’une liseuse Tolino. Le fichier notes.txt ne donne aucune position dans le livre, et leur texte marqué n’apparaît pas exactement une fois dans le livre : ils n’ont donc ni page ni contexte. Ils restent dans le Carnet.
notebook-matches = { $count ->
    [one] { $count } résultat
    [many] { $count } résultats
   *[other] { $count } résultats
}
notebook-no-hits = Aucun surlignage ni aucune note ne contient « { $query } ».
notebook-no-highlights-yet = Aucun surlignage pour l’instant. Surlignez dans le lecteur, ou synchronisez un appareil.
notebook-loading = Chargement…
notebook-highlights-not-loaded = Impossible de charger les surlignages
notebook-try-again = Réessayer
notebook-highlight-spoken = Surlignage { $colour }
notebook-highlight-spoken-page = Surlignage { $colour }, { $page }
notebook-highlight-spoken-note = { $highlight }. Note : { $note }
notebook-page-spoken = page { $page }
notebook-page-estimated-spoken = vers la page { $page }
notebook-percent-spoken = à environ { $percent } %
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Flèche haut et Flèche bas passent d’un surlignage à l’autre, et Retour mène à ses actions.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action } : « { $highlight } »
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] Exporter { $count } surlignage
    [many] Exporter { $count } surlignages
   *[other] Exporter { $count } surlignages
}
notebook-highlight-colour = Couleur : { $colour }
notebook-colour-menu = Couleur
notebook-book-first-row = { $highlight } Maj+Tab mène à Ouvrir dans le Carnet, Exporter et Tout copier.

notebook-words = { $count ->
    [one] { $count } mot
    [many] { $count } mots
   *[other] { $count } mots
}
notebook-all-words = { $count ->
    [one] { $count } mot
    [many] { $count } mots
   *[other] { $count } mots
} · toutes les bibliothèques
notebook-all-books = Tous les livres
notebook-words-loading = Chargement…
notebook-words-not-loaded = Impossible de charger les mots
notebook-no-words-yet = Aucun mot pour l’instant
notebook-no-words-help = Maintenez un mot dans le lecteur pour le chercher, puis enregistrez-le dans Mes mots.
notebook-no-words-help-sync = Maintenez un mot dans le lecteur pour le chercher, puis enregistrez-le dans Mes mots. Les mots enregistrés sur votre Kobo ou votre Kindle arrivent avec une synchronisation : vérifiez Appareil → { -brand-name } sur la page Synchronisation.
notebook-go-to-sync = Aller à la synchronisation
notebook-no-words-hold = Aucun mot ne contient « { $query } ».
notebook-words-order = Les plus récents d’abord · cliquez sur un mot pour voir son entrée complète
notebook-copy-all-words = Tout copier
notebook-term-in-book = dans « { $title } »
notebook-no-entry = { $system ->
    [mac] Aucune entrée dans les dictionnaires de ce Mac.
   *[other] Aucune entrée dans les dictionnaires de cet ordinateur.
}
notebook-no-dictionary = Aucun dictionnaire n’est prêt. Téléchargez-en un dans Réglages › Lecture › Chercher.
notebook-remove-words = { $count ->
    [0] Retirer
    [one] Retirer
    [many] Retirer { $count } mots
   *[other] Retirer { $count } mots
}
notebook-remove-words-name = { $count ->
    [0] Retirer le mot { $word }
    [one] Retirer le mot { $word }
    [many] Retirer { $count } mots de « { $word } »
   *[other] Retirer { $count } mots de « { $word } »
}
notebook-word-remove-keys = Tab mène au bouton { $remove }.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] Mot { $word } retiré de Mes mots.
    [many] { $count } mots de « { $word } » retirés de Mes mots.
   *[other] { $count } mots de « { $word } » retirés de Mes mots.
}
notebook-not-exported = Les surlignages n’ont pas été exportés. { $reason }
notebook-word-not-spoken = Le mot n’a pas été prononcé. { $reason }
notebook-words-not-loaded-reason = Impossible de charger les mots. { $reason }
