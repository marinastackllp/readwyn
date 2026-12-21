## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Texte brut
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Surlignages.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Sans titre
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , dans « { $title } »

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Carnet
# The tabs of the head.
notebook-tab-highlights = Surlignages
notebook-tab-words = Mes mots
# The placeholders of the search fields.
notebook-search-highlights = Rechercher surlignages et notes
notebook-search-words = Rechercher dans mes mots
notebook-export = Exporter
notebook-exported = Exporté.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = « { $file } » exporté.
notebook-show-in-folder = { $system ->
    [mac] Afficher dans le Finder
    [windows] Afficher dans l’Explorateur de fichiers
   *[other] Afficher dans le dossier
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = Fichier « { $file } » enregistré dans { $folder }.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Ouverture du sélecteur de fichiers dans { $folder }…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = Le fichier n’a pas été enregistré. Choisissez un autre dossier, puis réessayez.
notebook-copy-all-highlights = Tout copier
notebook-open-book = Ouvrir le livre
# The status while the app opens the book.
notebook-opening-book = Ouverture du livre
notebook-not-offline = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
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
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = Tous { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] ce Mac
   *[other] cet ordinateur
}
notebook-from-a-kobo = une liseuse Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] Ces surlignages ont été synchronisés depuis { $from }. La copie sur ce Mac est une autre édition et ne contient pas leur texte : ils n’ont donc ni page ni contexte. Ils restent dans le Carnet et sur l’appareil.
   *[other] Ces surlignages ont été synchronisés depuis { $from }. La copie sur cet ordinateur est une autre édition et ne contient pas leur texte : ils n’ont donc ni page ni contexte. Ils restent dans le Carnet et sur l’appareil.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = Ces surlignages viennent d’une liseuse Tolino. Le fichier notes.txt ne donne aucune position dans le livre, et leur texte marqué n’apparaît pas exactement une fois dans le livre : ils n’ont donc ni page ni contexte. Ils restent dans le Carnet.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] { $count } résultat
    [many] { $count } résultats
   *[other] { $count } résultats
}
notebook-no-hits = Aucun surlignage ni aucune note ne contient « { $query } ».
notebook-no-highlights-yet = Aucun surlignage pour l’instant. Surlignez dans le lecteur, ou synchronisez un appareil.
notebook-loading = Chargement…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = Surlignage { $colour }
notebook-highlight-spoken-page = Surlignage { $colour }, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Note : { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = page { $page }
notebook-page-estimated-spoken = vers la page { $page }
notebook-percent-spoken = à environ { $percent } %
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Flèche haut et Flèche bas passent d’un surlignage à l’autre, et Retour mène à ses actions.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action } : « { $highlight } »
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
    [one] Exporter { $count } surlignage
    [many] Exporter { $count } surlignages
   *[other] Exporter { $count } surlignages
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Couleur : { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Couleur
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Maj+Tab mène à Ouvrir dans le Carnet, Exporter et Tout copier.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] { $count } mot
    [many] { $count } mots
   *[other] { $count } mots
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] { $count } mot
    [many] { $count } mots
   *[other] { $count } mots
} · toutes les bibliothèques
notebook-all-books = Tous les livres
notebook-words-loading = Chargement…
notebook-no-words-yet = Aucun mot pour l’instant
notebook-no-words-help = Maintenez un mot dans le lecteur pour le chercher, puis enregistrez-le dans Mes mots.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Maintenez un mot dans le lecteur pour le chercher, puis enregistrez-le dans Mes mots. Les mots enregistrés sur votre Kobo ou votre Kindle arrivent avec une synchronisation : vérifiez Appareil → { -brand-name } sur la page Synchronisation.
notebook-go-to-sync = Aller à la synchronisation
notebook-no-words-hold = Aucun mot ne contient « { $query } ».
notebook-words-order = Les plus récents d’abord · cliquez sur un mot pour voir son entrée complète
notebook-copy-all-words = Tout copier
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = dans « { $title } »
notebook-no-entry = { $system ->
    [mac] Aucune entrée dans les dictionnaires de ce Mac.
   *[other] Aucune entrée dans les dictionnaires de cet ordinateur.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = Aucun dictionnaire n’est prêt. Téléchargez-en un dans Réglages › Lecture › Chercher.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Retirer
    [one] Retirer
    [many] Retirer { $count } mots
   *[other] Retirer { $count } mots
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Retirer le mot { $word }
    [one] Retirer le mot { $word }
    [many] Retirer { $count } mots de « { $word } »
   *[other] Retirer { $count } mots de « { $word } »
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab mène au bouton { $remove }.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] Mot { $word } retiré de Mes mots.
    [many] { $count } mots de « { $word } » retirés de Mes mots.
   *[other] { $count } mots de « { $word } » retirés de Mes mots.
}
