## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Ajouter
# The status while the app adds the books.
import-adding-books = Ajout des livres
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Ajout du livre { $current } sur { $total }
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Conversion du livre { $current } sur { $total } en EPUB 3
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Envoi du livre { $current } sur { $total }
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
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
# A comic archive without a page image.
import-no-pages = Fichier « { $name } » ignoré : il ne contient aucune image de page.
# The reason is a sentence of the importer.
import-failed = Échec de l’ajout de « { $name } » : { $reason }
import-more-failed = Autres échecs : { $count }.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = la bibliothèque

### The overlay of a drop.

import-drop-accepted = { -brand-name } ajoute les fichiers EPUB, MOBI, AZW3, PDF et OEB et les bandes dessinées CBZ, CB7 et CBT, et convertit les fichiers MOBI, AZW3, PDF et OEB en EPUB 3.
import-drop-unsaved = Enregistrez ou annulez d’abord vos modifications
import-drop-no-library = Ouvrez une bibliothèque pour ajouter des livres
import-drop-no-library-note = Créez d’abord une bibliothèque ou importez-en une depuis calibre.
import-drop-cant-add = { -brand-name } ne peut pas ajouter ces fichiers
import-drop-cant-add-books = { $system ->
    [mac] Ce Mac ne peut pas ajouter de livres
   *[other] Cet ordinateur ne peut pas ajouter de livres
}
# The name is the name of the other device.
import-drop-needs-admin = L’ajout de livres nécessite le niveau Admin sur { $name }.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Déposez pour ajouter { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
} à « { $library } »
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] { $count } fichier est ignoré.
    [many] { $count } fichiers sont ignorés.
   *[other] { $count } fichiers sont ignorés.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } lit les informations du fichier.
    [many] { -brand-name } lit les informations des fichiers.
   *[other] { -brand-name } lit les informations des fichiers.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } lit les informations du fichier et le convertit de { $formats } en EPUB 3.
    [many] { -brand-name } lit les informations des fichiers et convertit les fichiers { $formats } en EPUB 3.
   *[other] { -brand-name } lit les informations des fichiers et convertit les fichiers { $formats } en EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } et { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Ignoré
import-drop-folder = Dossier
import-drop-file = Fichier
# The files after the first rows of the list: "and 7 more".
import-drop-more = et { $count } de plus

### Import from calibre.

import-title = Importer depuis calibre
import-subtitle = { -brand-name } copie votre bibliothèque calibre une seule fois. calibre reste exactement tel quel.
# The labels of the fields.
import-field-source = Bibliothèque calibre
import-field-into = Importer dans
import-field-keeps = Ce qui est importé
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = Ce qui est importé : { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Titres, auteurs, séries et étiquettes
import-keep-files = Fichiers des livres et couvertures
import-keep-ids = ID des livres et identifiants
import-keep-ratings = Évaluations et avis
import-keep-kobo = Données de lecture Kobo
import-keep-goodreads = Étagères et dates Goodreads
import-keep-converted = MOBI, AZW3 et PDF convertis en EPUB 3
import-choose = Choisir…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Choisir une autre bibliothèque calibre…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = La bibliothèque calibre actuelle : { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } dans { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. La nouvelle bibliothèque s’appelle maintenant « { $name } ».
# The button of the folder dialog.
import-choose-prompt = Choisir
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = Analyse de la bibliothèque…
import-new-library = Une nouvelle bibliothèque
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = Importer dans une nouvelle bibliothèque
import-name-placeholder = Nom de la bibliothèque
# A library without books, in the list of the libraries.
import-empty = Vide
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, vide
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } sur { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Identifiants
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Livres
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Recherche des livres que « { $library } » contient…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] « { $library } » a tous les livres de cette bibliothèque calibre.
    [one] { $new } livre n’est pas encore dans « { $library } ».
    [many] { $new } livres ne sont pas encore dans « { $library } ».
   *[other] { $new } livres ne sont pas encore dans « { $library } ».
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Cochez un livre à la fin de la liste pour en importer une autre copie.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Déjà dans « { $library } » · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = La durée s’affiche une fois la bibliothèque choisie.
import-keep-using = Vous pouvez continuer à utiliser { -brand-name } pendant l’importation. Les livres apparaissent au fur et à mesure de leur arrivée.
import-cancel = Annuler
# The status while the app starts the import.
import-starting = Démarrage de l’importation
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = La fenêtre affiche maintenant la bibliothèque qui reçoit les livres.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Choisissez le dossier de votre bibliothèque calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } ne peut ouvrir qu’un dossier que vous choisissez. Le Finder s’ouvre à { $default }.
   *[other] { -brand-name } ne peut ouvrir qu’un dossier que vous choisissez. La fenêtre de choix du dossier s’ouvre à { $default }.
}
import-sandbox-button = Choisir la bibliothèque calibre…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = Importer depuis { $device }
# The item of the menu of "Add books".
import-device-menu = Importer depuis { $device }…
# The line under import-device-title on the welcome page.
import-device-welcome-line = Copie ses livres dans cette bibliothèque. La liseuse reste telle quelle.
import-device-subtitle = { -brand-name } copie les livres. La liseuse reste telle quelle.
# The label of the list.
import-device-books = Livres
# While the app reads the list of the books from the e-reader.
import-device-reading = Lecture de la liseuse…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] { $count } livre de la liseuse n’est pas dans « { $library } ».
    [many] { $count } livres de la liseuse ne sont pas dans « { $library } ».
   *[other] { $count } livres de la liseuse ne sont pas dans « { $library } ».
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] { $count } autre y est déjà.
    [many] { $count } autres y sont déjà.
   *[other] { $count } autres y sont déjà.
}
# The check box that ticks every book, or none.
import-device-all = Tous les livres
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $chosen } sur { $total } choisis
# The heading over the books that cannot come in, with their count.
import-device-cannot = Ces livres ne peuvent pas être importés · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = Protégé contre la copie
import-device-cloud = Seulement dans le cloud, pas sur la liseuse
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } ne lit pas les fichiers { $format }
import-device-gone = Son fichier n’est plus sur la liseuse
import-device-damaged = Son fichier est endommagé
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = lu à { $percent }
import-device-finished = terminé
import-device-not-opened = non ouvert
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = par { $author }. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = Votre progression, vos surlignages et vos notes arrivent avec une synchronisation.
import-device-sync-offer = Quand les livres sont là, { -brand-name } vous la propose.
# The sheet when the library has every book of the e-reader.
import-device-none = Tous les livres de { $device } sont déjà dans « { $library } ».
# The sheet when the e-reader has no book.
import-device-no-books = Il n’y a aucun livre sur { $device }.
import-device-cancel = Annuler
import-device-done = Terminé
# The title of the import in the sidebar while it runs.
import-device-running = Importation depuis { $device }
# The notice in the library while the import runs, under its bar.
import-device-note = Laissez { $device } branché. Vous pouvez lire pendant l’importation.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = Importation depuis { $device } terminée : { $books } dans « { $library } ».
import-device-imported-none = Aucun nouveau livre n’est arrivé de { $device }.
import-device-left-out = { $count ->
    [one] { $count } livre n’a pas été importé.
    [many] { $count } livres n’ont pas été importés.
   *[other] { $count } livres n’ont pas été importés.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = « { $title } » : protégé contre la copie
import-device-why-cloud = « { $title } » : seulement dans le cloud, pas sur la liseuse
import-device-why-format = « { $title } » : { -brand-name } ne lit pas les fichiers { $format }
import-device-why-gone = « { $title } » : son fichier n’est plus sur la liseuse
import-device-why-damaged = « { $title } » : le fichier est endommagé
import-device-more = { $count ->
    [one] { $count } autre livre n’a pas été importé.
    [many] { $count } autres livres n’ont pas été importés.
   *[other] { $count } autres livres n’ont pas été importés.
}
# The buttons of the notice.
import-device-show = Afficher les nouveaux livres
import-device-bring = Récupérer la progression et les surlignages…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = L’importation s’est arrêtée : la liseuse a été déconnectée.
import-device-stopped = L’importation s’est arrêtée.
import-device-connect-again = { $done } sur { $books } sont dans « { $library } ». Branchez la liseuse et importez de nouveau pour récupérer le reste.
import-device-again = { $done } sur { $books } sont dans « { $library } ». Importez de nouveau pour récupérer le reste.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Importer depuis Goodreads
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Vos étagères, évaluations, avis et dates de lecture, depuis un export Goodreads.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = Sur goodreads.com, ouvrez { $books }, puis { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Cliquez sur { $button }. Quand l’export est prêt, téléchargez-le.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Choisissez le fichier ici. Il s’appelle { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Seuls les livres déjà présents dans « { $library } » changent.
import-goodreads-notice-note = Vous voyez d’abord chaque modification. Les avis sont importés en entier, même les longs.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Choisir un fichier…
import-goodreads-prompt = Choisir
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } n’a pas pu lire ce fichier. Choisissez le fichier que donne Export Library.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = Ce fichier est trop volumineux pour une importation : { -brand-name } lit jusqu’à { $size } Mo. Rien n’a été importé. Divisez le fichier, puis importez chaque partie.
# The chosen file is not text.
import-goodreads-not-text = Ce fichier n’est pas un export de bibliothèque Goodreads : ce n’est pas un fichier texte. Choisissez le fichier obtenu avec Export Library.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = Lecture de l’export…
import-goodreads-reading-note = { -brand-name } recherche chaque livre de l’export dans « { $library } ».
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · cochez les modifications à importer. Rien ne change tant que vous n’importez pas.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = trouvé par ID Goodreads
import-goodreads-found-by-isbn = trouvé par ISBN
import-goodreads-found-by-title = trouvé par titre et auteur
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = L’avis complet, { $length } caractères. « { $library } » n’en a que les { $start } premiers : une synchronisation avec Goodreads n’en donne pas plus.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = Ces modifications sont importées ensemble.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] Importer { $count } modification
    [many] Importer { $count } modifications
   *[other] Importer { $count } modifications
}
# The button of the review while the app reads the export.
import-goodreads-import = Importer
# The button of the review while the import runs.
import-goodreads-importing = Importation…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = Non importés
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] { $count } livre de l’export
    [many] { $count } livres de l’export
   *[other] { $count } livres de l’export
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = Absent de « { $library } »
import-goodreads-several-books = Correspond à { $count } livres dans « { $library } »
import-goodreads-another-edition = Une autre édition de l’export correspond à ce livre
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] { $count } autre livre de l’export est identique dans « { $library } ».
    [many] { $count } autres livres de l’export sont identiques dans « { $library } ».
   *[other] { $count } autres livres de l’export sont identiques dans « { $library } ».
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Rien à importer
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] L’autre livre de l’export est identique dans « { $library } ».
    [many] Les { $count } autres livres de l’export sont identiques dans « { $library } ».
   *[other] Les { $count } autres livres de l’export sont identiques dans « { $library } ».
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] Le livre de l’export est identique dans « { $library } ».
    [many] Les { $count } livres de l’export sont identiques dans « { $library } ».
   *[other] Les { $count } livres de l’export sont identiques dans « { $library } ».
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = Aucun livre de l’export n’est dans « { $library } ».
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Importation depuis Goodreads terminée
import-goodreads-done-changed = { $count ->
    [one] { $count } livre modifié dans « { $library } »
    [many] { $count } livres modifiés dans « { $library } »
   *[other] { $count } livres modifiés dans « { $library } »
}
import-goodreads-done-nothing = Rien n’a changé dans « { $library } ».
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· ces modifications n’ont pas été importées
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Non coché.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Modifications de { $count } livre importées depuis Goodreads.
    [many] Modifications de { $count } livres importées depuis Goodreads.
   *[other] Modifications de { $count } livres importées depuis Goodreads.
}
