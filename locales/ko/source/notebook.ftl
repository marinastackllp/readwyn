notebook-format-markdown = Markdown
notebook-format-plain-text = Plain text
notebook-export-file = { $title } - Highlights.{ $extension }
notebook-untitled = Untitled
notebook-word-in-book = , in { $title }

notebook-title = Notebook
notebook-tab-highlights = Highlights
notebook-tab-words = My Words
notebook-search-highlights = Search highlights and notes
notebook-search-words = Search my words
notebook-export = Export
notebook-exported = Exported.
notebook-exported-file = Exported “{ $file }”.
notebook-show-in-folder = { $system ->
    [mac] Show in Finder
    [windows] Show in File Explorer
   *[other] Show in folder
}
notebook-exported-spoken = Saved “{ $file }” in { $folder }.
notebook-export-chooser-opens = Opening the file chooser in { $folder }…
notebook-could-not-save = The file was not saved. Choose another folder, then try again.
notebook-copy-all-highlights = Copy all
notebook-open-book = Open book
notebook-opening-book = Opening the book
notebook-not-offline = This book is not available offline. It opens when its library is back.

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
notebook-chip-all = All { $count }
notebook-source-this-mac = { $system ->
    [mac] this Mac
   *[other] this computer
}
notebook-from-a-kobo = a { $maker }
notebook-unplaced = { $system ->
    [mac] These highlights came from { $from }. The copy on this Mac is another edition and does not have their text, so they have no page and no context. They stay in the Notebook and on the device.
   *[other] These highlights came from { $from }. The copy on this computer is another edition and does not have their text, so they have no page and no context. They stay in the Notebook and on the device.
}
notebook-unplaced-tolino = These highlights came from a Tolino. The file notes.txt gives no place in the book, and their marked text is not in the book once, so they have no page and no context. They stay in the Notebook.
notebook-matches = { $count ->
    [one] 1 match
   *[other] { $count } matches
}
notebook-no-hits = No highlights or notes hold “{ $query }”.
notebook-no-highlights-yet = No highlights yet. Highlight in the reader, or sync a device.
notebook-loading = Loading…
notebook-highlights-not-loaded = The highlights did not load
notebook-try-again = Try again
notebook-highlight-spoken = { $colour } highlight
notebook-highlight-spoken-page = { $colour } highlight, { $page }
notebook-highlight-spoken-note = { $highlight }. Note: { $note }
notebook-page-spoken = page { $page }
notebook-page-estimated-spoken = about page { $page }
notebook-percent-spoken = at about { $percent }%
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Up and Down arrows go from highlight to highlight, and Return goes to its actions.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: “{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] Export 1 highlight
   *[other] Export { $count } highlights
}
notebook-highlight-colour = Colour: { $colour }
notebook-colour-menu = Colour
notebook-book-first-row = { $highlight } Shift+Tab goes to Open in Notebook, Export, and Copy all.

notebook-words = { $count ->
    [one] 1 word
   *[other] { $count } words
}
notebook-all-words = { $count ->
    [one] 1 word
   *[other] { $count } words
} · every library
notebook-all-books = All books
notebook-words-loading = Loading…
notebook-words-not-loaded = The words did not load
notebook-no-words-yet = No words yet
notebook-no-words-help = Hold a word in the reader to look it up, then save it to My Words.
notebook-no-words-help-sync = Hold a word in the reader to look it up, then save it to My Words. Words saved on a Kobo or a Kindle come in with a sync: review Device → { -brand-name } on the Sync page.
notebook-go-to-sync = Go to Sync
notebook-no-words-hold = No words hold “{ $query }”.
notebook-words-order = Newest first · click a word to see its full entry
notebook-copy-all-words = Copy all
notebook-term-in-book = in { $title }
notebook-no-entry = { $system ->
    [mac] No entry in the dictionaries on this Mac.
   *[other] No entry in the dictionaries on this computer.
}
notebook-no-dictionary = No dictionary is ready. Download one in Settings › Reading › Look up.
notebook-remove-words = { $count ->
    [0] Remove
    [one] Remove
   *[other] Remove { $count } words
}
notebook-remove-words-name = { $count ->
    [0] Remove { $word }
    [one] Remove { $word }
   *[other] Remove { $count } words of { $word }
}
notebook-word-remove-keys = Tab goes to { $remove }.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] Removed { $word } from My Words.
   *[other] Removed { $count } words of { $word } from My Words.
}
notebook-not-exported = The highlights were not exported. { $reason }
notebook-word-not-spoken = The word was not spoken. { $reason }
notebook-words-not-loaded-reason = The words did not load. { $reason }
