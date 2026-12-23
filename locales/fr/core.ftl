## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = Le téléchargement s’est arrêté : { $reason }.
core-download-unreachable = { $system ->
    [mac] ce Mac n’a pas pu joindre le serveur
   *[other] cet ordinateur n’a pas pu joindre le serveur
}
core-download-busy = le serveur est occupé. Réessayez dans une minute
core-download-server-answered = le serveur n’a pas fourni le fichier. Réessayez plus tard
core-download-not-written = le fichier ne peut pas être écrit sur cet ordinateur
core-download-not-read = un fichier téléchargé ne peut pas être lu
core-download-not-kept = un fichier téléchargé ne peut pas être conservé
core-download-lost = la connexion a été perdue
core-download-too-large = { $what ->
    [icon] le serveur a envoyé plus de données que la taille de l’icône
    [materials] le serveur a envoyé plus de données que la taille des matériaux
    [font] le serveur a envoyé plus de données que la taille de la police
    [voice] le serveur a envoyé plus de données que la taille de la voix
   *[dictionary] le serveur a envoyé plus de données que la taille du dictionnaire
}
core-download-not-expected = Un fichier téléchargé n’est pas celui attendu. Réessayez de le télécharger.
core-download-cannot-start = Le téléchargement n’a pas pu démarrer. Quittez d’autres apps, puis réessayez.
core-icon-gone = Le serveur n’a plus cette icône. Mettez à jour { -brand-name }, puis réessayez.
core-materials-gone = Le serveur n’a plus ces matériaux. Mettez à jour { -brand-name }, puis réessayez.
core-script-font-gone = Le serveur n’a plus cette police. Mettez à jour { -brand-name }, puis réessayez.
core-voice-gone = Le serveur n’a plus cette voix. Mettez à jour { -brand-name }, puis réessayez.
core-dictionary-gone = Le serveur n’a plus ce dictionnaire. Mettez à jour { -brand-name }, puis réessayez.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = L’icône de cette couleur n’a pas pu être configurée. Réessayez.
core-icon-no-program = Une partie de { -brand-name } est manquante : l’icône de cette couleur ne peut donc pas être configurée. Réinstallez { -brand-name }.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = il a été interrompu
core-icon-of-the-app = La couleur { $accent } n’a pas d’icône à télécharger : c’est l’icône de l’app.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] Il n’y a pas de dictionnaire « { $name } » sur ce Mac. Choisissez un autre dictionnaire.
   *[other] Il n’y a pas de dictionnaire « { $name } » sur cet ordinateur. Choisissez un autre dictionnaire.
}
core-dictionary-no-download = { $system ->
    [mac] Le dictionnaire « { $name } » est sur ce Mac et n’a pas besoin d’être téléchargé.
   *[other] Le dictionnaire « { $name } » est sur cet ordinateur et n’a pas besoin d’être téléchargé.
}
core-dictionary-not-removed = Le dictionnaire « { $name } » n’a pas été retiré. Réessayez.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = Il n’y a pas de palier « { $id } ».
core-materials-not-removed = Les matériaux n’ont pas été retirés. Réessayez.
core-script-font-not-removed = La police n’a pas été retirée. Réessayez.

### The voices and Listen.

core-voice-not-found = Il n’y a pas de voix « { $voice } ». Choisissez une autre voix.
core-voice-language-needed = Une langue est nécessaire.
core-voice-other-language = La voix { $voice } ne prend pas en charge cette langue.
core-voices-not-removed = Les voix n’ont pas été retirées. Réessayez.
core-voice-did-not-load = La voix ne s’est pas chargée. Choisissez une autre voix.
core-voice-no-sample = La voix { $voice } n’a pas encore d’extrait.
core-voice-none-for-book = Aucune voix dans la langue du livre ne se trouve sur cet ordinateur.
core-audiobook-cannot-start = « Créer un livre audio » n’a pas pu démarrer. Quittez d’autres apps, puis réessayez.
core-audiobook-not-removed = Le livre audio n’a pas été retiré. Réessayez.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = ce n’est pas un fichier EPUB, MOBI, PDF, OEB ou de bande dessinée
core-file-does-not-read = le fichier est endommagé, ou ce n’est pas un livre complet
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = le fichier est protégé contre la copie, et { -brand-name } ne l’ouvre pas
core-file-changed-while-added = le fichier a changé pendant son ajout ; ajoutez de nouveau le fichier
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = impossible de lire le fichier : la lecture de ce fichier a échoué
# The book has a file of this format: "The book has a PDF file already."
core-format-already = Le livre a déjà un fichier { $format }.
core-no-book-file = « { $title } » n’a pas de fichier de livre
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = Le livre n’a pas de texte à compter. Son nombre de mots et son nombre de pages restent inchangés.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = Le livre n’est plus dans la bibliothèque. Choisissez un autre livre.
core-page-too-large = La page est trop grande pour être affichée : { $width } x { $height } pixels. Tournez la page pour continuer la lecture.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = La page est endommagée, ou ce n’est pas une image. Tournez la page pour continuer la lecture.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = La page est trop complexe pour être affichée. Tournez la page pour continuer la lecture.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = La page utilise des fichiers extérieurs à la bande dessinée : elle n’est donc pas affichée. Tournez la page pour continuer la lecture.
core-book-needs-title = Un livre doit avoir un titre.
core-cover-not-image = La couverture n’est pas une image JPEG, PNG ou GIF. Choisissez une autre image.
core-file-has-no-cover = Le fichier du livre n’a pas de couverture.
core-bookmark-too-long = Le texte du signet est trop long. Utilisez un texte plus court.

### Find better covers and Fetch missing details.

core-covers-select-books = Sélectionnez les livres pour lesquels rechercher des couvertures.
core-covers-wait = Attendez que les couvertures soient trouvées.
core-no-metadata-source = Il n’y a aucune source de métadonnées.
core-details-wait = Attendez que les informations soient trouvées.

### The access of the app to a folder.

core-no-access = macOS n’a pas autorisé l’accès de { -brand-name } au dossier { $folder }. Choisissez de nouveau le dossier.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name } n’a pas accès à { $folder }. Autorisez le dossier dans Réglages › Bibliothèques › Ligne de commande, puis réessayez.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name } ne peut pas lire l’identifiant de cette liseuse dans le fichier .readwyn/device-id. Une version plus récente de { -brand-name } l’a peut-être écrit, ou le fichier est endommagé. { -brand-name } conserve le fichier et n’écrit pas sur la liseuse. Mettez à jour { -brand-name }, ou supprimez le fichier pour que la liseuse devienne un nouvel appareil.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = Non lu
core-sync-state-reading = En cours
core-sync-state-finished = Terminé
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } h
core-sync-hours-minutes = { $hours } h { $minutes } min
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } s
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · lu le { $date }
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (produit { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = Aucune position dans la copie sur l’appareil ({ $reason }).
core-sync-progress-stays = La progression reste dans { -brand-name }. { $reason }
core-sync-no-epub = le livre n’a pas d’EPUB dans la bibliothèque
core-sync-no-highlights-kindle = les surlignages ne sont pas envoyés vers une liseuse Kindle
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = « { $title } » : impossible d’envoyer les surlignages vers l’appareil : { $reason }
core-sync-out-of-date = Cet aperçu n’est plus à jour. Ouvrez de nouveau la synchronisation.
core-sync-other-device = Un autre appareil est maintenant connecté. Ouvrez de nouveau la synchronisation.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
    [one] Votre Kobo ajoute encore le livre { $files }. Éjectez-le, laissez-le terminer, puis rebranchez-le.
    [many] Votre Kobo ajoute encore { $count } livres ({ $files }). Éjectez-le, laissez-le terminer, puis rebranchez-le.
   *[other] Votre Kobo ajoute encore { $count } livres ({ $files }). Éjectez-le, laissez-le terminer, puis rebranchez-le.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = Pas sur l’appareil. Envoyez-le d’abord depuis la page du livre.
core-sync-not-in-library = Pas dans cette bibliothèque.
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = Les mots de Mes mots sur l’appareil ne peuvent pas être lus : cette synchronisation les exclut. Le reste de la synchronisation continue.
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = Les surlignages sur l’appareil ne peuvent pas être lus : cette synchronisation les exclut. Le reste de la synchronisation continue.
core-sync-ratings-left-out = Les évaluations sur l’appareil ne peuvent pas être lues : cette synchronisation les exclut. Le reste de la synchronisation continue.
core-sync-collections-left-out = Les collections sur l’appareil ne peuvent pas être lues : cette synchronisation les exclut. Le reste de la synchronisation continue.
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = Les surlignages sur l’appareil ne peuvent pas être changés sans risque : cette synchronisation exclut leurs modifications. Le reste de la synchronisation continue.
core-sync-ratings-not-written = Les évaluations sur l’appareil ne peuvent pas être changées sans risque : cette synchronisation exclut leurs modifications. Le reste de la synchronisation continue.
core-sync-reading-not-written = La progression de lecture sur l’appareil ne peut pas être changée sans risque : cette synchronisation exclut ses modifications. Le reste de la synchronisation continue.
core-sync-collections-not-written = Les collections sur l’appareil ne peuvent pas être changées sans risque : cette synchronisation exclut leurs modifications. Le reste de la synchronisation continue.
core-sync-words-not-written = Les mots de Mes mots sur l’appareil ne peuvent pas être changés sans risque : cette synchronisation exclut leurs modifications. Le reste de la synchronisation continue.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = Un surlignage ou une note sur l’appareil est trop long pour être synchronisé : cette synchronisation l’exclut. Le reste de la synchronisation continue.
core-device-not-ejected = L’appareil n’a pas pu être éjecté. Patientez un instant, puis réessayez.
core-device-in-use = Impossible d’éjecter l’appareil : un autre programme l’utilise. Fermez ce programme, puis réessayez.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = L’appareil n’a pas pu être éjecté à temps. Réessayez.
core-device-unknown = Aucune bibliothèque ne connaît cet appareil.
# The name of a device that has no name.
core-device-name = Appareil
core-device-book-not-there = Ce livre n’est pas sur l’appareil. Synchronisez à nouveau pour voir les livres de l’appareil.
core-device-not-connected = L’appareil n’est pas connecté. Connectez-le, puis réessayez.
core-device-still-writing = { -brand-name } écrit encore sur l’appareil. Réessayez à la fin de la synchronisation.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = Aucune sauvegarde ne porte ce nom. Choisissez une autre sauvegarde.
core-backup-other-kind = Cette sauvegarde provient d’un autre type de liseuse. Choisissez une sauvegarde de cette liseuse.
core-backup-other-device = Cette sauvegarde provient d’une autre liseuse. Choisissez une sauvegarde de cette liseuse.
core-kindle-converter-failed = le convertisseur a échoué sur ce livre
core-kindle-no-comics = une liseuse Kindle ne lit pas les bandes dessinées
core-book-no-epub = le livre n’a pas de fichier EPUB
core-kindle-link-out = le dossier du livre sur l’appareil est un lien vers l’extérieur de l’appareil
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = une liseuse Tolino ne lit pas les bandes dessinées
core-tolino-no-file = une liseuse Tolino lit les formats EPUB, PDF et TXT, et le livre n’a pas de fichier EPUB ni PDF
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
    [one] Le texte marqué de { $count } surlignage n’apparaît pas exactement une fois dans le livre : le surlignage est donc importé sans position dans le livre.
    [many] Le texte marqué de { $count } surlignages n’apparaît pas exactement une fois dans le livre : les surlignages sont donc importés sans position dans le livre.
   *[other] Le texte marqué de { $count } surlignages n’apparaît pas exactement une fois dans le livre : les surlignages sont donc importés sans position dans le livre.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] { $count } entrée de notes.txt a une forme que { -brand-name } ne connaît pas : cette synchronisation l’ignore donc.
    [many] { $count } entrées de notes.txt ont une forme que { -brand-name } ne connaît pas : cette synchronisation les ignore donc.
   *[other] { $count } entrées de notes.txt ont une forme que { -brand-name } ne connaît pas : cette synchronisation les ignore donc.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = Le stockage d’une liseuse Tolino n’indique pas son modèle.
core-tolino-lacks-firmware = Cette liseuse Tolino n’écrit pas la version de son micrologiciel dans son stockage.
core-tolino-lacks-progress = Une liseuse Tolino conserve sa progression dans une base de données à l’intérieur de l’appareil, hors de portée d’un ordinateur.
core-tolino-lacks-status = Une liseuse Tolino conserve son statut de lecture à l’intérieur de l’appareil, hors de portée d’un ordinateur.
core-tolino-lacks-rating = Une liseuse Tolino ne conserve aucune évaluation accessible à un ordinateur.
core-tolino-lacks-time = Une liseuse Tolino ne conserve aucun temps de lecture accessible à un ordinateur.
core-tolino-lacks-colours = Le fichier notes.txt d’une liseuse Tolino n’a pas de couleurs. Les surlignages sont importés en jaune, et une couleur définie dans { -brand-name } reste.
core-tolino-lacks-deletions = Le fichier notes.txt ne fait que grandir : un surlignage que vous supprimez sur la liseuse Tolino reste dans le fichier, et donc aussi dans { -brand-name }.
core-tolino-lacks-highlights-to-device = Une liseuse Tolino conserve ses surlignages à l’intérieur de l’appareil. Un ordinateur ne peut lire que leur copie dans notes.txt.
core-tolino-lacks-words = Une liseuse Tolino ne conserve aucune liste de mots enregistrés accessible à un ordinateur.
core-tolino-lacks-collections = Une liseuse Tolino conserve ses collections à l’intérieur de l’appareil. Quand vous envoyez un livre d’une étagère, il va dans un dossier de l’étagère, et la liseuse crée une collection à partir de ce dossier.
core-tolino-lacks-collections-old = Une liseuse Tolino conserve ses collections à l’intérieur de l’appareil, et ce micrologiciel ne fait pas de collection à partir d’un dossier. Un livre que vous envoyez va dans le dossier Books.
core-tolino-lacks-collections-unknown = Une liseuse Tolino conserve ses collections à l’intérieur de l’appareil. Cette liseuse n’indique pas la version de son micrologiciel : un livre que vous envoyez va donc dans le dossier Books, où chaque micrologiciel le trouve.

### My Words on a device.

core-word-not-in-library = Son livre, « { $title } », n’est pas dans cette bibliothèque.
core-word-book-not-on-device = Son livre n’est pas sur l’appareil.
core-word-other-library = Son livre est dans une autre bibliothèque.
core-word-title-not-on-device = Son livre, « { $title } », n’est pas sur l’appareil.
core-word-no-book = Il n’a pas de livre dans { -brand-name }.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = Sans { $fields }
core-health-small-cover = La couverture fait { $height } pixels de haut
core-health-isbn = { $why ->
    [digit] L’ISBN { $isbn } a une clé de contrôle incorrecte
   *[length] L’ISBN { $isbn } n’a pas la bonne longueur
}
core-health-series-in-title = « { $part } » dans le titre
core-health-title-case = { $case ->
    [upper] Titre en majuscules
   *[lower] Titre en minuscules
}
core-health-author-case = { $case ->
    [upper] Auteur en majuscules : { $author }
   *[lower] Auteur en minuscules : { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
    [one] { $first } Et { $more } autre problème.
    [many] { $first } Et { $more } autres problèmes.
   *[other] { $first } Et { $more } autres problèmes.
}
core-health-drm = L’EPUB contient un fichier chiffré qui n’est pas une police
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = Les livres sélectionnés ont toutes les informations que Nettoyage prend en compte.
core-health-series-gap-one = { $series } : il manque le tome { $number }
core-health-series-gap = { $series } : il manque les tomes { $first }–{ $last }
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = Tome { $number } de « { $series } », tout comme « { $title } »
core-health-series-order = Le tome { $number } est paru en { $year }, avant le tome { $before } ({ $before_year })
core-health-spelling = « { $name } », aussi orthographié « { $main } »
core-health-epub-not-open = L’EPUB ne s’ouvre pas : le fichier est endommagé.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = Le fichier du livre est un lien, un tube ou un périphérique, pas un fichier. { -brand-name } ne le lit pas. Ajoutez de nouveau le livre à partir de son fichier.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Édition Open Library { $id }
core-health-same-text = Les textes des livres correspondent
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = Même série, même numéro et même volume
core-health-same-work = Œuvre Open Library { $id }
core-health-same-title = Même titre et même auteur
core-health-same-file = Même fichier
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, tome { $number }
core-health-changed-since-preview = « { $title } » a changé depuis l’aperçu. Ouvrez de nouveau la vérification.
core-health-title-needed = un livre doit avoir un titre

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = Ma bibliothèque
core-library-exists = Une bibliothèque nommée « { $name } » existe déjà.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = Une version plus récente de { -brand-name } a créé cette bibliothèque. Mettez à jour { -brand-name } pour l’ouvrir.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name } ne peut pas lire { $what ->
    [server] les réglages du serveur { -brand-name }
    [access] la liste des dossiers que readwyn-cli peut utiliser
    [tasks] la liste des tâches que { -brand-name } poursuit
    [connection] le fichier de la connexion à l’autre appareil
   *[other] un fichier de ses réglages
}. Ces données viennent peut-être d’une version plus récente de { -brand-name }, ou elles sont endommagées. { -brand-name } les laisse telles quelles.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name } peut maintenant lire { $what ->
    [server] les réglages du serveur { -brand-name }
    [access] la liste des dossiers que readwyn-cli peut utiliser
    [tasks] la liste des tâches que { -brand-name } poursuit
    [connection] le fichier de la connexion à l’autre appareil
   *[other] ce fichier
} : il ne réinitialise donc rien.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = Impossible de supprimer la seule bibliothèque. Créez d’abord une autre bibliothèque.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = La bibliothèque est supprimée, mais son dossier reste : { $folder }. Supprimez le dossier vous-même.
core-jobs-busy = La bibliothèque exécute une importation, une libération d’espace ou une recherche de couvertures ou d’informations. Attendez la fin de cette opération.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } a rencontré un problème inattendu. Relancez l’opération.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = livre { $book } : l’original reste sans EPUB 3 converti : { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
    [one] { $count } autre avertissement n’est pas affiché
    [many] { $count } autres avertissements ne sont pas affichés
   *[other] { $count } autres avertissements ne sont pas affichés
}
core-calibre-choose-folder = Choisissez le dossier de la bibliothèque calibre.
core-calibre-not-a-library = Le dossier { $folder } n’est pas une bibliothèque calibre : il ne contient pas de fichier metadata.db. Choisissez le dossier de votre bibliothèque calibre.
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = Bibliothèque calibre
core-import-stopped = L’importation s’est arrêtée avant la fin. Relancez-la.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = Les bibliothèques sont passées à un autre processus avant l’exécution de l’appel. Réessayez dans un instant.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = Les bibliothèques sont en cours de déplacement vers le serveur { -brand-name } ou depuis celui-ci. Réessayez dans un instant.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] Le dos n’est pas une image JPEG, PNG ou GIF. Choisissez une autre image.
   *[cover] La couverture n’est pas une image JPEG, PNG ou GIF. Choisissez une autre image.
}
core-image-too-large = { $what ->
    [spine] L’image du dos dépasse { $size } Mo. Choisissez une image moins volumineuse.
   *[cover] L’image de couverture dépasse { $size } Mo. Choisissez une image moins volumineuse.
}
core-no-device = Aucun appareil n’est connecté.
core-no-source-cover = Aucune source n’a de couverture pour ce livre.
core-source-no-cover = { $source } n’a pas de couverture pour ce livre.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = La source { $source } est occupée. Réessayez dans quelques minutes.
# The request did not reach the source.
core-source-unreachable = { -brand-name } n’a pas pu joindre { $source }. Vérifiez la connexion à Internet.
# The source answered with an error of its own.
core-source-failed = { $source } ne peut pas répondre pour l’instant. Réessayez plus tard.
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source } a donné une réponse que { -brand-name } n’a pas pu lire. Réessayez plus tard.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = La couverture de la source { $source } n’est pas une image que { -brand-name } peut utiliser. Choisissez une couverture d’une autre source.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source } ne connaît pas ce livre. Vérifiez le titre et l’auteur, ou essayez une autre source.
core-connect-account-first = Connectez d’abord votre compte { $service }.
# The request did not reach the service.
core-service-unreachable = { -brand-name } n’a pas pu joindre { $service }. Vérifiez la connexion à Internet.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = Le service { $service } est occupé. Réessayez dans quelques minutes.
# The service answered with an error of its own.
core-service-failed = { $service } ne peut pas répondre pour l’instant. Réessayez plus tard.
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service } a donné une réponse que { -brand-name } n’a pas pu lire. Réessayez plus tard.
core-service-another-book = Un autre livre de cette bibliothèque est déjà synchronisé avec ce livre sur { $service }.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } a refusé l’accès. Connectez de nouveau votre compte { $service }.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = Ajoutez d’abord une clé de développeur pour { $service } dans Réglages › Services de lecture.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = Saisissez la clé et le secret.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = Cette clé ou ce secret est trop long pour { $service }. Vérifiez les deux, puis enregistrez de nouveau.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } n’a pas accepté cette clé et ce secret. Vérifiez les deux, puis enregistrez de nouveau.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = La colonne « { $column } » manque : ce fichier n’est pas un export de bibliothèque Goodreads. Choisissez le fichier obtenu avec Export Library.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = Ce fichier n’est pas un export de bibliothèque Goodreads : ce n’est pas un fichier CSV. Choisissez le fichier obtenu avec Export Library.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = Ce fichier est trop volumineux pour une importation : { -brand-name } lit jusqu’à { $size } Mo et 100 000 livres. Rien n’a été importé. Divisez le fichier, puis importez chaque partie.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = Lors de la dernière synchronisation avec { $service }, ce livre n’était pas sur l’étagère « currently-reading ». Synchronisez d’abord son statut avec { $service }.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name } n’a pas pu utiliser le trousseau de ce Mac. Déverrouillez le trousseau, puis réessayez.
   *[other] { -brand-name } n’a pas pu utiliser le stockage sécurisé de cet ordinateur. Déverrouillez-le, puis réessayez.
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] Ce Mac
   *[other] Cet ordinateur
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name } ne peut pas ouvrir « { $name } ». Le fichier est endommagé, ou ce n’est pas un livre. Ouvrez une autre copie du livre.
core-open-gone = « { $name } » n’est plus là. Retrouvez le fichier, puis ouvrez-le de nouveau.
core-open-no-access = { -brand-name } n’a pas accès à « { $name } ». Choisissez de nouveau le fichier pour donner l’accès à { -brand-name }.
core-open-cannot-read = { -brand-name } ne peut pas lire « { $name } ». Copiez de nouveau le fichier, puis ouvrez la copie.
core-open-folder = « { $name } » est un dossier, pas un fichier de livre. Choisissez un fichier de livre.
core-open-not-a-book = « { $name } » n’est pas un fichier de livre. Choisissez un fichier de livre.
core-open-too-large = Le fichier « { $name } » est trop volumineux pour être ouvert : la limite est de { $size } Go.
core-reader-no-epub = « { $title } » n’a pas de fichier EPUB
core-narration-no-part = Cette partie de la narration n’est pas dans le livre. Écoutez à partir d’un autre endroit.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = L’audio de ce livre est endommagé : il ne peut donc pas être lu.

### Merge and split of books.

core-omnibus-comic = « { $title } » est une bande dessinée. Les bandes dessinées ne peuvent être ni fusionnées ni divisées.
core-omnibus-no-epub = « { $title } » n’a pas d’EPUB.
core-omnibus-two-books = Une fusion nécessite au moins deux livres.
core-omnibus-check-entry = Cochez une entrée pour commencer un nouveau livre.

### The fonts of the reader.

core-font-unreadable = { -brand-name } n’a pas pu lire ce fichier. Choisissez de nouveau le fichier de police.
core-font-damaged = Ce fichier de police est endommagé. Choisissez un autre fichier de police.
core-font-exists = { -brand-name } a déjà une police nommée « { $family } ».
core-font-too-many = { -brand-name } ne peut pas conserver plus de polices. Retirez d’abord une police.
core-font-not-kept = { -brand-name } n’a pas pu conserver la police. Réessayez.
core-font-not-removed = { -brand-name } n’a pas pu retirer la police. Réessayez.

### Smart shelves.

core-smart-shelf-exists = Une étagère porte déjà ce nom.
core-smart-needs-name = Une étagère intelligente doit avoir un nom.
core-smart-name-too-long = Le nom de l’étagère est trop long. Utilisez un nom plus court.
core-smart-rules-too-long = Ces règles sont trop longues. Retirez des règles.
core-smart-needs-rule = Une étagère intelligente doit avoir au moins une règle, et chaque règle doit être complète.
core-smart-gone = Cette étagère intelligente n’existe plus. Créez une nouvelle étagère intelligente.
core-smart-too-many = Cette bibliothèque a trop d’étagères intelligentes. Retirez d’abord une étagère intelligente.
core-smart-name-taken = Une étagère intelligente porte déjà ce nom.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = Le fichier du livre n’a pas d’image du dos.
core-spine-not-image = Le dos n’est pas une image JPEG, PNG, GIF, TIFF, WebP ou BMP. Choisissez une autre image.
core-word-none = Il n’y a aucun mot à enregistrer.
core-notebook-search-too-long = La recherche est trop longue : elle peut compter au plus { $max } caractères.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title } : { $reason }

### The accents of the voices of Listen.

core-accent-american = Américain
core-accent-brazilian = Brésilien
core-accent-british = Britannique
core-accent-british-scottish = Britannique · Écossais
core-accent-chinese = Chinois
core-accent-czech = Tchèque
core-accent-dutch = Néerlandais
core-accent-finnish = Finnois
core-accent-flemish = Flamand
core-accent-french = Français
core-accent-german = Allemand
core-accent-italian = Italien
core-accent-polish = Polonais
core-accent-russian = Russe
core-accent-spanish = Espagnol

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name } n’a pas pu installer readwyn-cli. Réessayez, ou copiez la commande et exécutez-la dans Terminal.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli fait partie de { -brand-name }.app. Installez-le depuis l’app.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name } ne peut pas installer readwyn-cli lui-même. Copiez la commande et exécutez-la dans Terminal.
