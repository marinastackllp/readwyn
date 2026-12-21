## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Platte tekst
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Markeringen.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Zonder titel
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , in { $title }

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Notitieboek
# The tabs of the head.
notebook-tab-highlights = Markeringen
notebook-tab-words = Mijn woorden
# The placeholders of the search fields.
notebook-search-highlights = Zoek in markeringen en notities
notebook-search-words = Zoek in mijn woorden
notebook-export = Exporteer
notebook-exported = Geëxporteerd.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = ‘{ $file }’ geëxporteerd.
notebook-show-in-folder = { $system ->
    [mac] Toon in Finder
    [windows] Toon in Verkenner
   *[other] Toon in map
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = ‘{ $file }’ bewaard in { $folder }.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Het venster om bestanden te kiezen wordt geopend in { $folder }…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = Het bestand is niet bewaard. Kies een andere map en probeer het opnieuw.
notebook-copy-all-highlights = Kopieer alles
notebook-open-book = Open boek
# The status while the app opens the book.
notebook-opening-book = Het boek wordt geopend
notebook-not-offline = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] 1 markering
   *[other] { $highlights } markeringen
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 markering
   *[other] { $highlights } markeringen
} · { $notes ->
    [one] 1 notitie
   *[other] { $notes } notities
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = Alle { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] deze Mac
   *[other] deze computer
}
notebook-from-a-kobo = een Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] Deze markeringen komen van { $from }. De kopie op deze Mac is een andere editie en heeft hun tekst niet, dus ze hebben geen pagina en geen context. Ze blijven in het Notitieboek en op het apparaat.
   *[other] Deze markeringen komen van { $from }. De kopie op deze computer is een andere editie en heeft hun tekst niet, dus ze hebben geen pagina en geen context. Ze blijven in het Notitieboek en op het apparaat.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = Deze markeringen komen van een Tolino. Het bestand notes.txt geeft geen plek in het boek, en hun gemarkeerde tekst staat niet precies één keer in het boek, dus ze hebben geen pagina en geen context. Ze blijven in het Notitieboek.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] 1 resultaat
   *[other] { $count } resultaten
}
notebook-no-hits = Geen markering of notitie bevat ‘{ $query }’.
notebook-no-highlights-yet = Nog geen markeringen. Markeer in de leesweergave of synchroniseer een apparaat.
notebook-loading = Laden…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = Markering ({ $colour })
notebook-highlight-spoken-page = Markering ({ $colour }), { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Notitie: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = pagina { $page }
notebook-page-estimated-spoken = ongeveer pagina { $page }
notebook-percent-spoken = bij ongeveer { $percent }%
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Met de pijltoetsen omhoog en omlaag ga je van markering naar markering, en met de Return-toets naar de acties ervan.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }: ‘{ $highlight }’
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
    [one] Exporteer 1 markering
   *[other] Exporteer { $count } markeringen
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Kleur: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Kleur
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Met Shift+Tab ga je naar ‘Open in Notitieboek’, ‘Exporteer’ en ‘Kopieer alles’.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] 1 woord
   *[other] { $count } woorden
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] 1 woord
   *[other] { $count } woorden
} · alle bibliotheken
notebook-all-books = Alle boeken
notebook-words-loading = Laden…
notebook-no-words-yet = Nog geen woorden
notebook-no-words-help = Houd in de leesweergave een woord ingedrukt om het op te zoeken en bewaar het daarna in Mijn woorden.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Houd in de leesweergave een woord ingedrukt om het op te zoeken en bewaar het daarna in Mijn woorden. Woorden die op een Kobo of een Kindle zijn bewaard, komen binnen met een synchronisatie: controleer ‘Apparaat → { -brand-name }’ op de pagina Synchronisatie.
notebook-go-to-sync = Ga naar Synchronisatie
notebook-no-words-hold = Geen woord bevat ‘{ $query }’.
notebook-words-order = Nieuwste eerst · klik op een woord om het volledige item te zien
notebook-copy-all-words = Kopieer alles
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] Geen item in de woordenboeken op deze Mac.
   *[other] Geen item in de woordenboeken op deze computer.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = Er is geen woordenboek klaar voor gebruik. Download er een in Instellingen › Lezen › Opzoeken.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Haal weg
    [one] Haal weg
   *[other] Haal { $count } woorden weg
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Haal weg: { $word }
    [one] Haal weg: { $word }
   *[other] Haal { $count } woorden weg: { $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Met de Tab-toets ga je naar ‘{ $remove }’.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] { $word } weggehaald uit Mijn woorden.
   *[other] { $count } woorden van { $word } weggehaald uit Mijn woorden.
}
