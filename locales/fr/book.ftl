## The page of a book (design/quire/Book*.dc.html).

## The reading status, the first action, and the kind of a book: crates/ryn-api/src/book.rs
## and comic.rs. The library, the book page, the filter, and the sync show them.

book-status-to-read = À lire
book-status-next-up = À suivre
book-status-reading = En cours
book-status-read = Lu
book-status-did-not-finish = Abandonné
# The first button of the book page.
book-action-read = Lire
book-action-continue = Continuer la lecture
# The first button of a book read to its end (100 %). The reader opens at the start of the book.
book-action-read-again = Relire
book-action-read-privately = Lire en privé
book-action-open = Ouvrir
# The kinds of book in the filter of the library.
book-kind-ebooks = Livres numériques
book-kind-comics = Bandes dessinées

## The tab Accessibility (design/quire/BookAccessibility.dc.html,
## design/quire/BookAccessibilityNone.dc.html). The statements follow the compact display
## statements of the W3C "Accessibility Metadata Display Guide for Digital Publications
## 2.1" (Final Community Group Report, 22 December 2025) and its EPUB techniques. A
## translation follows the localization of the guide for its language.

# The label of the tab.
book-accessibility-tab = Accessibilité
# The line at the top of the tab.
book-accessibility-lead = Ce que l’éditeur de ce fichier de livre déclare sur son accessibilité.
# The tab while the metadata loads.
book-accessibility-loading = Chargement…
# A group or a statement without metadata.
book-accessibility-no-information = Aucune information disponible

## The titles of the groups.

book-accessibility-ways-of-reading = Modes de lecture
book-accessibility-conformance = Conformité
book-accessibility-navigation = Navigation
book-accessibility-rich-content = Contenu enrichi
book-accessibility-hazards = Dangers
book-accessibility-summary = Résumé de l’accessibilité
book-accessibility-legal = Considérations juridiques
book-accessibility-additional = Informations complémentaires sur l’accessibilité
# The heading of the technical part of Conformance.
book-accessibility-conformance-details = Informations détaillées sur la conformité

## Ways of reading.

book-accessibility-visual-modifiable = L’apparence peut être modifiée
book-accessibility-visual-unmodifiable = L’apparence ne peut pas être modifiée
book-accessibility-visual-unknown = Aucune information disponible sur la possibilité de modifier l’apparence
book-accessibility-nonvisual-readable = Lisible en lecture à voix haute ou en braille dynamique
book-accessibility-nonvisual-not-fully = Pas entièrement lisible en lecture à voix haute ou en braille dynamique
book-accessibility-nonvisual-none = Non lisible en lecture à voix haute ou en braille dynamique
book-accessibility-nonvisual-unknown = Aucune information disponible sur la lecture non visuelle
book-accessibility-alt-text = Contient des textes alternatifs
book-accessibility-audio-synchronized = Audio préenregistré synchronisé avec le texte
book-accessibility-audio-only = Audio préenregistré uniquement
book-accessibility-audio-clips = Extraits audio préenregistrés

## Conformance. $epub is the version of EPUB Accessibility (1.0 or 1.1), $wcag the version of
## WCAG (2.0, 2.1, or 2.2), and $level the level (A, AA, or AAA).

book-accessibility-conformance-a = Cette publication respecte les normes minimales d’accessibilité
book-accessibility-conformance-aa = Cette publication respecte les normes d’accessibilité reconnues
book-accessibility-conformance-aaa = Cette publication dépasse les normes d’accessibilité reconnues
book-accessibility-conformance-unknown = La conformité de cette publication aux normes d’accessibilité reconnues ne peut pas être déterminée
book-accessibility-certifier = La publication a été certifiée par { $certifier }
book-accessibility-credential = Accréditation du certificateur : { $credential }
book-accessibility-claim = Cette publication déclare respecter EPUB Accessibility { $epub } WCAG { $wcag } niveau { $level }
book-accessibility-certified-on = La publication a été certifiée le { $date }
# A link that opens the report of the certifier in the browser.
book-accessibility-report = Pour en savoir plus, consultez le rapport du certificateur

## Navigation.

book-accessibility-toc = Table des matières
book-accessibility-index = Index
book-accessibility-headings = Titres de section
book-accessibility-page-navigation = Aller à la page

## Rich content.

book-accessibility-math-mathml = Mathématiques en MathML
book-accessibility-math-latex = Mathématiques en LaTeX
book-accessibility-math-described = Des descriptions textuelles des mathématiques sont fournies
book-accessibility-chemistry-mathml = Formules chimiques en MathML
book-accessibility-chemistry-latex = Formules chimiques en LaTeX
book-accessibility-extended-descriptions = Les images riches en informations ont des descriptions détaillées
book-accessibility-closed-captions = Les vidéos ont des sous-titres activables
book-accessibility-open-captions = Les vidéos ont des sous-titres incrustés
book-accessibility-transcript = Transcription(s) fournie(s)

## Hazards.

book-accessibility-hazards-none = Aucun danger
book-accessibility-hazards-unknown = La présence de dangers est inconnue
book-accessibility-flashing = Contenu clignotant
book-accessibility-motion = Simulation de mouvement
book-accessibility-sound = Sons
book-accessibility-flashing-unknown = Dangers liés au clignotement inconnus
book-accessibility-motion-unknown = Dangers liés à la simulation de mouvement inconnus
book-accessibility-sound-unknown = Dangers liés aux sons inconnus
book-accessibility-flashing-none = Aucun danger lié au clignotement
book-accessibility-motion-none = Aucun danger lié à la simulation de mouvement
book-accessibility-sound-none = Aucun danger lié aux sons

## Legal considerations.

book-accessibility-exemption = Déclare une exemption d’accessibilité dans certaines juridictions

## Additional accessibility information.

book-accessibility-page-breaks = Sauts de page inclus
book-accessibility-aria = Rôles ARIA inclus
book-accessibility-audio-descriptions = Audiodescriptions
book-accessibility-braille = Braille
book-accessibility-full-ruby = Annotations ruby complètes
book-accessibility-high-contrast-audio = Contraste élevé entre l’audio de premier plan et l’audio d’arrière-plan
book-accessibility-high-contrast-display = Contraste élevé entre le texte de premier plan et l’arrière-plan
book-accessibility-large-print = Gros caractères
book-accessibility-some-ruby = Quelques annotations ruby
book-accessibility-sign-language = Langue des signes
book-accessibility-tactile-graphics = Graphiques tactiles inclus
book-accessibility-tactile-objects = Objets 3D tactiles
book-accessibility-tts-hinting = Indications pour la synthèse vocale fournies

### The page of a book: crates/ryn-view/src/book/ and crates/ryn-ui/src/book/.

# The last two items of a list: "A, B and C". Other features join their lists with it.
book-list-and = { $rest } et { $last }
# The status while the app loads.
book-loading = Chargement…
# The back button.
book-back-library = Bibliothèque
# The back button for a screen reader: "Library" alone is the place of the sidebar too.
book-back-library-spoken = Retour à la bibliothèque
book-back-stats-spoken = Retour aux statistiques
# What a screen reader hears as the page of a book opens. "book" is the book in words:
# "The page of Middlemarch, by George Eliot, status Reading, 22 %".
book-page-spoken = Page du livre : { $book }
# The status of the book in book-page-spoken, with its word: "Walden, by Henry David
# Thoreau, status Next up".
book-page-spoken-status = { $book }, statut { $status }
# The first button of the page for a screen reader, with the title of the book: "Read Dune".
book-action-read-spoken = Lire « { $title } »
book-action-continue-spoken = Continuer la lecture de « { $title } »
book-action-read-privately-spoken = Lire « { $title } » en privé
book-action-open-spoken = Ouvrir « { $title } »
book-action-read-again-spoken = Relire « { $title } »
# What an author of the page does, for a screen reader.
book-author-description = Affiche les livres de cet auteur dans la bibliothèque
book-more-actions = Autres actions
# The name of the menu "More actions" of a book, for a screen reader. The Menu key on a
# book of the library opens it too.
book-more-menu-spoken = Autres actions pour « { $title } »
book-edit-details = Modifier les informations
# The description of the button Edit details of the page of a book for a screen reader: what
# the sheet edits, with the voice of the book.
book-edit-details-spoken-tip = Modifie le titre, les auteurs, la série, la couverture et les autres informations, ainsi que la voix qui lit le livre à voix haute.
book-cancel = Annuler
# A library without a name. It takes the place of $library in book-remove-title:
# "Remove “Middlemarch” from the library?".
book-the-library = la bibliothèque

### The head and the status.

# The line under the title of a book without an author, in place of the stored name "Unknown".
book-unknown-author = Auteur inconnu
# The stats under the title: "34% read", "~p. 196 of 880", "2 h 5 min time read",
# "about 3 h left".
book-stat-read = lu
book-stat-of = sur { $pages }
book-stat-time-read = de lecture
book-stat-left = restant
# A figure of the well for a screen reader, its value and its label in one: "27 h 35 min
# time read", "~p. 196 of 880".
book-stat-spoken = { $value } { $label }
book-about-hours = environ { $hours } h
book-about-minutes = environ { $minutes } min
# The place of a comic: "p. 12".
book-comic-page = p. { $page }
# The page of the reading place and the page count: "~p. 196 of 880".
book-page-of = { $page } sur { $pages }
# The tooltip of the estimated page of the well: the pages of a printed book, not the
# pages of the reader.
book-page-estimated-tip = Estimation des pages d’un livre imprimé
# The last fact under the title of a book that the app converted for reading: "MOBI, 2.1 MB ·
# read as EPUB 3". The file of the reader stays as it is.
book-read-as-epub = lu en EPUB 3
# The format and the size of the file of a book, a fact under its title: "MOBI, 2.1 MB".
# They are one fact, not a list.
book-file-format-size = { $format }, { $size }
book-status-button = Statut : { $status }
book-set-status = Définir le statut
# The name of the status button for a screen reader when the book has no status.
book-set-status-spoken = Définir le statut, Aucun statut
# What a screen reader hears once the book has no status any more.
book-said-no-status = Aucun statut
book-status-heading = Statut
# The second line of Read in the status menu: "Finished today, 9 Oct · progress to 100%". The
# status Read moves the progress of the book to 100 %.
book-finished-today = Terminé aujourd’hui, { $date } · progression à 100 %
# What the choice Read of the status menu does, for a screen reader: "Marks the book read,
# finished today, 9 Oct".
book-finished-today-spoken = Marque le livre comme lu, terminé aujourd’hui, { $date }
# The second line of Reading in the status menu of a book read to its end (100 %): Reading
# starts a new read, and the progress goes to 0 %. A read is one reading of a book (a noun).
# The status menu of a finished book with the day of its finish says book-reread-line.
book-reread-zero-line = Commence une nouvelle lecture · progression à 0 %
# What each other choice of the status menu means, for a screen reader.
book-status-to-read-spoken = Pour un livre que vous comptez lire un jour.
book-status-next-up-spoken = Pour le livre que vous lirez ensuite.
book-status-reading-spoken = Pour un livre que vous lisez en ce moment.
book-status-read-spoken = Pour un livre que vous avez terminé.
book-status-did-not-finish-spoken = Pour un livre que vous avez arrêté et ne comptez pas terminer.
book-no-status = Aucun statut
book-no-status-line = Le livre quitte tous les onglets de statut. La progression reste.
# The second line of Read in the status menu of a finished book: the day of its last
# finish, "Finished 12 Oct" (BookStatusReread.dc.html).
book-finished-on = Terminé le { $date }
# The second line of Reading in the status menu of a finished book, and its description
# for a screen reader: "Starts a new read. Your finish on 12 Oct stays."
book-reread-line = Commence une nouvelle lecture. La lecture terminée le { $date } reste.
# The toast after Reading of a finished book (BookReread.dc.html): "Started a new read of
# Middlemarch. Your finish on 12 Oct stays in Reading history."
book-reread-said = Nouvelle lecture de « { $title } » commencée. La lecture terminée le { $date } reste dans l’historique de lecture.
# The error toast of a change that showed at once and that the library did not store: the
# page shows the value from before the change again (BookRatingRefused.dc.html). `$title` is
# the book, `$reason` the error, for example "The book is not in this library."
book-rating-not-saved = L’évaluation de « { $title } » n’a pas été enregistrée. { $reason }
book-status-not-saved = Le statut de « { $title } » n’a pas été enregistré. { $reason }
book-shelf-on-not-saved = « { $title } » n’a pas été ajouté à l’étagère { $shelf }. { $reason }
book-shelf-off-not-saved = « { $title } » n’a pas été retiré de l’étagère { $shelf }. { $reason }
book-progress-not-saved = La progression de « { $title } » n’a pas été enregistrée. { $reason }
# The words under the stars.
book-your-rating-small = votre évaluation
book-your-rating = Votre évaluation
# The name of the stars for a screen reader.
book-your-rating-spoken = Votre évaluation
# The rating of the reading well for a screen reader: "Your rating: 4 of 5 stars". A
# press opens the Review tab on the stars.
book-well-rating-spoken = Votre évaluation : { $rating }
book-well-rating-description = Ouvre l’onglet Avis, où les touches fléchées définissent l’évaluation
# The description of the share read of the well ("22% read"), a button for a screen reader.
book-well-progress-description = Ouvre l’onglet Informations, où vous définissez la progression
book-clear-rating = Effacer l’évaluation
book-not-rated = Non évalué
# A rating: "3¼ of 5", "3½ of 5", "3¾ of 5", "4 of 5".
book-rating-half = { $stars }½ sur 5
book-rating-quarter = { $stars }¼ sur 5
book-rating-three-quarters = { $stars }¾ sur 5
book-rating-whole = { $stars } sur 5
# The line under the stars of the Review tab: which read of the book the rating rates.
# "Also the rating of your read finished 30 May 2019." while the book stays finished.
book-rating-of-read = Votre lecture terminée le { $date } reçoit aussi cette évaluation.
# The same line for a finished read without a date.
book-rating-of-last-read = C’est aussi l’évaluation de votre dernière lecture.
# The same line during a read, or for a book that the user moved from Read to another status.
book-rating-of-next-read = La prochaine lecture que vous terminerez recevra aussi cette évaluation.

### The "More actions" menu.

book-read-privately = Lire en privé
book-available-offline = Disponible hors ligne
book-offline-kept = { $system ->
    [mac] Conservé sur ce Mac
   *[other] Conservé sur cet ordinateur
}
book-offline-kept-size = { $system ->
    [mac] Conservé sur ce Mac · { $size }
   *[other] Conservé sur cet ordinateur · { $size }
}
book-offline-keeps = { $system ->
    [mac] Conserve une copie sur ce Mac
   *[other] Conserve une copie sur cet ordinateur
}
# The status while the app keeps the book offline.
book-keeping-offline = { $system ->
    [mac] Conservation du livre sur ce Mac
   *[other] Conservation du livre sur cet ordinateur
}
book-edit-details-menu = Modifier les informations…
book-fetch-metadata = Récupérer les informations
book-fetch-again = Récupérer à nouveau
book-fetch-metadata-line = Depuis Open Library et Google Books
# The status while the app fetches.
book-fetching-metadata = Récupération des informations
book-metadata-up-to-date = Les informations sont à jour ({ $sources }).
book-metadata-updated = Mis à jour : { $fields }.
# The name of a changed field in book-metadata-updated.
book-field-title = titre
book-field-authors = auteurs
book-field-series = série
book-field-publisher = éditeur
book-field-published = date de publication
book-field-language = langue
book-field-voice = voix
book-field-section = section
book-field-pages = pages
book-field-page-count = nombre de pages
book-field-genres = genres
book-field-tags = étiquettes
book-field-description = description
book-field-cover = couverture
# An identifier of the book: "isbn identifier".
book-field-identifier = identifiant { $scheme }
book-count-words = Compter les mots
# The status while the app counts.
book-counting-words = Comptage des mots
book-words-counted-toast = { $words } mots, environ { $pages } pages.
book-split = Diviser en livres…
book-split-line = Un nouveau livre pour chaque partie
# The item of the "…" menu after "Split into books…": the library shows with this book
# selected, and the selection bar says how to add the other books (many-merge-hint).
book-merge-with-others = Fusionner avec d’autres livres…
book-send = Envoyer vers l’appareil
book-send-again = Renvoyer vers l’appareil
# The description of "Send to device" for a screen reader: the device, and the format of the
# copy. "Options for this device" is the part of the Sync page of an e-reader with that
# title (sync-screen-options-for-this-device). The last one is for a device whose options
# have not loaded yet.
book-send-as-kepub = { $device }. Le livre est envoyé en KEPUB, le format de Kobo. « Options de cet appareil », sur la page Synchronisation, permet de le changer.
book-send-as-epub = { $device }. Le livre est envoyé en EPUB. « Options de cet appareil », sur la page Synchronisation, permet de le changer.
book-send-as-either = { $device }. Le livre est envoyé en KEPUB ou en EPUB, selon « Options de cet appareil », sur la page Synchronisation.
# The status while the app copies.
book-copying-to-device = Copie vers l’appareil
# $reason is a clause of the device code, without a full stop: "a Kindle does not read comics".
book-send-not-copied = Non copié : { $reason }. L’appareil n’a pas changé.
# The same when $reason ends a sentence: no second full stop.
book-send-not-copied-ended = Non copié : { $reason } L’appareil n’a pas changé.
book-send-already = Le livre est déjà sur l’appareil.
book-send-copied = Copié sur l’appareil. Éjectez l’appareil pour qu’il ajoute le livre.
# "Send progress to Goodreads" (BookMenuSendProgress.dc.html). $service is the name of the
# reading service.
book-send-progress = Envoyer la progression à { $service }
# The second line of "Send progress to …": the progress in the library, and the last
# progress sent with its date ("28 Nov").
book-send-progress-line = { $percent } % · dernier envoi : { $last } % le { $date }
book-send-progress-never = { $percent } % · jamais envoyée
# The second line of "Send progress to …" while it is disabled: the book was not on
# currently-reading on the service at the last sync.
book-send-progress-sync-first = Synchronisez d’abord le statut avec { $service }
# The status while the app sends the progress.
book-sending-progress = Envoi de la progression
book-progress-sent = Progression envoyée à { $service } : { $percent } %.
# A menu item. It shows the file of the book in its folder, in the file manager of the
# system: Finder on macOS, File Explorer on Windows. Linux has no one file manager, so its
# label names the folder.
book-show-in-finder = { $system ->
    [mac] Afficher dans le Finder
    [windows] Afficher dans l’Explorateur de fichiers
   *[other] Afficher dans le dossier
}
book-open-in = Ouvrir dans { $app }
book-open-in-default = Ouvrir dans l’app par défaut
# The second line of "Open in …": "The default app for EPUB files".
book-default-app-for = L’app par défaut pour les fichiers { $format }
book-default-app = L’app par défaut pour les fichiers de livre
book-remove-menu = Retirer de la bibliothèque…
# The items of "More actions" (BookMenu.dc.html). "Listen" opens the reader and listens
# from the reading place.
book-menu-listen = Écouter
book-menu-set-progress = Définir la progression…
book-menu-highlights = Surlignages
# The item of "More actions" that opens the sheet of the image of the review
# (design/quire/BookMenu.dc.html). Only a book with review text has it.
book-menu-share-review = Partager l’avis…
# The item of the rating of "More actions": "Your rating: 4 of 5", "Your rating: Not rated".
# "rating" is a text of book-rating-whole, book-rating-half, book-rating-quarter,
# book-rating-three-quarters, or book-not-rated. A screen
# reader also hears it once a choice of the rating submenu sets the rating.
book-menu-rating = Votre évaluation : { $rating }
# The second line of "Set progress…": "22% read · on the Details tab". "percent" is the
# share read with its sign: "22%".
book-menu-progress-line = { $percent } lu · dans l’onglet Informations
# The second line of "Highlights" of "More actions".
book-menu-highlights-line = { $count ->
    [0] Aucun pour l’instant · dans l’onglet Surlignages
    [one] { $count } surlignage · dans l’onglet Surlignages
    [many] { $count } surlignages · dans l’onglet Surlignages
   *[other] { $count } surlignages · dans l’onglet Surlignages
}
# The second line of "Remove from device" of "More actions": "Kobo Clara 2E · stays in the
# library".
book-menu-remove-device-line = { $device } · reste dans la bibliothèque
# The description of an item of "More actions" that opens a submenu (Status, Add to shelf,
# Your rating), for a screen reader: the keys of the submenu.
book-menu-submenu-keys = Flèche droite ouvre les choix. Flèche gauche ou Échap revient en arrière.
# The names of the submenus of "More actions", for a screen reader: "Status of Middlemarch".
book-menu-status-spoken = Statut de « { $title } »
book-menu-shelves-spoken = Étagères de « { $title } »
book-menu-rating-spoken = Votre évaluation de « { $title } »
# The heading of the rating submenu (BookMenuRating.dc.html).
book-menu-rating-heading = Votre évaluation
# A whole rating of the rating submenu: "5 stars", "1 star".
book-menu-stars = { $count ->
    [one] { $count } étoile
    [many] { $count } étoiles
   *[other] { $count } étoiles
}
book-menu-clear-rating = Effacer l’évaluation

### The alert of "Remove from library…".

book-remove-title = Retirer « { $title } » de « { $library } » ?
# The things that go with the book: "Its files, 3 highlights and your review go too."
book-remove-files = Ses fichiers
book-remove-highlights = { $count ->
    [one] { $count } surlignage
    [many] { $count } surlignages
   *[other] { $count } surlignages
}
book-remove-review = votre avis
book-remove-go-too = { $items } sont aussi retirés.
# The kind is the kind of the device: "Kobo".
book-remove-copy-stays = La copie sur votre { $kind } reste.
# The toast after "Remove book" offers Undo for 5 seconds, and longer while the pointer or
# the focus is on it. Then the removal goes to the backend.
book-remove-cant-undo = Après le retrait, la notification propose Annuler pendant quelques secondes. Ensuite, vous ne pourrez plus restaurer ce livre. Ses données quittent le disque quand vous libérez l’espace de la bibliothèque.
book-remove-button = Retirer le livre
# The held toast after "Remove book", with Undo and Dismiss. The alert already said what
# goes and that Undo is in the toast: this text says only which book went.
book-removed-title = Livre retiré : « { $title } ».

### The alerts of "Remove from device" (BookRemoveFromDevice.dc.html) and "Send to device
### again" (BookSendAgain.dc.html). Each alert tells what the device loses. Its default button
### runs the sync Device → Readwyn of the book first, then the action. The tag
### sync-notice-experimental shows over that button: the sync with an e-reader is
### experimental. The last button of each alert is book-cancel.

# "title" is the title of the book, "device" the name of the device: "Remove “Middlemarch”
# from Kobo Clara 2E?"
book-remove-device-title = Retirer « { $title } » de l’appareil { $device } ?
book-remove-device-text = L’appareil { $device } perd les surlignages, les notes et la progression de lecture de ce livre que { -brand-name } n’a pas encore. Pour les garder, lancez d’abord la synchronisation Appareil → { -brand-name }. Le livre reste dans votre bibliothèque.
book-remove-device-sync-first = Synchroniser d’abord, puis retirer
book-remove-device-now = Retirer sans synchroniser
book-send-again-title = Renvoyer « { $title } » vers l’appareil { $device } ?
book-send-again-text = La nouvelle copie remplace le livre sur l’appareil { $device }. L’appareil peut perdre les surlignages, les notes et la progression de lecture de ce livre que { -brand-name } n’a pas encore. Pour les garder, lancez d’abord la synchronisation Appareil → { -brand-name }.
book-send-again-sync-first = Synchroniser d’abord, puis envoyer
book-send-again-now = Envoyer sans synchroniser
# The status while the sync Device → Readwyn of the book runs, before the send or the removal.
book-syncing-from-device = Synchronisation depuis l’appareil
# The error if the sync before a send or a removal did not complete. Nothing went to the
# device and nothing left it. $reason is the message of the error of the sync.
book-sync-first-failed = La synchronisation Appareil → { -brand-name } n’a pas abouti, donc l’appareil { $device } n’a pas changé. { $reason }
# The reason of book-sync-first-failed if the device has a highlight or a note that the sync
# cannot bring to the library. "without syncing" is the other button of the alert:
# book-remove-device-now, book-send-again-now, or settings-ereaders-restore-now.
book-sync-first-highlights-unread = Certains surlignages ou notes sur l’appareil ne peuvent pas être lus ou sont trop longs pour être synchronisés. Pour continuer sans eux, réessayez sans synchroniser.

### The alert of "Send progress to …" (BookSendProgress.dc.html).

book-send-progress-title = Envoyer la progression à { $service } ?
book-send-progress-text = { -brand-name } envoie { $percent } % pour « { $title } ». Le { $date }, la dernière progression envoyée était de { $last } %. { $service } publie la progression dans votre fil d’actualité.
book-send-progress-text-first = { -brand-name } envoie { $percent } % pour « { $title } ». { $service } publie la progression dans votre fil d’actualité.
book-send-progress-button = Envoyer { $percent } %

### The Overview tab.

book-shelves = Étagères
book-shelves-menu = Étagères
# The group of the shelves of a page, for a screen reader.
book-shelves-of-book = Les étagères de ce livre
book-add-to-shelf = Ajouter à une étagère
# What a shelf of the page does, for a screen reader.
book-shelf-chip-description = Affiche les livres de cette étagère dans la bibliothèque
# The button under a long description: it shows the whole description, then hides it again.
book-description-more = Plus
book-description-less = Moins
book-shelf-add = Ajouter
# The description of the first shelf of the menu "Add to shelf", for a screen reader: the
# menu opens on its shelves, and the field of a new shelf and its button come after them.
# It names the key that reaches the field: End goes past it to Add.
book-shelves-menu-after = Après les étagères : Nouvelle étagère, un champ pour le nom d’une nouvelle étagère, puis Ajouter. Flèche bas après la dernière étagère mène au champ.
# What a screen reader hears once the book is on a shelf, or off it: "Added to Book club".
book-said-shelf-on = Ajouté à l’étagère « { $shelf } »
book-said-shelf-off = Retiré de l’étagère « { $shelf } »
# What a screen reader hears once a progress is stored: "Progress: 40 %".
book-said-progress = Progression : { $percent } %
book-reading-history = Historique de lecture
book-read-since = Depuis le { $date }
book-read-in-progress = Lecture en cours
book-read-finished = Terminé
book-read-abandoned = Abandonné
# The muted word after "Reading now" in Reading history, for a read that started after a
# finish (BookReread.dc.html).
book-read-new = Nouvelle lecture
book-words = { $count ->
    [one] { $count } mot
    [many] { $shown } mots
   *[other] { $shown } mots
}

### The tabs.

# The name of the row of tabs of the page, for a screen reader.
book-tabs-spoken = Sections du livre
book-tab-overview = Vue d’ensemble
book-tab-highlights = Surlignages
book-tab-review = Avis
book-tab-details = Informations

### The Highlights tab.

book-highlights-loading = Chargement…
book-no-highlights = Aucun surlignage pour l’instant. Surlignez dans le lecteur ou synchronisez un appareil.
book-copy-all = Tout copier
book-open-in-notebook = Ouvrir dans le Carnet
# What a screen reader says of the row of the only highlight of a list. "highlight" is the
# colour and the page: "Yellow highlight, page 3. Return goes to its actions."
book-highlight-one-keys = { $highlight }. Retour mène à ses actions.
# The chapter of the highlights that this copy of the book does not have.
book-not-in-copy = Introuvable dans cette copie
# The label of such a highlight: "From Kobo".
book-unplaced-from = Depuis { $source }
book-editing-note = Modification de la note
# The label above a highlight while the text around it shows.
book-in-context = En contexte
book-copy = Copier
# The message after a copy to the clipboard. What was copied is text: a highlight, all
# highlights, an identifier, or the words of My Words.
book-copied = Copié.
book-hide-context = Masquer le contexte
book-show-context = Afficher le contexte
book-show-in-book = Afficher dans le livre
book-edit-note = Modifier la note
book-add-note = Ajouter une note
book-note-placeholder = Écrire une note.
# The keys of the note editor: "Return saves · ⇧Return for a new line · …".
book-note-keys = { $save } enregistre · { $new_line } pour une nouvelle ligne · une note vide est supprimée
book-save-note = Enregistrer la note
# The status while the app saves the note.
book-saving-note = Enregistrement de la note
# What a screen reader hears once the note is saved, or once an empty note removed it.
book-note-saved = Note enregistrée.
book-note-removed = Note supprimée.
book-delete-highlight = Supprimer le surlignage
# The name of that button for a screen reader if the highlight has a note: the note goes too.
book-delete-highlight-and-note = Supprimer le surlignage et sa note
# The status while the app deletes the highlight.
book-deleting-highlight = Suppression du surlignage
book-highlight-deleted = Surlignage supprimé.
# The same after the delete of a highlight with a note.
book-highlight-and-note-deleted = Surlignage et note supprimés.
book-undo = Annuler
# The status while the app restores the highlight.
book-restoring-highlight = Restauration du surlignage

### The Review tab.

book-your-review = Votre avis
book-spoilers = Contient des spoilers
book-review-saving = Enregistrement…
book-review-saved = Enregistré pendant la saisie

## The image of a review (design/quire/BookReviewShare.dc.html,
## design/quire/BookReviewShareWide.dc.html).

# The button under the review on the Review tab that opens the sheet of the image.
book-share-review = Partager l’avis…
# The head of the sheet.
book-share-title = Partager votre avis
# The switch of the shape of the image in the sheet.
book-share-shape-spoken = Format de l’image
book-share-portrait = Portrait
book-share-wide = Paysage
# The picture of the card in the sheet, for a screen reader.
book-share-preview-spoken = Image de votre avis sur « { $title } »
book-share-copy = Copier l’image
book-share-save = Enregistrer l’image…
book-share-close = Fermer
# The toasts after "Copy image" and "Save as image…".
book-share-copied = Image copiée.
book-share-saved = Image enregistrée.
book-share-not-copied = L’image n’a pas été copiée. Réessayez.
# $reason is the message of the fault, or shared-choose-another-folder.
book-share-not-saved = L’image n’a pas été enregistrée. { $reason }
# The kicker of the card, above the title.
book-share-kicker = Avis
# The note at the top right of the card of a review with the flag "Contains spoilers".
book-share-spoilers = Contient des spoilers
# The foot of the card, for a book whose last read is finished: "Finished 30 May 2026".
book-share-finished = Terminé le { $date }
# The name that the save panel offers. "title" is the title of the book.
book-share-image-name = { $title } – avis.png
# The name for a book whose title has no character that a file name can hold.
book-share-image-name-untitled = Avis de lecture.png
book-sync-now = Synchroniser maintenant
# The notice of a review that goes to a reading service. The name is the name of the
# service.
book-review-goes-to = Sera envoyé à { $name } lors de la prochaine synchronisation { -brand-name } ⇄ { $name }.
book-review-sync-shows = La synchronisation affiche les deux avant de changer quoi que ce soit.
book-review-updated = Le { $date }, l’avis sur { $name } a été mis à jour pour la dernière fois. La synchronisation affiche les deux avant de changer quoi que ce soit.

### The Details tab.

book-your-reading = Votre lecture
book-row-progress = Progression
# The name of the progress field for a screen reader.
book-progress-spoken = Progression, en pourcentage
# The button that sets the progress.
book-set-progress = Définir
book-progress-note = Déplace votre position sans ouvrir le livre. Le lecteur s’ouvre au début de cette page.
book-progress-note-comic = Déplace votre position sans ouvrir la bande dessinée. Le lecteur s’ouvre à cette page.
# After book-progress-note. The device is the label of the device: "Kobo".
book-progress-note-device = Votre { $device } la reçoit lors de la prochaine synchronisation { -brand-name } → Appareil.
book-files = Fichiers
book-file-for-reading = Pour la lecture
# The label of the row of a file that the book did not convert: "Original" when the book also
# has a converted file, "File" when it has no converted file. "File" is also the label of a
# converted file that the reader does not open.
book-file-original = Original
book-file = Fichier
book-file-converted = Converti
book-file-converted-from = Converti depuis le fichier { $format }
book-file-on-device = Sur l’appareil
book-file-sent = · envoyé le { $date }
# The devices that hold the book: "On Kobo Libra 2".
book-on-devices = Sur { $devices }
# A button of the section "File". It shows the file of the book in its folder, as
# `book-show-in-finder`.
book-file-show-in-finder = { $system ->
    [mac] Afficher dans le Finder
    [windows] Afficher dans l’Explorateur de fichiers
   *[other] Afficher dans le dossier
}
# The line under the files of the Details tab: "Show in Finder" ("Show in folder") shows the
# copy of the app.
book-files-note = { -brand-name } conserve sa propre copie de chaque fichier. Votre fichier reste où il était.
book-remove-from-device = Retirer de l’appareil
# The name of the button of a file for a screen reader. "show" is a text of
# book-file-show-in-finder, "file" a label of the row (book-file-original,
# book-file-for-reading): "Show in folder: Original, EPUB".
book-file-show-spoken = { $show } : { $file }, { $format }
# The name of the button of a file when another file has the same label and format (two
# converted copies). "name" is the name of the line (book-file-converted-from or the name of
# the file): "Show in folder: File, EPUB 3, Converted from the PDF".
book-file-show-spoken-named = { $show } : { $file }, { $format }, { $name }
# The name of "Remove from device" for a screen reader: "Remove Meditations from Kobo
# Libra Colour (KEPUB)". "title" is the title of the book, "format" the format of the copy.
book-remove-copy-from-device-spoken = Retirer « { $title } » de l’appareil { $device } ({ $format })
# The status while the app removes the book from the device.
book-removing-from-device = Retrait du livre de l’appareil
book-removed-from-device = Livre retiré de l’appareil { $device }.
book-about-edition = À propos de cette édition
book-row-publisher = Éditeur
book-row-published = Date de publication
book-row-series = Série
book-row-language = Langue
book-row-pages = Pages
# The row of the reading direction of a comic.
book-row-reading = Sens de lecture
book-row-words = Mots
book-row-genres = Genres
book-row-tags = Étiquettes
book-row-section = Dans la bibliothèque 3D
book-row-details-from = Informations issues de
book-row-in-library = Dans la bibliothèque
# The value of a row of the Details tab when the book has no value (Publisher, Language,
# Genres, Tags). Edit details names an empty value with the same words (edit-not-set).
book-none = Non défini
# The note of the Genres row while the book has no genre and its tags give one:
# "from the tags: Science fiction".
book-genres-from-tags = d’après les étiquettes : { $genre }
book-count-again = Recompter
book-section-change = Changer…
# The name of Change… of the section, for a screen reader: the button alone said only
# "Change…".
book-section-change-spoken = Changer la section dans la bibliothèque 3D…
# A row of About this edition for a screen reader, its label and its value in one:
# "Genres: Classics, Fiction". "label" is a text of book-row-*.
book-fact-spoken = { $label } : { $value }
# The same with the note of the value: "Pages: ~880, from the word count".
book-fact-spoken-noted = { $label } : { $value }, { $note }
book-left-to-right = De gauche à droite
book-right-to-left = De droite à gauche
book-from-comicinfo = d’après ComicInfo.xml
# The notes of the values.
book-voice = voix : { $voice }
book-voice-chosen = voix : { $voice }, choisie par vous
# "source" is a text of edit-voice-from-*.
book-voice-from = voix : { $voice }, { $source }
# The note of the page count of a comic: the app counted the pages of its archive file.
book-pages-from-archive = d’après l’archive
book-pages-from-word-count = d’après le nombre de mots
book-words-counted = comptés le { $date }
# The note of the section of the 3D library when the app chose the section, not the user.
book-section-automatic = automatique
book-identifiers = Identifiants et sources
# The action of an identifier: "Open in Goodreads", or Copy without a link.
book-identifier-open = Ouvrir dans { $site }
book-identifier-copy = Copier
# The tooltip of the copy button of an identifier: "Copy ISBN".
book-copy-identifier = Copier { $label }
# The note of the row "Details from": "Open Library · fetched 3 Oct 2026". What the app
# fetched is the details of the book.
book-fetched = récupérées le { $date }
book-metadata-sources = Sources des métadonnées
# The value of the row "Details from" when the app never fetched the details of the book.
book-not-fetched = Pas encore récupérées
# The row "In the library": when the book came into the library, and how. "Since 12 Mar
# 2019 · imported from calibre, book 1207": $book is the number of the book in calibre.
book-since = Depuis le { $date }
book-origin-added = ajouté
book-origin-calibre = importé depuis calibre, livre { $book }
