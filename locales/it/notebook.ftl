## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Testo semplice
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Evidenziazioni.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Senza titolo
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , in { $title }

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Quaderno
# The tabs of the head.
notebook-tab-highlights = Evidenziazioni
notebook-tab-words = Le mie parole
# The placeholders of the search fields.
notebook-search-highlights = Cerca evidenziazioni e note
notebook-search-words = Cerca nelle mie parole
notebook-export = Esporta
notebook-exported = Esportato.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = “{ $file }” esportato.
notebook-show-in-folder = { $system ->
    [mac] Mostra nel Finder
    [windows] Mostra in Esplora file
   *[other] Mostra nella cartella
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = File “{ $file }” salvato in { $folder }.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Apertura del selettore di file in { $folder }…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = Il file non è stato salvato. Scegli un’altra cartella, poi riprova.
notebook-copy-all-highlights = Copia tutto
notebook-open-book = Apri libro
# The status while the app opens the book.
notebook-opening-book = Apertura del libro
notebook-not-offline = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] 1 evidenziazione
    [many] { $highlights } di evidenziazioni
   *[other] { $highlights } evidenziazioni
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 evidenziazione
    [many] { $highlights } di evidenziazioni
   *[other] { $highlights } evidenziazioni
} · { $notes ->
    [one] 1 nota
    [many] { $notes } di note
   *[other] { $notes } note
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = { $count ->
    [one] Tutte 1
    [many] Tutte e { $count }
   *[other] Tutte e { $count }
}
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] questo Mac
   *[other] questo computer
}
notebook-from-a-kobo = un Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] Queste evidenziazioni provengono da { $from }. La copia su questo Mac è un’altra edizione e non contiene il loro testo, quindi non hanno né pagina né contesto. Restano nel Quaderno e sul dispositivo.
   *[other] Queste evidenziazioni provengono da { $from }. La copia su questo computer è un’altra edizione e non contiene il loro testo, quindi non hanno né pagina né contesto. Restano nel Quaderno e sul dispositivo.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = Queste evidenziazioni vengono da un Tolino. Il file notes.txt non indica una posizione nel libro e il loro testo evidenziato non compare esattamente una volta nel libro, quindi non hanno né pagina né contesto. Restano nel Quaderno.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] 1 corrispondenza
    [many] { $count } di corrispondenze
   *[other] { $count } corrispondenze
}
notebook-no-hits = Nessuna evidenziazione o nota contiene “{ $query }”.
notebook-no-highlights-yet = Ancora nessuna evidenziazione. Evidenzia nel lettore o sincronizza un dispositivo.
notebook-loading = Caricamento…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = Evidenziazione in { $colour }
notebook-highlight-spoken-page = Evidenziazione in { $colour }, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Nota: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = pagina { $page }
notebook-page-estimated-spoken = circa pagina { $page }
notebook-percent-spoken = posizione: circa { $percent }%
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Freccia su e freccia giù passano da un’evidenziazione all’altra e A capo porta alle sue azioni.
# The first words of a long highlight, in the names of its actions.
notebook-highlight-start = { $start }…
# The name of an action of a highlight for a screen reader: the label of its button, then
# the start of the highlight. "Add note: “The log book lay open on…”".
notebook-highlight-action = { $action }: “{ $highlight }”
# An item of an Export menu: the name of a format, and the dots of an item that opens a file
# chooser: "Markdown…".
notebook-export-format = { $format }…
# The heading and the name of the Export menu of the Highlights tab of a book and of the
# reader (design/quire/BookHighlightsExport.dc.html): "Export 14 highlights".
notebook-export-count = { $count ->
    [one] Esporta 1 evidenziazione
    [many] Esporta { $count } di evidenziazioni
   *[other] Esporta { $count } evidenziazioni
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Colore: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Colore
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Maiuscole+Tab porta ad Apri nel Quaderno, Esporta e Copia tutto.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] 1 parola
    [many] { $count } di parole
   *[other] { $count } parole
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] 1 parola
    [many] { $count } di parole
   *[other] { $count } parole
} · tutte le biblioteche
notebook-all-books = Tutti i libri
notebook-words-loading = Caricamento…
notebook-no-words-yet = Ancora nessuna parola
notebook-no-words-help = Tieni premuta una parola nel lettore per cercarla, poi salvala in Le mie parole.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Tieni premuta una parola nel lettore per cercarla, poi salvala in Le mie parole. Le parole salvate su un Kobo o un Kindle arrivano con una sincronizzazione: rivedi Dispositivo → { -brand-name } nella pagina Sincronizzazione.
notebook-go-to-sync = Vai a Sincronizzazione
notebook-no-words-hold = Nessuna parola contiene “{ $query }”.
notebook-words-order = Prima le più recenti · fai clic su una parola per vederne la voce completa
notebook-copy-all-words = Copia tutto
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] Nessuna voce nei dizionari su questo Mac.
   *[other] Nessuna voce nei dizionari su questo computer.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = Nessun dizionario è pronto. Scaricane uno in Impostazioni › Lettura › Cerca.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Rimuovi
    [one] Rimuovi
    [many] Rimuovi { $count } di parole
   *[other] Rimuovi { $count } parole
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Rimuovi { $word }
    [one] Rimuovi { $word }
    [many] Rimuovi { $count } di parole di { $word }
   *[other] Rimuovi { $count } parole di { $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab porta a { $remove }.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] Hai rimosso { $word } da Le mie parole.
    [many] Hai rimosso { $count } di parole di { $word } da Le mie parole.
   *[other] Hai rimosso { $count } parole di { $word } da Le mie parole.
}
