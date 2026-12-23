## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Immagine senza descrizione

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Pagina
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Vista Scorrimento

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Punto di lettura nel libro

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = p. { $page } di { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = p. { $page } di …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Pagina { $page } di { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Pagina { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Pagine da { $first } a { $last } di { $total }
reader-spoken-pages-counting = Pagine da { $first } a { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. Le pagine di questa vista vengono contate di nuovo.
reader-pages-view = Vista Pagine
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. Questa riga è a pagina { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = Nessun testo in questa pagina
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] Un’immagine e nessun testo in questa pagina
    [many] { $count } di immagini e nessun testo in questa pagina
   *[other] { $count } immagini e nessun testo in questa pagina
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] 1 libro
    [many] { $count } di libri
   *[other] { $count } libri
}
# The button of the bar of the file.
reader-add-to-library = Aggiungi a { $library }
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Il punto di lettura non è salvato
reader-file-place-not-saved-until-add = Il punto di lettura non è salvato finché non aggiungi questo libro
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Aggiungi il libro per conservare le evidenziazioni
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Aggiungi il libro a una biblioteca per conservare un segnalibro
# The empty list of bookmarks.
reader-file-no-bookmarks = Aggiungi il libro a una biblioteca per conservare un segnalibro.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Aperto da { $library }.
reader-opened-from-named = Aperto da { $library }.
reader-opened-from = Aperto dalla biblioteca { $library }.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = Aperto al punto di lettura raggiunto su { $device }.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } apre un libro alla volta. L’altro file non è stato aperto. Aprilo separatamente.
    [many] { -brand-name } apre un libro alla volta. Gli altri { $count } di file non sono stati aperti. Aprili uno alla volta.
   *[other] { -brand-name } apre un libro alla volta. Gli altri { $count } file non sono stati aperti. Aprili uno alla volta.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] 1 pagina rimanente nel capitolo
    [many] { $shown } di pagine rimanenti nel capitolo
   *[other] { $shown } pagine rimanenti nel capitolo
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Ultima pagina del capitolo
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] 1 pagina rimanente nel libro
    [many] { $shown } di pagine rimanenti nel libro
   *[other] { $shown } pagine rimanenti nel libro
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = Non viene salvato nulla
reader-private-saved-page = Il punto di lettura salvato resta a p. { $page }
reader-private-saved-place = Il punto di lettura salvato resta dov’era
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Torna a { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · questa pagina
reader-bookmark-here = questa pagina
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = Nessun segnalibro nella lettura privata
reader-bookmark-tip-remove = Rimuovi segnalibro · { $shortcut }
reader-bookmark-tip-add = Aggiungi segnalibro · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Schermo intero
reader-full-screen-tip = Schermo intero · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Esci da schermo intero
reader-full-screen-exit-tip = Esci da schermo intero · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Schermo intero. Le barre sono nascoste. Premi { $shortcut } per uscire dallo schermo intero.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Schermo intero disattivato.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Segna la pagina { $page }
# The line of the empty list.
reader-bookmarks-empty-private = La lettura privata non salva segnalibri.
reader-bookmarks-empty-place = Premi { $shortcut } per segnare questo punto.
reader-bookmarks-empty-page = Premi { $shortcut } per segnare questa pagina.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · sei qui
reader-contents-here = sei qui

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = Nessuna corrispondenza
reader-find-position = { $current } di { $count }
reader-find-matches = { $count ->
    [one] 1 corrispondenza
    [many] { $shown } di corrispondenze
   *[other] { $shown } corrispondenze
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] 1 corrispondenza · senza distinzione tra maiuscole e minuscole, anche dentro le parole
    [many] { $shown } di corrispondenze · senza distinzione tra maiuscole e minuscole, anche dentro le parole
   *[other] { $shown } corrispondenze · senza distinzione tra maiuscole e minuscole, anche dentro le parole
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = p. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = Scarica { $name }
reader-lookup-stop = Interrompi
reader-lookup-try-again = Riprova
# The titles of the popover.
reader-lookup-not-ready = Nessun dizionario è pronto
reader-lookup-downloading = Download di { $name } in corso
reader-lookup-ready = Il dizionario { $name } è pronto
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Interrompi il download di { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = Preparazione di { $name } in corso
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows non ha un dizionario proprio.
   *[other] Linux non ha un dizionario proprio.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows non ha un dizionario proprio. { $offer }
   *[other] Linux non ha un dizionario proprio. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } funziona offline.
reader-lookup-offer-language = { $name } funziona offline, in { $language }.
reader-lookup-offer-size = { $name } funziona offline: circa { $size }, da scaricare una volta sola.
reader-lookup-offer-language-size = { $name } funziona offline, in { $language }: circa { $size }, da scaricare una volta sola.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Lettura in corso, { $voice }
reader-lookup-speaking = Lettura in corso

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Nota { $label }
reader-footnote-title = Nota
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
reader-open-away-no-title = Questo libro non è disponibile offline. Si apre quando la sua biblioteca torna raggiungibile.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, selezionato
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = Fine del libro
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Inizio del libro
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Riga { $row }, colonna { $column }
reader-caret-cell-header = Riga { $row }, colonna { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = Evidenziazione in { $colour }
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = Cerca “{ $text }”
reader-find-label = Trova “{ $text }” nel libro

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normale
reader-spacing-custom = Personalizzata
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = Impossibile aggiungere “{ $name }”. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Lettura privata · non viene salvato nulla
reader-private-spoken = Lettura privata: non viene salvato nulla
# The back button of a file outside a library, and its tooltip.
reader-back-library = Biblioteca
reader-back-library-tip = Torna alla biblioteca
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Torna al libro
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Torna a { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Chiude questo libro e torna al punto da cui l’hai aperto
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Indice
reader-find = Trova
reader-find-tip = Trova in questo libro { $shortcut }
reader-text = Testo
reader-text-tip = Testo e impaginazione
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = I capitoli e i segnalibri
reader-text-holds = La dimensione, il colore della pagina, lo stile, il font, la spaziatura e l’impaginazione
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = Freccia su e freccia giù leggono una riga. Pagina giù gira la pagina. Tab passa al link o alla nota successiva e A capo lo apre. Maiuscole con un tasto freccia seleziona il testo e { $word } seleziona una parola. { $start } va all’inizio del libro e { $end } va alla fine del libro. { $page } va a una pagina in base al suo numero. { $menu } apre il menu del testo. { $toolbar } va alla barra degli strumenti. { $tab ->
    [highlights] { $highlights } apre le evidenziazioni del libro. F1 ripete questi tasti.
   *[none] F1 ripete questi tasti.
}
# The turn buttons beside the pages.
reader-previous-page = Pagina precedente
reader-next-page = Pagina successiva
# The text of a page that the app still lays out.
reader-loading = Caricamento…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Chiudi
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Chiudi il pannello dell’indice
# The tabs of the panel.
reader-contents-tab = Indice
reader-bookmarks-tab = Segnalibri
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = Nessun capitolo ha questo nome
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] 1 capitolo: { $first }. Freccia giù lo raggiunge.
    [many] { $count } di capitoli, il primo: { $first }. Freccia giù li raggiunge.
   *[other] { $count } capitoli, il primo: { $first }. Freccia giù li raggiunge.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Indice
reader-contents-tabs = Indice e segnalibri
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = Le schede Indice e Segnalibri sono in cima al pannello.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, pagina { $page }
reader-contents-row-page-here = { $title }, pagina { $page }, sei qui
reader-contents-row-here = { $title }, sei qui
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Parti di { $title }
# The title of the empty list of bookmarks.
reader-bookmarks-none = Ancora nessun segnalibro
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Rimuovi segnalibro
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab o { $menu } porta a Rimuovi.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Segnalibro rimosso
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Rimuovi segnalibro: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Rimuovi segnalibro: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Segnalibro aggiunto
reader-bookmark-added-page = Segnalibro aggiunto a pagina { $page }
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Segnalibro aggiunto all’inizio di pagina { $page }, nella doppia pagina da { $page } a { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = Ancora nessun segnalibro. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Evidenziazioni
reader-highlights-tab-tip = Evidenziazioni { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Indice, segnalibri ed evidenziazioni
reader-contents-tabs-highlights = Indice, segnalibri ed evidenziazioni
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = Le schede Indice, Segnalibri ed Evidenziazioni sono in cima al pannello.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Evidenziazioni di questo libro
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = Evidenziazione in { $colour }, { $chapter }, pagina { $page }: { $text }
reader-highlight-row-spoken-about = Evidenziazione in { $colour }, { $chapter }, circa pagina { $page }: { $text }
reader-highlight-row-spoken-no-page = Evidenziazione in { $colour }, { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Nota: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Nota: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = Freccia su e freccia giù passano da un’evidenziazione all’altra. A capo mostra l’evidenziazione nella sua pagina, con i suoi colori, la sua nota, Copia ed Elimina.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = Freccia su e freccia giù passano da un’evidenziazione all’altra. A capo mostra l’evidenziazione nella sua pagina.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = Ancora nessuna evidenziazione
reader-highlights-empty-line = Seleziona delle parole nella pagina, poi scegli un colore.
reader-highlights-empty-private = La lettura privata non crea evidenziazioni.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = Ancora nessuna evidenziazione. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = Impossibile caricare le evidenziazioni
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = Impossibile caricare le evidenziazioni. { $reason }
reader-highlights-try-again = Riprova
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Esporta
reader-highlights-open-in-notebook = Apri nel Quaderno

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Corrispondenza precedente { $shortcut }
reader-find-next-tip = Corrispondenza successiva { $shortcut }
reader-find-done = Fine
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Torna al punto in cui stavi leggendo { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Torna al punto in cui stavi leggendo
reader-stay-here = Resta qui
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Fa di questa pagina il punto di lettura, dove il libro si aprirà la prossima volta
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Il punto di lettura resta invariato ({ $place }). Premi Esc, poi Tab, per raggiungere “Torna a { $place }” e “Resta qui” nel piè di pagina.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = Eri a { $place }. Premi { $shortcut } per tornarci.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Ora il punto di lettura è qui
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Corrispondenza { $current } di { $count }: { $context }
reader-find-spoken-position = Corrispondenza { $current } di { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Corrispondenza { $current } di { $count }: { $context }. A capo la mostra nella pagina.
    [many] Corrispondenza { $current } di { $count }: { $context }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
   *[other] Corrispondenza { $current } di { $count }: { $context }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
}
reader-find-spoken-position-keys = { $total ->
    [one] Corrispondenza { $current } di { $count }. A capo la mostra nella pagina.
    [many] Corrispondenza { $current } di { $count }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
   *[other] Corrispondenza { $current } di { $count }. A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Corrispondenza { $current } di { $count }: { $context } A capo la mostra nella pagina.
    [many] Corrispondenza { $current } di { $count }: { $context } A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
   *[other] Corrispondenza { $current } di { $count }: { $context } A capo la mostra nella pagina, e di nuovo A capo o { $next } passa alla corrispondenza successiva.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Vai alla pagina… { $shortcut } · Pagine con questa dimensione del testo
# The title of the popover for a screen reader.
reader-go-to-page-title = Vai alla pagina
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Pagina
reader-go-to-page-go = Vai

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Ascolta
reader-listen-tip = Ascolta · seleziona una parola per iniziare da lì
reader-listen-stop-tip = Interrompi l’ascolto
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Torna alla voce
reader-listen-back-to-voice-tip = Mostra la frase che viene letta
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Ascolta da qui
reader-listen-here-tip = Ascolta dall’inizio di questa pagina
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = Ancora nessuna voce in { $language }.
reader-listen-close = Chiudi
# The buttons of the offer of a voice.
reader-listen-offer-stop = Interrompi
reader-listen-offer-voices = Voci…
reader-listen-offer-later = Non ora
reader-listen-offer-try-again = Riprova
reader-listen-offer-download = Scarica
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Metti in pausa · Spazio
reader-listen-play-tip = Riproduci · Spazio
# The line of the player bar at the end of the book.
reader-listen-ended = Fine del libro
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Ascolto con { $voice }. La barra di riproduzione è sotto la pagina: Tab la raggiunge dopo il numero di pagina.
reader-listen-started-no-voice = Ascolto. La barra di riproduzione è sotto la pagina: Tab la raggiunge dopo il numero di pagina.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Capitolo: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Frase precedente
reader-listen-next = Frase successiva
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Velocità
reader-listen-voices = Voci…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Ascolto
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Ascolto, { $chapter }, { $left }
reader-listen-player-chapter = Ascolto, { $chapter }
reader-listen-player-left = Ascolto, { $left }
reader-listen-speed-spoken = Velocità, { $speed }
reader-listen-voice-spoken = Voce, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Voce
reader-listen-voice-menu-book = La voce che scegli qui diventa la voce di questo libro.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = “Automatica” ha scelto { $voice }: questo libro non ha una voce propria. A capo rende { $voice } la voce di questo libro.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Legge il libro ad alta voce: con la sua narrazione registrata, se ne ha una, altrimenti con una voce.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Locuzioni
reader-lookup-derivatives = Derivati
reader-lookup-origin = Origine
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name }:
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = Per esempio: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = Dalla voce { $headword }:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = In Le mie parole
reader-lookup-save = Salva in Le mie parole
reader-lookup-unsave-tip = Rimuovi da Le mie parole
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Hai cercato{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] Nessuna voce nei dizionari su questo Mac.
   *[other] Nessuna voce nei dizionari su questo computer.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Attiva altri dizionari in Dizionario › Impostazioni.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Impostazioni › Lettura › Cerca
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Ascolta da qui
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Evidenzia
reader-menu-add-note = Aggiungi nota
reader-menu-edit-note = Modifica nota
reader-menu-copy = Copia
reader-menu-delete-highlight = Elimina evidenziazione
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } da “{ $start }” a “{ $end }”
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, con la nota “{ $note }”
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, nessuna nota: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, nessuna nota, da “{ $start }” a “{ $end }”
reader-menu-target-selection = Selezione
reader-menu-target-highlight = Evidenziazione
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = Evidenziazione in { $colour }
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Aggiungi nota o cambia il colore
reader-menu-edit-note-colour-spoken = Modifica nota o cambia il colore
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Cerca la parola “{ $word }”
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = Nessun testo qui. Seleziona il testo con Maiuscole e un tasto freccia, poi premi il tasto menu.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Scrivi una nota.
reader-find-placeholder = Cerca nel libro
reader-contents-placeholder = Trova un capitolo

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Colore
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Evidenziazione
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Esc torna alla pagina; l’evidenziazione resta.
reader-highlight-delete = Elimina evidenziazione
reader-highlight-copy = Copia
reader-highlight-add-note = Aggiungi nota
reader-highlight-edit-note = Modifica nota
reader-highlight-edit-note-tip = Modifica nota
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } per andare a capo
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } per andare a capo. Il colore dell’evidenziazione è prima della nota: premi { $back } due volte.
reader-note-cancel = Annulla
reader-note-save = Salva nota
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Lascia la nota com’era. Un nuovo colore è già conservato.
reader-note-save-spoken-tip = Conserva la nota. Un nuovo colore è già conservato.
# The live status after "Save note" closed the editor.
reader-note-saved = Nota salvata
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Evidenziazione salvata senza nota
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = Ora l’evidenziazione è in { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = Evidenziazione in { $colour } creata: “{ $text }”
reader-highlight-made-no-text = Evidenziazione in { $colour } creata
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = L’evidenziazione non è stata salvata. { $reason }
# The popover of a selection.
reader-selection-add-note = Aggiungi nota
reader-selection-private = Nessuna evidenziazione nella lettura privata
reader-selection-copy-tip = Copia { $shortcut }
reader-selection-find = Trova nel libro
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Cerca · o tieni premuta una parola
reader-selection-listen = Ascolta da qui
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Vai alla nota
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Note
# The rows of the second level of the panel.
reader-text-font = Font
reader-text-spacing = Spaziatura
reader-text-layout = Impaginazione
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Aggiungi
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Rimuovi font
reader-text-add-font = Aggiungi font…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = Non presente su questo computer
# The tooltips of the size stepper.
reader-text-smaller = Testo più piccolo
reader-text-larger = Testo più grande
# The name of the page colours for a screen reader.
reader-text-page-colour = Colore della pagina
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } di { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Segue l’aspetto chiaro o scuro dell’app
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Personalizza
reader-text-customize-title = Personalizza
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Personalizza, font { $font }, vista { $view }
reader-text-customize-tip = Apre il font, la spaziatura e l’impaginazione.
# The labels of the groups of the first level.
reader-text-page = Pagina
reader-text-style = Stile
# The note under the fonts.
reader-text-fonts-note = Atkinson è pensato per l’ipovisione. Lexend è pensato per una lettura più facile.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Pensato per l’ipovisione, { $index } di { $count }
reader-text-font-easier-reading-spoken = Pensato per una lettura più facile, { $index } di { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Segue il tema dell’app, chiaro o scuro, { $index } di { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Interlinea
reader-text-letters = Lettere
reader-text-words = Parole
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Interlinea
reader-text-letters-spoken = Spaziatura delle lettere
reader-text-words-spoken = Spaziatura delle parole
reader-text-view = Vista
reader-text-margins = Margini
reader-text-page-turn = Cambio pagina
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Cambio pagina, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = Con Meno movimento attivo, le pagine cambiano in dissolvenza.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Testo
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Torna a Testo e impaginazione
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Ripristina { $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] Si applica a ogni libro su questo Mac.
   *[other] Si applica a ogni libro su questo computer.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personalizza: il font, la spaziatura e l’impaginazione. Si applica a ogni libro su questo Mac.
   *[other] Personalizza: il font, la spaziatura e l’impaginazione. Si applica a ogni libro su questo computer.
}
# The status of the library window while it opens a book.
reader-opening = Apertura del libro
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = Fuori dalla biblioteca
reader-file-not-in-library-tip = Non viene salvato nulla finché il libro non è in una biblioteca
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Aggiungi a
# The button that closes a notice of the reader.
reader-notice-dismiss = Chiudi

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Sezione { $number }
