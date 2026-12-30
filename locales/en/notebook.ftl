## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Plain text
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Highlights.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Untitled
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , in { $title }

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Notebook
# The tabs of the head.
notebook-tab-highlights = Highlights
notebook-tab-words = My Words
# The placeholders of the search fields.
notebook-search-highlights = Search highlights and notes
notebook-search-words = Search my words
notebook-export = Export
notebook-exported = Exported.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = Exported “{ $file }”.
notebook-show-in-folder = { $system ->
    [mac] Show in Finder
    [windows] Show in File Explorer
   *[other] Show in folder
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = Saved “{ $file }” in { $folder }.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Opening the file chooser in { $folder }…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = The file was not saved. Choose another folder, then try again.
notebook-copy-all-highlights = Copy all
notebook-open-book = Open book
# The status while the app opens the book.
notebook-opening-book = Opening the book
notebook-not-offline = This book is not available offline. It opens when its library is back.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] 1 highlight
   *[other] { $highlights } highlights
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 highlight
   *[other] { $highlights } highlights
} · { $notes ->
    [one] 1 note
   *[other] { $notes } notes
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = All { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] this Mac
   *[other] this computer
}
# $maker is Kobo, or Tolino for a Tolino that Kobo made.
notebook-from-a-kobo = a { $maker }
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] These highlights came from { $from }. The copy on this Mac is another edition and does not have their text, so they have no page and no context. They stay in the Notebook and on the device.
   *[other] These highlights came from { $from }. The copy on this computer is another edition and does not have their text, so they have no page and no context. They stay in the Notebook and on the device.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = These highlights came from a Tolino. The file notes.txt gives no place in the book, and their marked text is not in the book once, so they have no page and no context. They stay in the Notebook.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] 1 match
   *[other] { $count } matches
}
notebook-no-hits = No highlights or notes hold “{ $query }”.
notebook-no-highlights-yet = No highlights yet. Highlight in the reader, or sync a device.
notebook-loading = Loading…
# The Notebook whose books with highlights did not load (design/quire/NotebookNotLoaded.dc.html).
# The reason is under the title, and the button is under the reason.
notebook-highlights-not-loaded = The highlights did not load
notebook-try-again = Try again
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = { $colour } highlight
notebook-highlight-spoken-page = { $colour } highlight, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Note: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = page { $page }
notebook-page-estimated-spoken = about page { $page }
notebook-percent-spoken = at about { $percent }%
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Up and Down arrows go from highlight to highlight, and Return goes to its actions.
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
    [one] Export 1 highlight
   *[other] Export { $count } highlights
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Colour: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Colour
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Shift+Tab goes to Open in Notebook, Export, and Copy all.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] 1 word
   *[other] { $count } words
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] 1 word
   *[other] { $count } words
} · every library
notebook-all-books = All books
notebook-words-loading = Loading…
# My Words whose first load failed (design/quire/NotebookWordsNotLoaded.dc.html). The reason and
# notebook-try-again are under it.
notebook-words-not-loaded = The words did not load
notebook-no-words-yet = No words yet
notebook-no-words-help = Hold a word in the reader to look it up, then save it to My Words.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Hold a word in the reader to look it up, then save it to My Words. Words saved on a Kobo or a Kindle come in with a sync: review Device → { -brand-name } on the Sync page.
notebook-go-to-sync = Go to Sync
notebook-no-words-hold = No words hold “{ $query }”.
notebook-words-order = Newest first · click a word to see its full entry
notebook-copy-all-words = Copy all
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] No entry in the dictionaries on this Mac.
   *[other] No entry in the dictionaries on this computer.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = No dictionary is ready. Download one in Settings › Reading › Look up.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Remove
    [one] Remove
   *[other] Remove { $count } words
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Remove { $word }
    [one] Remove { $word }
   *[other] Remove { $count } words of { $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab goes to { $remove }.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] Removed { $word } from My Words.
   *[other] Removed { $count } words of { $word } from My Words.
}
# The error of the export of the Notebook.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
notebook-not-exported = The highlights were not exported. { $reason }
# The error if the user listens to a word of the Notebook.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
notebook-word-not-spoken = The word was not spoken. { $reason }
# The error of the words of the Notebook.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
notebook-words-not-loaded-reason = The words did not load. { $reason }
