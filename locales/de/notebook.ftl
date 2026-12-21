## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Reiner Text
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Markierungen.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Ohne Titel
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , in { $title }

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Notizbuch
# The tabs of the head.
notebook-tab-highlights = Markierungen
notebook-tab-words = Meine Wörter
# The placeholders of the search fields.
notebook-search-highlights = Markierungen und Notizen durchsuchen
notebook-search-words = Meine Wörter durchsuchen
notebook-export = Exportieren
notebook-exported = Exportiert.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = „{ $file }“ exportiert.
notebook-show-in-folder = { $system ->
    [mac] Im Finder anzeigen
    [windows] Im Datei-Explorer anzeigen
   *[other] Im Ordner anzeigen
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = „{ $file }“ in { $folder } gespeichert.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Dateiauswahl wird in { $folder } geöffnet …
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = Die Datei wurde nicht gespeichert. Wähle einen anderen Ordner und versuche es dann erneut.
notebook-copy-all-highlights = Alle kopieren
notebook-open-book = Buch öffnen
# The status while the app opens the book.
notebook-opening-book = Buch wird geöffnet
notebook-not-offline = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] 1 Markierung
   *[other] { $highlights } Markierungen
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 Markierung
   *[other] { $highlights } Markierungen
} · { $notes ->
    [one] 1 Notiz
   *[other] { $notes } Notizen
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = Alle { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] diesem Mac
   *[other] diesem Computer
}
notebook-from-a-kobo = einem Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] Diese Markierungen stammen von { $from }. Die Kopie auf diesem Mac ist eine andere Ausgabe und enthält ihren Text nicht, daher haben sie keine Seite und keinen Kontext. Sie bleiben im Notizbuch und auf dem Gerät.
   *[other] Diese Markierungen stammen von { $from }. Die Kopie auf diesem Computer ist eine andere Ausgabe und enthält ihren Text nicht, daher haben sie keine Seite und keinen Kontext. Sie bleiben im Notizbuch und auf dem Gerät.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = Diese Markierungen stammen von einem Tolino. Die Datei notes.txt nennt keine Stelle im Buch, und ihr markierter Text steht nicht genau einmal im Buch, daher haben sie keine Seite und keinen Kontext. Sie bleiben im Notizbuch.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] 1 Treffer
   *[other] { $count } Treffer
}
notebook-no-hits = Keine Markierungen oder Notizen enthalten „{ $query }“.
notebook-no-highlights-yet = Noch keine Markierungen. Markiere Text in der Leseansicht oder synchronisiere ein Gerät.
notebook-loading = Wird geladen …
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = Markierung in { $colour }
notebook-highlight-spoken-page = Markierung in { $colour }, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Notiz: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = Seite { $page }
notebook-page-estimated-spoken = etwa Seite { $page }
notebook-percent-spoken = bei etwa { $percent } %
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Die Pfeiltasten nach oben und unten führen von Markierung zu Markierung, und die Eingabetaste führt zu ihren Aktionen.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start } …
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }: „{ $highlight }“
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format } …
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
    [one] 1 Markierung exportieren
   *[other] { $count } Markierungen exportieren
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Farbe: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Farbe
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Umschalt+Tab führt zu „Im Notizbuch öffnen“, „Exportieren“ und „Alle kopieren“.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] 1 Wort
   *[other] { $count } Wörter
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] 1 Wort
   *[other] { $count } Wörter
} · alle Bibliotheken
notebook-all-books = Alle Bücher
notebook-words-loading = Wird geladen …
notebook-no-words-yet = Noch keine Wörter
notebook-no-words-help = Halte ein Wort in der Leseansicht gedrückt, um es nachzuschlagen, und speichere es dann in „Meine Wörter“.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Halte ein Wort in der Leseansicht gedrückt, um es nachzuschlagen, und speichere es dann in „Meine Wörter“. Wörter, die du auf einem Kobo oder einem Kindle speicherst, kommen mit einer Synchronisierung hinzu: Prüfe „Gerät → { -brand-name }“ in der Ansicht „Synchronisierung“.
notebook-go-to-sync = Zur Synchronisierung springen
notebook-no-words-hold = Keine Wörter enthalten „{ $query }“.
notebook-words-order = Neueste zuerst · klicke auf ein Wort, um seinen ganzen Eintrag zu sehen
notebook-copy-all-words = Alle kopieren
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] Kein Eintrag in den Wörterbüchern auf diesem Mac.
   *[other] Kein Eintrag in den Wörterbüchern auf diesem Computer.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = Kein Wörterbuch ist bereit. Lade eines unter „Einstellungen › Lesen › Nachschlagen“ herunter.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Entfernen
    [one] Entfernen
   *[other] { $count } Wörter entfernen
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Entfernen: { $word }
    [one] Entfernen: { $word }
   *[other] { $count } Wörter entfernen: { $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab führt zu „{ $remove }“.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] { $word } aus „Meine Wörter“ entfernt.
   *[other] { $count } Wörter zu { $word } aus „Meine Wörter“ entfernt.
}
