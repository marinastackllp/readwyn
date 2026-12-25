library3d-family-fiction = Fiction
library3d-family-speculative = Imaginaire
library3d-family-young-readers = Jeunesse
library3d-family-poetry-drama-comics = Poésie, théâtre et bandes dessinées
library3d-family-nonfiction = Non-fiction
library3d-family-other = Divers
library3d-genre-literary-fiction = Littérature générale
library3d-genre-historical-fiction = Roman historique
library3d-genre-mystery-thriller = Policier et thriller
library3d-genre-romance = Romance
library3d-genre-myth-legend = Mythes et légendes
library3d-genre-science-fiction = Science-fiction
library3d-genre-fantasy = Fantasy
library3d-genre-horror = Horreur
library3d-genre-young-adult = Jeunes adultes
library3d-genre-childrens = Enfants
library3d-genre-poetry = Poésie
library3d-genre-drama = Théâtre
library3d-genre-comics = Bandes dessinées et romans graphiques
library3d-genre-manga = Manga
library3d-genre-biography-memoir = Biographies et mémoires
library3d-genre-history = Histoire
library3d-genre-science-technology = Sciences et techniques
library3d-genre-mind-health = Psychologie et santé
library3d-genre-philosophy-religion = Philosophie et religion
library3d-genre-society-politics = Société et politique
library3d-genre-business-money = Entreprise et finances
library3d-genre-arts-culture = Arts et culture
library3d-genre-travel-places = Voyages et géographie
library3d-genre-home-food-hobbies = Maison, cuisine et loisirs
library3d-genre-reference-learning = Référence et éducation
library3d-genre-other = Divers
library3d-genre-path = { $family } › { $genre }

library3d-short-mystery-thriller = Policier
library3d-short-myth-legend = Mythes
library3d-short-comics = BD
library3d-short-biography-memoir = Biographies
library3d-short-science-technology = Sciences
library3d-short-philosophy-religion = Philosophie
library3d-short-society-politics = Société
library3d-short-business-money = Entreprise
library3d-short-arts-culture = Arts
library3d-short-travel-places = Voyages
library3d-short-home-food-hobbies = Maison et loisirs
library3d-short-reference-learning = Référence
library3d-sign-reading-room = Salle de lecture
library3d-directory = Plan
library3d-floor = { $floor ->
    [0] Rez-de-chaussée
    [1] Premier étage
    [2] Deuxième étage
    [3] Troisième étage
    [4] Quatrième étage
    [5] Cinquième étage
    [6] Sixième étage
    [7] Septième étage
    [8] Huitième étage
    [9] Neuvième étage
    [10] Dixième étage
   *[other] Étage { $floor }
}
library3d-directory-books = { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] deux étages
    [3] trois étages
    [4] quatre étages
    [5] cinq étages
    [6] six étages
    [7] sept étages
    [8] huit étages
    [9] neuf étages
    [10] dix étages
   *[other] { $floors } étages
}
library3d-room = Salle { $number }
library3d-rooms = Salles { $span }
library3d-floor-reading-room = Salle de lecture { $span }
library3d-floor-reading-rooms = Salles de lecture { $span }
library3d-floor-rooms-reading-room = { $rooms } · salle de lecture { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · salles de lecture { $span }
library3d-directory-reading-room = Salle de lecture
library3d-directory-reading-rooms = Salles de lecture

library3d-tier-nook = Coin lecture
library3d-tier-home = Bibliothèque familiale
library3d-tier-gallery = Bibliothèque galerie
library3d-tier-hall = Grande salle
library3d-tier-grew = Votre bibliothèque est devenue trop grande pour { $from ->
    [nook] le coin lecture
    [home] la bibliothèque familiale
    [gallery] la bibliothèque galerie
   *[hall] la grande salle
}. Bienvenue dans { $to ->
    [nook] votre coin lecture
    [home] votre bibliothèque familiale
    [gallery] la bibliothèque galerie
   *[hall] la grande salle
}.
library3d-tier-shrank = Votre bibliothèque tient maintenant dans un espace plus petit. Bienvenue dans { $to ->
    [nook] votre coin lecture
    [home] votre bibliothèque familiale
    [gallery] la bibliothèque galerie
   *[hall] la grande salle
}.

library3d-enter = Entrer dans la bibliothèque 3D
library3d-enter-tip = Entrer dans la bibliothèque 3D : promenez-vous entre vos étagères · { $shortcut }
library3d-empty-tip = Ajoutez des livres pour remplir votre bibliothèque
library3d-enter-description = Ouvre la bibliothèque 3D : promenez-vous parmi vos livres, sur leurs rayons.
library3d-books = { $count ->
    [one] { $shown } livre
    [many] { $shown } livres
   *[other] { $shown } livres
}
library3d-opening = Ouverture de votre bibliothèque…
library3d-failed-title = Impossible d’ouvrir la bibliothèque 3D
library3d-failed-renderer = La carte graphique de cet ordinateur n’a pas pu l’afficher. Tous vos livres sont dans la bibliothèque.
library3d-failed-load = Impossible de charger les livres de cette bibliothèque. Tous vos livres sont dans la bibliothèque.
library3d-screen = Bibliothèque 3D
library3d-back = Retour à la bibliothèque
library3d-back-label = Bibliothèque
library3d-entered = Bibliothèque 3D, { $tier }, { $books }. Les touches fléchées passent d’un livre à l’autre et d’un rayon à l’autre. La touche L indique où vous êtes. La touche Échap ramène à la bibliothèque.
library3d-entered-card = Bibliothèque 3D, { $tier }, { $books }. Une carte s’affiche sur la bibliothèque : la touche Retour ou Échap la ferme. Ensuite, les touches fléchées passent d’un livre à l’autre et d’un rayon à l’autre, et la touche Échap ramène à la bibliothèque.
library3d-entered-question = Bibliothèque 3D, { $tier }, { $books }. Une question s’affiche sur la bibliothèque. { $question } La touche Tab mène aux réponses. La touche Échap signifie { $answer }.
library3d-card-closed = La carte est fermée. La touche Échap ramène à la bibliothèque.
library3d-card-closed-next = La carte est fermée. Une autre carte s’affiche : la touche Échap la ferme.
library3d-card-closed-book = La carte est fermée. La touche Échap remet le livre en place.
library3d-key-return = { $system ->
    [mac] Retour
   *[other] Entrée
}
library3d-key-esc = Échap

library3d-search = Rechercher
library3d-show-controls = Afficher les commandes
library3d-got-it = J’ai compris
library3d-controls-title = Parcourez votre bibliothèque
library3d-controls-walk = pour marcher
library3d-controls-look = Déplacez la souris pour regarder
library3d-controls-take = Cliquez sur un livre pour le sortir
library3d-controls-search = pour rechercher
library3d-controls-note = Les touches fléchées passent d’un livre à l’autre et d’un rayon à l’autre, les touches Page précédente et Page suivante d’une salle à l’autre, et la touche L indique où vous êtes. Appuyez sur Maj pour marcher plus vite, sur Espace pour sauter, sur C pour vous accroupir, sur V pour vous mettre sur la pointe des pieds et sur Échap pour libérer le pointeur.
library3d-controls-again-before = Appuyez sur
library3d-controls-again-after = pour revoir ces commandes
library3d-settings-moving = Les touches W A S D servent à marcher, Maj à marcher plus vite et Espace à sauter. Les touches fléchées passent d’un livre à l’autre et d’un rayon à l’autre, et les touches Page précédente et Page suivante d’une salle à l’autre. La touche C permet de vous accroupir devant les rayons bas et la touche V de vous mettre sur la pointe des pieds pour les rayons hauts, jusqu’à ce que vous marchiez à nouveau.

library3d-search-placeholder = Rechercher un titre, un auteur ou une série
library3d-search-hint = { $system ->
    [mac] Titres, auteurs et séries · ↑ ↓ pour se déplacer · Retour pour aller au livre · Échap pour fermer
   *[other] Titres, auteurs et séries · ↑ ↓ pour se déplacer · Entrée pour aller au livre · Échap pour fermer
}
library3d-put-back-hint = Échap ou une touche de déplacement
library3d-details = Informations
library3d-put-back = Remettre en place
library3d-panel-name = { $title }, par { $authors }
library3d-row-series = Série
library3d-row-year = Année
library3d-row-pages = Pages
library3d-row-status = Statut

library3d-walk-book = livre
library3d-walk-shelf = rayon
library3d-walk-take-out = sortir
library3d-walk-where = où suis-je
library3d-walk-library = bibliothèque
library3d-place-run = Rangée { $number }
library3d-place-room = Salle { $number }
library3d-place-upper-bay = travée supérieure { $letter }
library3d-place-bay = travée { $letter }
library3d-place-shelf = rayon { $number }
library3d-place-book = livre { $number } sur { $of }
library3d-by = , par { $authors }
library3d-spoken-place = { $place } : { $title }
library3d-spoken-place-by = { $place } : { $title }, par { $authors }
library3d-edge-top = Rayon du haut.
library3d-edge-bottom = Rayon du bas.
library3d-edge-shelf-end = Fin du rayon.
library3d-edge-run-end = Fin de la rangée.
library3d-edge-room-end = Fin de la salle.
library3d-edge-first-run = Première rangée.
library3d-edge-first-room = Première salle.
library3d-edge-last-run = Dernière rangée.
library3d-edge-last-room = Dernière salle.
library3d-edge-one-room = Cette bibliothèque n’a qu’une salle.
library3d-arrival = { $place } : { $genres }
library3d-arrival-reading-room = { $place } : Salle de lecture

library3d-tier-automatic = Automatique · { $tier }
library3d-tier-line = { $books } · Automatique choisit { $tier ->
    [nook] le coin lecture
    [home] la bibliothèque familiale
    [gallery] la bibliothèque galerie
   *[hall] la grande salle
}
library3d-materials-ask = Télécharger le bois, le plâtre et le mobilier de votre bibliothèque ? En attendant, elle affiche des surfaces unies.
library3d-materials-downloading = Téléchargement des matériaux · { $bytes }
library3d-materials-downloading-left = Téléchargement des matériaux · { $bytes } · { $left }
library3d-materials-not-now = Pas maintenant
library3d-materials-download = Télécharger
library3d-materials-retry = Réessayer
library3d-materials-stop = Arrêter
