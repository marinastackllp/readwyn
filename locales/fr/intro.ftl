## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = Rendre { -brand-name } facile à utiliser
intro-choices-lead = Activez ce qui vous aide. Chaque modification s’affiche aussitôt.
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = Texte plus grand dans l’app et dans les livres.
intro-easy-books = Les livres s’ouvrent dans une police claire, avec plus d’espace.
intro-stronger-contrast = Bords et lignes plus marqués, et une page en contraste élevé.
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = Des bords et des lignes plus marqués, et une page à fort contraste.
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = Pas d’enroulement de page, pas de glissements, et des fondus dans la bibliothèque 3D.
intro-shapes = Le statut de lecture et les erreurs affichent une forme ou un mot.
intro-same-choices = Réglages › Accessibilité propose les mêmes choix.
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = Passer l’introduction
intro-next = Suivant
intro-back = Retour
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = Retour · ←
intro-next-tip = Suivant · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = Commencer la lecture · →
intro-go-to-library-tip = Aller à ma bibliothèque · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = Introduction à { -brand-name }, { $place }
# The place of a slide: "3 of 6".
intro-place = { $place } sur { $total }
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence } { $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = Commencer la lecture
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = Aller à ma bibliothèque
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = Passer
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = Passer l’introduction

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = Rechercher un livre
intro-slide-search-sentence = Saisissez du texte dans « Rechercher » pour trouver un livre, ou parcourez vos livres avec les touches fléchées.
intro-slide-book-menu = La page d’un livre
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = Sur la page d’un livre, « Lire » l’ouvre, et le bouton « … » l’envoie vers votre liseuse.
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = Lire
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = Les touches fléchées tournent les pages, et « Aa » agrandit les mots.
intro-slide-go-back = Revenir
intro-slide-go-back-sentence = Le bouton Retour avec le titre du livre quitte le livre, et « Bibliothèque » affiche tous vos livres.
intro-slide-sync-review = Votre liseuse
intro-slide-sync-review-sentence = Branchez votre liseuse, puis vérifiez chaque modification avant que { -brand-name } la synchronise.
intro-slide-start = Commencer
intro-slide-start-sentence = Commencez par « Ajouter des livres », ou par « Importer depuis calibre » pour copier votre bibliothèque calibre.

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = Lire
intro-picture-send = Envoyer vers l’appareil
intro-picture-private = Lire en privé
intro-picture-edit = Modifier les informations…
intro-picture-size = Taille
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = Bibliothèque
intro-picture-notebook = Carnet
intro-picture-review = Vérifier les modifications
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = Ajout · Surlignage
intro-picture-reading-place = Position de lecture : 34 %
intro-picture-update-progress = Mise à jour · Progression 18 % → 22 %
intro-picture-welcome = Bienvenue dans { -brand-name }
intro-picture-add-books = Ajouter des livres
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = Fichiers EPUB, MOBI, AZW3, PDF et OEB, et bandes dessinées CBZ, CB7 et CBT.
intro-picture-import = Importer depuis calibre
intro-picture-import-line = Copiez votre bibliothèque calibre une seule fois.
