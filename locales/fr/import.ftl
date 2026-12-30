import-add-prompt = Ajouter
import-adding-books = Ajout des livres
import-adding-progress = Ajout du livre { $current } sur { $total }
import-converting-progress = Conversion du livre { $current } sur { $total } en EPUB 3
import-uploading-progress = Envoi du livre { $current } sur { $total }
import-added = { $count ->
    [0] Aucun livre ajouté.
    [one] { $count } livre ajouté.
    [many] { $count } livres ajoutés.
   *[other] { $count } livres ajoutés.
}
import-added-to = { $count ->
    [0] Aucun livre ajouté.
    [one] { $count } livre ajouté à « { $library } ».
    [many] { $count } livres ajoutés à « { $library } ».
   *[other] { $count } livres ajoutés à « { $library } ».
}
import-files-skipped = { $count ->
    [one] { $count } fichier ignoré.
    [many] { $count } fichiers ignorés.
   *[other] { $count } fichiers ignorés.
}
import-already = Déjà dans la bibliothèque : { $count }.
import-no-pages = Fichier « { $name } » ignoré : il ne contient aucune image de page.
import-failed = Échec de l’ajout de « { $name } » : { $reason }
import-more-failed = Autres échecs : { $count }.
import-not-reviewed = { $count ->
    [one] { $count } fichier ressemble à un livre que vous avez et n’a donc pas été ajouté.
    [many] { $count } fichiers ressemblent à des livres que vous avez et n’ont donc pas été ajoutés.
   *[other] { $count } fichiers ressemblent à des livres que vous avez et n’ont donc pas été ajoutés.
}
import-the-library = la bibliothèque

import-drop-accepted = { -brand-name } ajoute les fichiers EPUB, MOBI, AZW3, PDF et OEB et les bandes dessinées CBZ, CB7 et CBT, et convertit les fichiers MOBI, AZW3, PDF et OEB en EPUB 3.
import-drop-unsaved = Enregistrez ou annulez d’abord vos modifications
import-drop-no-library = Ouvrez une bibliothèque pour ajouter des livres
import-drop-no-library-note = Créez d’abord une bibliothèque ou importez-en une depuis calibre.
import-drop-cant-add = { -brand-name } ne peut pas ajouter ces fichiers
import-drop-cant-add-books = { $system ->
    [mac] Ce Mac ne peut pas ajouter de livres
   *[other] Cet ordinateur ne peut pas ajouter de livres
}
import-drop-needs-admin = L’ajout de livres nécessite le niveau Admin sur { $name }.
import-drop-add = Déposez pour ajouter { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
} à « { $library } »
import-drop-skipped = { $count ->
    [one] { $count } fichier est ignoré.
    [many] { $count } fichiers sont ignorés.
   *[other] { $count } fichiers sont ignorés.
}
import-drop-details = { $files ->
    [one] { -brand-name } lit les informations du fichier.
    [many] { -brand-name } lit les informations des fichiers.
   *[other] { -brand-name } lit les informations des fichiers.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } lit les informations du fichier et le convertit de { $formats } en EPUB 3.
    [many] { -brand-name } lit les informations des fichiers et convertit les fichiers { $formats } en EPUB 3.
   *[other] { -brand-name } lit les informations des fichiers et convertit les fichiers { $formats } en EPUB 3.
}
import-drop-list-and = { $rest } et { $last }
import-drop-row-skipped = Ignoré
import-drop-folder = Dossier
import-drop-file = Fichier
import-drop-more = et { $count } de plus

import-title = Importer depuis calibre
import-subtitle = { -brand-name } copie votre bibliothèque calibre une seule fois. calibre reste exactement tel quel.
import-field-source = Bibliothèque calibre
import-field-into = Importer dans
import-field-keeps = Ce qui est importé
import-keeps-spoken = Ce qui est importé : { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Titres, auteurs, séries et étiquettes
import-keep-files = Fichiers des livres et couvertures
import-keep-ids = ID des livres et identifiants
import-keep-ratings = Évaluations et avis
import-keep-kobo = Données de lecture Kobo
import-keep-goodreads = Étagères et dates Goodreads
import-keep-converted = MOBI, AZW3 et PDF convertis en EPUB 3
import-choose = Choisir…
import-choose-name = Choisir une autre bibliothèque calibre…
import-choose-spoken = La bibliothèque calibre actuelle : { $folder }
import-scan-spoken = { $line } dans { $folder }
import-scan-renamed-spoken = { $found }. La nouvelle bibliothèque s’appelle maintenant « { $name } ».
import-choose-prompt = Choisir
import-reading = Analyse de la bibliothèque…
import-new-library = Une nouvelle bibliothèque
import-into-new-spoken = Importer dans une nouvelle bibliothèque
import-name-placeholder = Nom de la bibliothèque
import-empty = Vide
import-into-empty-spoken = { $name }, vide
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } sur { $count }
import-keep-identifiers = Identifiants
import-field-books = Livres
import-books-comparing = Recherche des livres que « { $library } » contient…
import-books-new = { $new ->
    [0] « { $library } » a tous les livres de cette bibliothèque calibre.
    [one] { $new } livre n’est pas encore dans « { $library } ».
    [many] { $new } livres ne sont pas encore dans « { $library } ».
   *[other] { $new } livres ne sont pas encore dans « { $library } ».
}
import-books-have-note = Cochez un livre à la fin de la liste pour en importer une autre copie.
import-books-have = Déjà dans « { $library } » · { $count }
import-time-after-choose = La durée s’affiche une fois la bibliothèque choisie.
import-keep-using = Vous pouvez continuer à utiliser { -brand-name } pendant l’importation. Les livres apparaissent au fur et à mesure de leur arrivée.
import-cancel = Annuler
import-starting = Démarrage de l’importation
import-window-shows-library = La fenêtre affiche maintenant la bibliothèque qui reçoit les livres.
import-sandbox-choose = Choisissez le dossier de votre bibliothèque calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } ne peut ouvrir qu’un dossier que vous choisissez. Le Finder s’ouvre à { $default }.
   *[other] { -brand-name } ne peut ouvrir qu’un dossier que vous choisissez. La fenêtre de choix du dossier s’ouvre à { $default }.
}
import-sandbox-button = Choisir la bibliothèque calibre…

import-device-title = Importer depuis { $device }
import-device-menu = Importer depuis { $device }…
import-device-welcome-line = Copie ses livres dans cette bibliothèque. La liseuse reste telle quelle.
import-device-subtitle = { -brand-name } copie les livres. La liseuse reste telle quelle.
import-device-books = Livres
import-device-reading = Lecture de la liseuse…
import-device-new = { $count ->
    [one] { $count } livre de la liseuse n’est pas dans « { $library } ».
    [many] { $count } livres de la liseuse ne sont pas dans « { $library } ».
   *[other] { $count } livres de la liseuse ne sont pas dans « { $library } ».
}
import-device-have = { $count ->
    [one] { $count } autre y est déjà.
    [many] { $count } autres y sont déjà.
   *[other] { $count } autres y sont déjà.
}
import-device-all = Tous les livres
import-device-chosen = { $chosen } sur { $total } choisis
import-device-cannot = Ces livres ne peuvent pas être importés · { $count }
import-device-protected = Protégé contre la copie
import-device-needs-password = Nécessite un mot de passe
import-device-cloud = Seulement dans le cloud, pas sur la liseuse
import-device-format = { -brand-name } ne lit pas les fichiers { $format }
import-device-gone = Son fichier n’est plus sur la liseuse
import-device-damaged = Son fichier est endommagé
import-device-read = lu à { $percent }
import-device-finished = terminé
import-device-not-opened = non ouvert
import-device-row-spoken = par { $author }. { $facts }
import-device-sync = Votre progression, vos surlignages et vos notes arrivent avec une synchronisation.
import-device-sync-offer = Quand les livres sont là, { -brand-name } vous la propose.
import-device-none = Tous les livres de { $device } sont déjà dans « { $library } ».
import-device-no-books = Il n’y a aucun livre sur { $device }.
import-device-cancel = Annuler
import-device-done = Terminé
import-device-running = Importation depuis { $device }
import-device-note = Laissez { $device } branché. Vous pouvez lire pendant l’importation.
import-device-imported = Importation depuis { $device } terminée : { $books } dans « { $library } ».
import-device-imported-none = Aucun nouveau livre n’est arrivé de { $device }.
import-device-left-out = { $count ->
    [one] { $count } livre n’a pas été importé.
    [many] { $count } livres n’ont pas été importés.
   *[other] { $count } livres n’ont pas été importés.
}
import-device-why-protected = « { $title } » : protégé contre la copie
import-device-why-needs-password = « { $title } » : nécessite un mot de passe
import-device-why-cloud = « { $title } » : seulement dans le cloud, pas sur la liseuse
import-device-why-format = « { $title } » : { -brand-name } ne lit pas les fichiers { $format }
import-device-why-gone = « { $title } » : son fichier n’est plus sur la liseuse
import-device-why-damaged = « { $title } » : le fichier est endommagé
import-device-more = { $count ->
    [one] { $count } autre livre n’a pas été importé.
    [many] { $count } autres livres n’ont pas été importés.
   *[other] { $count } autres livres n’ont pas été importés.
}
import-device-show = Afficher les nouveaux livres
import-device-bring = Récupérer la progression et les surlignages…
import-device-unplugged = L’importation s’est arrêtée : la liseuse a été déconnectée.
import-device-stopped = L’importation s’est arrêtée.
import-device-connect-again = { $done } sur { $books } sont dans « { $library } ». Branchez la liseuse et importez de nouveau pour récupérer le reste.
import-device-again = { $done } sur { $books } sont dans « { $library } ». Importez de nouveau pour récupérer le reste.

import-goodreads-title = Importer depuis Goodreads
import-goodreads-subtitle = Vos étagères, évaluations, avis et dates de lecture, depuis un export Goodreads.
import-goodreads-step-open = Sur goodreads.com, ouvrez { $books }, puis { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Cliquez sur { $button }. Quand l’export est prêt, téléchargez-le.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Choisissez le fichier ici. Il s’appelle { $file }.
import-goodreads-notice = Seuls les livres déjà présents dans « { $library } » changent.
import-goodreads-notice-note = Vous voyez d’abord chaque modification. Les avis sont importés en entier, même les longs.
import-goodreads-choose = Choisir un fichier…
import-goodreads-prompt = Choisir
import-goodreads-not-read = { -brand-name } n’a pas pu lire ce fichier. Choisissez le fichier que donne Export Library.
import-goodreads-too-large = Ce fichier est trop volumineux pour une importation : { -brand-name } lit jusqu’à { $size } Mo. Rien n’a été importé. Divisez le fichier, puis importez chaque partie.
import-goodreads-not-text = Ce fichier n’est pas un export de bibliothèque Goodreads : ce n’est pas un fichier texte. Choisissez le fichier obtenu avec Export Library.
import-goodreads-reading = Lecture de l’export…
import-goodreads-reading-note = { -brand-name } recherche chaque livre de l’export dans « { $library } ».
import-goodreads-review-subtitle = { $file } · cochez les modifications à importer. Rien ne change tant que vous n’importez pas.
import-goodreads-found-by-id = trouvé par ID Goodreads
import-goodreads-found-by-isbn = trouvé par ISBN
import-goodreads-found-by-title = trouvé par titre et auteur
import-goodreads-whole-review = L’avis complet, { $length } caractères. « { $library } » n’en a que les { $start } premiers : une synchronisation avec Goodreads n’en donne pas plus.
import-goodreads-linked = Ces modifications sont importées ensemble.
import-goodreads-import-changes = { $count ->
    [one] Importer { $count } modification
    [many] Importer { $count } modifications
   *[other] Importer { $count } modifications
}
import-goodreads-import = Importer
import-goodreads-importing = Importation…
import-goodreads-not-imported = Non importés
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] { $count } livre de l’export
    [many] { $count } livres de l’export
   *[other] { $count } livres de l’export
}
import-goodreads-not-in-library = Absent de « { $library } »
import-goodreads-several-books = Correspond à { $count } livres dans « { $library } »
import-goodreads-another-edition = Une autre édition de l’export correspond à ce livre
import-goodreads-same = { $count ->
    [one] { $count } autre livre de l’export est identique dans « { $library } ».
    [many] { $count } autres livres de l’export sont identiques dans « { $library } ».
   *[other] { $count } autres livres de l’export sont identiques dans « { $library } ».
}
import-goodreads-nothing = Rien à importer
import-goodreads-nothing-other-same = { $count ->
    [one] L’autre livre de l’export est identique dans « { $library } ».
    [many] Les { $count } autres livres de l’export sont identiques dans « { $library } ».
   *[other] Les { $count } autres livres de l’export sont identiques dans « { $library } ».
}
import-goodreads-nothing-all-same = { $count ->
    [one] Le livre de l’export est identique dans « { $library } ».
    [many] Les { $count } livres de l’export sont identiques dans « { $library } ».
   *[other] Les { $count } livres de l’export sont identiques dans « { $library } ».
}
import-goodreads-nothing-none = Aucun livre de l’export n’est dans « { $library } ».
import-goodreads-nothing-reasons = Aucun livre de l’export ne peut être importé dans « { $library } ». La liste en donne les raisons.
import-goodreads-done-title = Importation depuis Goodreads terminée
import-goodreads-done-changed = { $count ->
    [one] { $count } livre modifié dans « { $library } »
    [many] { $count } livres modifiés dans « { $library } »
   *[other] { $count } livres modifiés dans « { $library } »
}
import-goodreads-done-nothing = Rien n’a changé dans « { $library } ».
import-goodreads-done-didnt-come = { " " }· ces modifications n’ont pas été importées
import-goodreads-left-unticked = Non coché.
import-goodreads-state-imported = { $count ->
    [one] Modifications de { $count } livre importées depuis Goodreads.
    [many] Modifications de { $count } livres importées depuis Goodreads.
   *[other] Modifications de { $count } livres importées depuis Goodreads.
}
import-device-not-loaded = Impossible de charger les livres de l’appareil. { $reason }
import-goodreads-not-complete = L’importation depuis Goodreads ne s’est pas terminée. { $reason }
import-library-not-read = La bibliothèque calibre n’a pas été lue. { $reason }
import-not-compared = Les livres n’ont pas été comparés à la bibliothèque. { $reason }
import-not-started = L’importation n’a pas démarré. { $reason }
import-not-stopped = L’importation n’a pas été arrêtée. { $reason }
