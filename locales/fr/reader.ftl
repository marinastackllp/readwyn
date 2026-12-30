reader-image-no-description = Image sans description

reader-page-document = Page
reader-scroll-document = Affichage en défilement

reader-math-part = { $words } { $role }

reader-track = Position dans le livre

reader-page-line = p. { $page } sur { $total }
reader-page-line-counting = p. { $page } sur …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Page { $page } sur { $total }
reader-spoken-page-counting = Page { $page }
reader-spoken-pages-of = Pages { $first } à { $last } sur { $total }
reader-spoken-pages-counting = Pages { $first } à { $last }
reader-spoken-place-in-view = { $view } : { $place }
reader-spoken-place-in-view-counting = { $view } : { $place }. Les pages de cet affichage sont recomptées.
reader-pages-view = Affichage en pages
reader-spoken-place-caret = { $place }. Cette ligne est à la page { $page }.
reader-page-no-text = Aucun texte sur cette page
reader-page-images-no-text = { $count ->
    [one] Une image et aucun texte sur cette page
    [many] { $count } images et aucun texte sur cette page
   *[other] { $count } images et aucun texte sur cette page
}

reader-add-target-books = { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
}
reader-add-to-library = Ajouter à « { $library } »
reader-file-place-not-saved = Votre position n’est pas enregistrée
reader-file-place-not-saved-until-add = Votre position n’est pas enregistrée tant que vous n’ajoutez pas ce livre
reader-file-no-highlights = Ajoutez le livre pour conserver les surlignages
reader-file-no-bookmark-tip = Ajoutez le livre à une bibliothèque pour conserver un signet
reader-file-no-bookmarks = Ajoutez le livre à une bibliothèque pour conserver un signet.
reader-opened-from-own = Ouvert depuis « { $library } ».
reader-opened-from-named = Ouvert depuis votre bibliothèque « { $library } ».
reader-opened-from = Ouvert depuis votre bibliothèque « { $library } ».
reader-opened-at-device-place = Ouvert à votre position sur votre { $device }.
reader-other-files = { $count ->
    [one] { -brand-name } ouvre un seul livre à la fois. L’autre fichier ne s’est pas ouvert. Ouvrez-le séparément.
    [many] { -brand-name } ouvre un seul livre à la fois. Les { $count } autres fichiers ne se sont pas ouverts. Ouvrez-les un par un.
   *[other] { -brand-name } ouvre un seul livre à la fois. Les { $count } autres fichiers ne se sont pas ouverts. Ouvrez-les un par un.
}

reader-pages-left-chapter = { $count ->
    [one] { $count } page restante dans ce chapitre
    [many] { $shown } pages restantes dans ce chapitre
   *[other] { $shown } pages restantes dans ce chapitre
}
reader-pages-left-chapter-last = Dernière page du chapitre
reader-pages-left-book = { $count ->
    [one] { $count } page restante dans ce livre
    [many] { $shown } pages restantes dans ce livre
   *[other] { $shown } pages restantes dans ce livre
}
reader-private-nothing-saved = Rien n’est enregistré
reader-private-saved-page = Votre position enregistrée reste à la p. { $page }
reader-private-saved-place = Votre position enregistrée reste inchangée
reader-back-to-place = Retour à { $place }

reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · cette page
reader-bookmark-here = cette page
reader-bookmark-tip-private = Aucun signet en lecture privée
reader-bookmark-tip-remove = Retirer le signet · { $shortcut }
reader-bookmark-tip-add = Ajouter un signet · { $shortcut }
reader-full-screen = Plein écran
reader-full-screen-tip = Plein écran · { $shortcut }
reader-full-screen-exit = Quitter le plein écran
reader-full-screen-exit-tip = Quitter le plein écran · { $shortcut }
reader-full-screen-spoken = Plein écran. Les barres sont masquées. { $shortcut } quitte le plein écran.
reader-full-screen-left = Plein écran désactivé.
reader-bookmark-marks-page = Marque la page { $page }
reader-bookmarks-empty-private = La lecture privée n’enregistre aucun signet.
reader-bookmarks-empty-place = Appuyez sur { $shortcut } pour marquer cette position.
reader-bookmarks-empty-page = Appuyez sur { $shortcut } pour marquer cette page.

reader-contents-page-here = { $page } · vous êtes ici
reader-contents-here = vous êtes ici

reader-find-no-matches = Aucun résultat
reader-find-position = { $current } sur { $count }
reader-find-matches = { $count ->
    [one] { $count } résultat
    [many] { $shown } résultats
   *[other] { $shown } résultats
}
reader-find-count = { $count ->
    [one] { $count } résultat · sans tenir compte de la casse, même dans les mots
    [many] { $shown } résultats · sans tenir compte de la casse, même dans les mots
   *[other] { $shown } résultats · sans tenir compte de la casse, même dans les mots
}
reader-find-place-page = p. { $page }

reader-lookup-download = Télécharger { $name }
reader-lookup-stop = Arrêter
reader-lookup-try-again = Réessayer
reader-lookup-not-ready = Aucun dictionnaire n’est prêt
reader-lookup-downloading = Téléchargement du dictionnaire { $name }
reader-lookup-ready = Le dictionnaire { $name } est prêt
reader-lookup-stop-spoken = Arrêter le téléchargement du dictionnaire { $name }
reader-lookup-getting-ready-spoken = Préparation du dictionnaire { $name }
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows n’a pas de dictionnaire intégré.
   *[other] Linux n’a pas de dictionnaire intégré.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows n’a pas de dictionnaire intégré. { $offer }
   *[other] Linux n’a pas de dictionnaire intégré. { $offer }
}
reader-lookup-offer = { $name } fonctionne hors ligne.
reader-lookup-offer-language = { $name } ({ $language }) fonctionne hors ligne.
reader-lookup-offer-size = { $name } fonctionne hors ligne : environ { $size }, à télécharger une seule fois.
reader-lookup-offer-language-size = { $name } ({ $language }) fonctionne hors ligne : environ { $size }, à télécharger une seule fois.
reader-lookup-speaking-voice = Prononciation : { $voice }
reader-lookup-speaking = Prononciation en cours

reader-footnote-title-label = Note { $label }
reader-footnote-title = Note
reader-open-away = « { $title } » n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
reader-open-away-no-title = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
reader-key-selected = { $words }, sélectionné
reader-end-of-book = Fin du livre
reader-start-of-book = Début du livre
reader-caret-cell = Ligne { $row }, colonne { $column }
reader-caret-cell-header = Ligne { $row }, colonne { $column }, { $header }
reader-caret-highlight = Surlignage { $colour }
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = Chercher « { $text } »
reader-find-label = Rechercher « { $text } » dans le livre

reader-text-size = { $size } pt
reader-spacing-normal = Normal
reader-spacing-custom = Personnalisé
reader-font-failed = Impossible d’ajouter « { $name } ». { $reason }

reader-private = Lecture privée · rien n’est enregistré
reader-private-spoken = Lecture privée : rien n’est enregistré
reader-back-library = Bibliothèque
reader-back-library-tip = Retour à la bibliothèque
reader-back-book-tip = Retour au livre
reader-back-book-spoken = Retour à « { $title } »
reader-back-book-spoken-tip = Ferme ce livre et revient là où vous l’avez ouvert
reader-aa = Aa
reader-contents = Table des matières
reader-find = Rechercher
reader-find-tip = Rechercher dans ce livre { $shortcut }
reader-text = Texte
reader-text-tip = Texte et mise en page
reader-contents-holds = Les chapitres et les signets
reader-text-holds = La taille, la couleur de la page, le style, la police, l’espacement et la mise en page
reader-keys-spoken = Flèche haut et Flèche bas lisent une ligne. Page suivante tourne la page. Tab va au lien ou à la note suivante, et Retour l’ouvre. Maj avec une touche fléchée sélectionne du texte, et { $word } sélectionne un mot. { $start } va au début du livre, et { $end } va à la fin du livre. { $page } va à une page par son numéro. { $menu } ouvre le menu du texte. { $toolbar } va à la barre d’outils. { $tab ->
    [highlights] { $highlights } ouvre les surlignages du livre. F1 répète ces touches.
   *[none] F1 répète ces touches.
}
reader-previous-page = Page précédente
reader-next-page = Page suivante
reader-loading = Chargement…

reader-contents-close = Fermer
reader-contents-close-spoken = Fermer le panneau de la table des matières
reader-contents-tab = Table des matières
reader-bookmarks-tab = Signets
reader-contents-no-match = Aucun chapitre ne porte ce nom
reader-contents-filter-spoken = { $count ->
    [one] { $count } chapitre : { $first }. Flèche bas y mène.
    [many] { $count } chapitres, le premier : { $first }. Flèche bas y mène.
   *[other] { $count } chapitres, le premier : { $first }. Flèche bas y mène.
}
reader-contents-panel = Table des matières
reader-contents-tabs = Table des matières et signets
reader-contents-panel-spoken = Les onglets Table des matières et Signets sont en haut du panneau.
reader-contents-row-page = { $title }, page { $page }
reader-contents-row-page-here = { $title }, page { $page }, vous êtes ici
reader-contents-row-here = { $title }, vous êtes ici
reader-contents-parts = Parties de « { $title } »
reader-bookmarks-none = Aucun signet pour l’instant
reader-bookmark-remove-tip = Retirer le signet
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Tab ou { $menu } mène au bouton Retirer.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Signet retiré
reader-bookmark-remove-spoken = Retirer le signet : { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Retirer le signet : { $title }
reader-bookmark-added = Signet ajouté
reader-bookmark-added-page = Signet ajouté à la page { $page }
reader-bookmark-added-spread = Signet ajouté au début de la page { $page }, sur la double page qui va de la page { $page } à la page { $last }
reader-bookmarks-none-spoken = Aucun signet pour l’instant. { $line }
reader-highlights-tab = Surlignages
reader-highlights-tab-tip = Surlignages { $shortcut }
reader-contents-panel-highlights = Table des matières, signets et surlignages
reader-contents-tabs-highlights = Table des matières, signets et surlignages
reader-contents-panel-highlights-spoken = Les onglets Table des matières, Signets et Surlignages sont en haut du panneau.
reader-highlights-list = Surlignages de ce livre
reader-highlight-row-spoken = Surlignage { $colour }, { $chapter }, page { $page } : { $text }
reader-highlight-row-spoken-about = Surlignage { $colour }, { $chapter }, vers la page { $page } : { $text }
reader-highlight-row-spoken-no-page = Surlignage { $colour }, { $chapter } : { $text }
reader-highlight-row-spoken-note = { $row }. Note : { $note }
reader-highlight-row-spoken-note-ended = { $row } Note : { $note }
reader-highlight-row-keys = Flèche haut et Flèche bas passent d’un surlignage à l’autre. Retour affiche le surlignage sur sa page, avec ses couleurs, sa note, Copier et Supprimer.
reader-highlight-row-keys-private = Flèche haut et Flèche bas passent d’un surlignage à l’autre. Retour affiche le surlignage sur sa page.
reader-highlights-none = Aucun surlignage pour l’instant
reader-highlights-empty-line = Sélectionnez des mots sur la page, puis choisissez une couleur.
reader-highlights-empty-private = La lecture privée ne crée aucun surlignage.
reader-highlights-none-spoken = Aucun surlignage pour l’instant. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] Cette copie ne contient pas votre surlignage
    [many] Cette copie ne contient pas vos { $count } surlignages
   *[other] Cette copie ne contient pas vos { $count } surlignages
}
reader-highlights-not-loaded = Impossible de charger les surlignages
reader-highlights-not-loaded-spoken = Impossible de charger les surlignages. { $reason }
reader-highlights-try-again = Réessayer
reader-highlights-export = Exporter
reader-highlights-open-in-notebook = Ouvrir dans le Carnet

reader-find-previous-tip = Résultat précédent { $shortcut }
reader-find-next-tip = Résultat suivant { $shortcut }
reader-find-done = Terminé
reader-back-tip = Retour à votre position de lecture { $shortcut }
reader-back-spoken-tip = Revient là où vous lisiez
reader-stay-here = Rester ici
reader-stay-spoken-tip = Fait de cette page votre position de lecture, où le livre s’ouvrira la prochaine fois
reader-back-kept = Votre position de lecture reste à { $place }. Appuyez sur Échap, puis sur Tab, pour atteindre « Retour à { $place } » et « Rester ici » dans le pied de page.
reader-back-offered = Vous étiez à { $place }. Appuyez sur { $shortcut } pour y revenir.
reader-stayed = Votre position de lecture est maintenant ici
reader-find-spoken-match = Résultat { $current } sur { $count } : { $context }
reader-find-spoken-position = Résultat { $current } sur { $count }
reader-find-spoken-match-keys = { $total ->
    [one] Résultat { $current } sur { $count } : { $context }. Retour l’affiche sur la page.
    [many] Résultat { $current } sur { $count } : { $context }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
   *[other] Résultat { $current } sur { $count } : { $context }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
}
reader-find-spoken-position-keys = { $total ->
    [one] Résultat { $current } sur { $count }. Retour l’affiche sur la page.
    [many] Résultat { $current } sur { $count }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
   *[other] Résultat { $current } sur { $count }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
}
reader-find-spoken-match-keys-ended = { $total ->
    [one] Résultat { $current } sur { $count } : { $context } Retour l’affiche sur la page.
    [many] Résultat { $current } sur { $count } : { $context } Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
   *[other] Résultat { $current } sur { $count } : { $context } Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
}

reader-go-to-page-pages-tip = Aller à la page… { $shortcut } · Pages à cette taille du texte
reader-go-to-page-title = Aller à la page
reader-go-to-page-field = Page
reader-go-to-page-go = Aller

reader-listen = Écouter
reader-listen-tip = Écouter · sélectionnez un mot pour commencer là
reader-listen-stop-tip = Arrêter l’écoute
reader-listen-back-to-voice = Retour à la voix
reader-listen-back-to-voice-tip = Afficher la phrase lue
reader-listen-here = Écouter ici
reader-listen-here-tip = Écouter depuis le haut de cette page
reader-listen-no-voices = { $language } : aucune voix pour l’instant.
reader-listen-close = Fermer
reader-listen-offer-stop = Arrêter
reader-listen-offer-voices = Voix…
reader-listen-offer-later = Pas maintenant
reader-listen-offer-try-again = Réessayer
reader-listen-offer-download = Télécharger
reader-listen-pause-tip = Pause · Espace
reader-listen-play-tip = Lire · Espace
reader-listen-ended = Fin du livre
reader-listen-started = Écoute en cours : { $voice }. La barre de lecture est sous la page : Tab l’atteint après le numéro de page.
reader-listen-started-no-voice = Écoute en cours. La barre de lecture est sous la page : Tab l’atteint après le numéro de page.
reader-listen-chapter = Chapitre : { $title }
reader-listen-previous = Phrase précédente
reader-listen-next = Phrase suivante
reader-listen-speed = Vitesse
reader-listen-voices = Voix…
reader-listen-player = Écoute
reader-listen-player-chapter-left = Écoute, { $chapter }, { $left }
reader-listen-player-chapter = Écoute, { $chapter }
reader-listen-player-left = Écoute, { $left }
reader-listen-speed-spoken = Vitesse, { $speed }
reader-listen-voice-spoken = Voix, { $voice }
reader-listen-voice-menu = Voix
reader-listen-voice-menu-book = La voix que vous choisissez ici devient la voix de ce livre.
reader-listen-voice-automatic-tip = Le réglage Automatique a choisi la voix { $voice } : ce livre n’a pas sa propre voix. Retour fait de la voix { $voice } la voix de ce livre.
reader-listen-spoken-tip = Lit le livre à voix haute : sa narration enregistrée s’il en a une, sinon une voix.

reader-lookup-phrases = Locutions
reader-lookup-derivatives = Dérivés
reader-lookup-origin = Étymologie
reader-lookup-spoken-part = { $name } :
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label } : { $text }
reader-lookup-spoken-sense-plain-label = { $label } : { $text }
reader-lookup-spoken-example = Par exemple : { $example }
reader-lookup-spoken-parent = Dans l’entrée { $headword } :
reader-lookup-spoken-phrase = { $term } : { $text }
reader-lookup-spoken-section = { $heading } : { $text }
reader-lookup-saved = Dans Mes mots
reader-lookup-save = Enregistrer dans Mes mots
reader-lookup-unsave-tip = Retirer de Mes mots
reader-lookup-looked-up = Vous avez cherché{ " " }
reader-lookup-no-entry = { $system ->
    [mac] Aucune entrée dans les dictionnaires de ce Mac.
   *[other] Aucune entrée dans les dictionnaires de cet ordinateur.
}
reader-lookup-turn-on-more = Activez d’autres dictionnaires dans Dictionnaire › Réglages.
reader-lookup-settings-path = Réglages › Lecture › Chercher
reader-lookup-listen-tip = Écouter à partir d’ici
reader-menu-highlight = Surligner
reader-menu-add-note = Ajouter une note
reader-menu-edit-note = Modifier la note
reader-menu-copy = Copier
reader-menu-delete-highlight = Supprimer le surlignage
reader-menu-spoken = { $target } : « { $text } »
reader-menu-spoken-long = { $target } de « { $start } » à « { $end } »
reader-menu-spoken-note = { $menu }, avec la note « { $note } »
reader-menu-spoken-no-note-first = { $target }, sans note : « { $text } »
reader-menu-spoken-long-no-note-first = { $target }, sans note, de « { $start } » à « { $end } »
reader-menu-target-selection = Sélection
reader-menu-target-highlight = Surlignage
reader-menu-target-highlight-colour = Surlignage { $colour }
reader-menu-add-note-colour-spoken = Ajouter une note ou changer la couleur
reader-menu-edit-note-colour-spoken = Modifier la note ou changer la couleur
reader-menu-look-up-spoken = Chercher le mot « { $word } »
reader-menu-no-text = Aucun texte ici. Sélectionnez du texte avec Maj et une touche fléchée, puis appuyez sur la touche de menu.
reader-note-placeholder = Écrire une note.
reader-find-placeholder = Rechercher dans le livre
reader-contents-placeholder = Rechercher un chapitre

reader-highlight-colour = Couleur
reader-highlight-popover = Surlignage
reader-highlight-popover-spoken = Échap revient à la page ; le surlignage reste.
reader-highlight-delete = Supprimer le surlignage
reader-highlight-copy = Copier
reader-highlight-add-note = Ajouter une note
reader-highlight-edit-note = Modifier la note
reader-highlight-edit-note-tip = Modifier la note
reader-note-new-line = { $shortcut } pour une nouvelle ligne
reader-note-editor-spoken = { $shortcut } pour une nouvelle ligne. La couleur du surlignage est avant la note : appuyez deux fois sur { $back }.
reader-note-cancel = Annuler
reader-note-save = Enregistrer la note
reader-note-cancel-spoken-tip = Laisse la note telle qu’elle était. Une nouvelle couleur est déjà enregistrée.
reader-note-save-spoken-tip = Enregistre la note. Une nouvelle couleur est déjà enregistrée.
reader-note-saved = Note enregistrée
reader-highlight-saved-no-note = Surlignage enregistré sans note
reader-highlight-colour-saved = Couleur du surlignage : { $colour }
reader-highlight-made = Surlignage { $colour } créé : « { $text } »
reader-highlight-made-no-text = Surlignage { $colour } créé
reader-highlight-not-saved = Le surlignage n’a pas été enregistré. { $reason }
reader-highlight-colour-not-saved = La couleur du surlignage n’a pas été enregistrée. { $reason }
reader-highlight-not-deleted = Le surlignage n’a pas été supprimé. { $reason }
reader-highlight-not-restored = Le surlignage n’a pas été restauré. { $reason }
reader-note-not-saved = La note n’a pas été enregistrée. { $reason }
reader-setting-not-saved = Le réglage n’a pas été enregistré. { $reason }
reader-font-not-removed = La police n’a pas été retirée. { $reason }
reader-bookmark-not-saved = Le signet n’a pas été enregistré. { $reason }
reader-bookmark-not-removed = Le signet n’a pas été retiré. { $reason }
reader-word-not-saved = Le mot n’a pas été enregistré. { $reason }
reader-word-not-removed = Le mot n’a pas été retiré. { $reason }
reader-place-not-saved = Votre position n’a pas été enregistrée. { $reason }
reader-chapter-not-loaded = Impossible de charger le chapitre. { $reason }
reader-word-not-looked-up = Le mot n’a pas été recherché dans le dictionnaire. { $reason }
reader-search-stopped = La recherche s’est arrêtée. { $reason }
reader-listen-not-started = L’écoute n’a pas démarré. { $reason }
reader-listen-not-stopped = L’écoute n’a pas été arrêtée. { $reason }
reader-listen-not-moved = L’écoute n’est pas passée à l’autre endroit. { $reason }
reader-listen-voice-not-changed = La voix n’a pas été modifiée. { $reason }
reader-listen-not-followed = La page n’a pas suivi la voix. { $reason }
reader-selection-add-note = Ajouter une note
reader-selection-private = Aucun surlignage en lecture privée
reader-selection-copy-tip = Copier { $shortcut }
reader-selection-find = Rechercher dans le livre
reader-selection-look-up = Chercher · ou maintenez un mot
reader-selection-listen = Écouter à partir d’ici
reader-footnote-go-to-note = Aller à la note
reader-picture-title = Image
reader-picture-opens = Ouvre l’image dans toute la fenêtre
reader-picture-back = Retour à la page
reader-picture-back-tip = Retour à la page · Échap
reader-picture-fit = Retour à l’ajustement · { $shortcut }
reader-picture-keys = Échap revient à la page. { $larger } agrandit l’image, et les touches fléchées la déplacent.
reader-notes-heading = Notes
reader-text-font = Police
reader-text-spacing = Espacement
reader-text-layout = Mise en page
reader-text-add-font-prompt = Ajouter
reader-text-remove-font = Retirer la police
reader-text-add-font = Ajouter une police…
reader-text-font-missing = Absente de cet ordinateur
reader-text-smaller = Texte plus petit
reader-text-larger = Texte plus grand
reader-text-page-colour = Couleur de la page
reader-text-choice-place-spoken = { $index } sur { $count }
reader-text-page-app-tip = Suit l’apparence claire ou sombre de l’app
reader-text-customize-row = Personnaliser
reader-text-customize-title = Personnaliser
reader-text-customize-spoken = Personnaliser, police { $font }, affichage { $view }
reader-text-customize-tip = Ouvre la police, l’espacement et la mise en page.
reader-text-page = Page
reader-text-style = Style
reader-text-fonts-note = Atkinson est conçue pour les personnes malvoyantes. Lexend est conçue pour faciliter la lecture.
reader-text-font-low-vision-spoken = Conçue pour les personnes malvoyantes, { $index } sur { $count }
reader-text-font-easier-reading-spoken = Conçue pour faciliter la lecture, { $index } sur { $count }
reader-text-page-app-spoken = Suit le thème de l’app, clair ou sombre, { $index } sur { $count }
reader-text-line = Interligne
reader-text-letters = Lettres
reader-text-words = Mots
reader-text-line-spoken = Interligne
reader-text-letters-spoken = Espacement des lettres
reader-text-words-spoken = Espacement des mots
reader-text-view = Affichage
reader-text-margins = Marges
reader-text-page-turn = Transition de page
reader-text-turn-spoken = Transition de page, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = « Moins d’animations » est activé : les pages tournent en fondu.
reader-text-back = Texte
reader-text-back-spoken = Retour à « Texte et mise en page »
reader-text-reset-to-style = Revenir à { $style }
reader-text-applies = { $system ->
    [mac] S’applique à tous les livres de ce Mac.
   *[other] S’applique à tous les livres de cet ordinateur.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personnaliser : la police, l’espacement et la mise en page. S’applique à tous les livres de ce Mac.
   *[other] Personnaliser : la police, l’espacement et la mise en page. S’applique à tous les livres de cet ordinateur.
}
reader-opening = Ouverture du livre
reader-file-not-in-library = Pas dans votre bibliothèque
reader-file-not-in-library-tip = Rien n’est enregistré tant que le livre n’est pas dans une bibliothèque
reader-add-menu-heading = Ajouter à
reader-notice-dismiss = Fermer

reader-toc-section = Section { $number }
