## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Bild ohne Beschreibung

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Seite
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Ansicht „Scrollen“

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Lesestelle im Buch

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = S. { $page } von { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = S. { $page } von …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Seite { $page } von { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Seite { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Seiten { $first } bis { $last } von { $total }
reader-spoken-pages-counting = Seiten { $first } bis { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. Die Seiten dieser Ansicht werden neu gezählt.
reader-pages-view = Ansicht „Seiten“
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. Diese Zeile ist auf Seite { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = Kein Text auf dieser Seite
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] Ein Bild und kein Text auf dieser Seite
   *[other] { $count } Bilder und kein Text auf dieser Seite
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] 1 Buch
   *[other] { $count } Bücher
}
# The button of the bar of the file.
reader-add-to-library = Zu „{ $library }“ hinzufügen
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Deine Lesestelle wird nicht gespeichert
reader-file-place-not-saved-until-add = Deine Lesestelle wird erst gespeichert, wenn du dieses Buch hinzufügst
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Füge das Buch hinzu, um Markierungen zu behalten
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Füge das Buch einer Bibliothek hinzu, um ein Lesezeichen zu behalten
# The empty list of bookmarks.
reader-file-no-bookmarks = Füge das Buch einer Bibliothek hinzu, um ein Lesezeichen zu behalten.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Aus „{ $library }“ geöffnet.
reader-opened-from-named = Aus deiner Bibliothek „{ $library }“ geöffnet.
reader-opened-from = Aus deiner Bibliothek „{ $library }“ geöffnet.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = An deiner Lesestelle vom Gerät ({ $device }) geöffnet.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } öffnet jeweils nur ein Buch. Die andere Datei wurde nicht geöffnet. Öffne sie einzeln.
   *[other] { -brand-name } öffnet jeweils nur ein Buch. Die anderen { $count } Dateien wurden nicht geöffnet. Öffne jede einzeln.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] 1 Seite im Kapitel übrig
   *[other] { $shown } Seiten im Kapitel übrig
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Letzte Seite im Kapitel
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] 1 Seite im Buch übrig
   *[other] { $shown } Seiten im Buch übrig
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = Nichts wird gespeichert
reader-private-saved-page = Deine gespeicherte Lesestelle bleibt auf S. { $page }
reader-private-saved-place = Deine gespeicherte Lesestelle bleibt, wo sie war
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Zurück zu { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = S. { $page }
reader-bookmark-page-here = S. { $page } · diese Seite
reader-bookmark-here = diese Seite
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = Keine Lesezeichen beim privaten Lesen
reader-bookmark-tip-remove = Lesezeichen entfernen · { $shortcut }
reader-bookmark-tip-add = Lesezeichen hinzufügen · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Vollbild
reader-full-screen-tip = Vollbild · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Vollbild beenden
reader-full-screen-exit-tip = Vollbild beenden · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Vollbild. Die Leisten sind ausgeblendet. { $shortcut } beendet das Vollbild.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Vollbild beendet.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Setzt ein Lesezeichen auf Seite { $page }
# The line of the empty list.
reader-bookmarks-empty-private = Beim privaten Lesen werden keine Lesezeichen gespeichert.
reader-bookmarks-empty-place = Drücke { $shortcut }, um ein Lesezeichen für diese Stelle zu setzen.
reader-bookmarks-empty-page = Drücke { $shortcut }, um ein Lesezeichen für diese Seite zu setzen.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · du bist hier
reader-contents-here = du bist hier

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = Keine Treffer
reader-find-position = { $current } von { $count }
reader-find-matches = { $count ->
    [one] 1 Treffer
   *[other] { $shown } Treffer
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] 1 Treffer · Groß-/Kleinschreibung ignoriert, auch in Wörtern
   *[other] { $shown } Treffer · Groß-/Kleinschreibung ignoriert, auch in Wörtern
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = S. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = { $name } herunterladen
reader-lookup-stop = Stoppen
reader-lookup-try-again = Erneut versuchen
# The titles of the popover.
reader-lookup-not-ready = Kein Wörterbuch ist bereit
reader-lookup-downloading = { $name } wird heruntergeladen
reader-lookup-ready = { $name } ist bereit
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Herunterladen von { $name } stoppen
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = { $name } wird vorbereitet
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows hat kein eigenes Wörterbuch.
   *[other] Linux hat kein eigenes Wörterbuch.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows hat kein eigenes Wörterbuch. { $offer }
   *[other] Linux hat kein eigenes Wörterbuch. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } funktioniert offline.
reader-lookup-offer-language = { $name } funktioniert offline, auf { $language }.
reader-lookup-offer-size = { $name } funktioniert offline: etwa { $size }, einmalig.
reader-lookup-offer-language-size = { $name } funktioniert offline, auf { $language }: etwa { $size }, einmalig.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Wird vorgelesen, { $voice }
reader-lookup-speaking = Wird vorgelesen

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Fußnote { $label }
reader-footnote-title = Fußnote
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
reader-open-away-no-title = Dieses Buch ist nicht offline verfügbar. Es lässt sich öffnen, sobald seine Bibliothek wieder da ist.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, ausgewählt
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = Ende des Buchs
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Anfang des Buchs
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Zeile { $row }, Spalte { $column }
reader-caret-cell-header = Zeile { $row }, Spalte { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = Markierung in { $colour }
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = „{ $text }“ nachschlagen
reader-find-label = „{ $text }“ im Buch suchen

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normal
reader-spacing-custom = Angepasst
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = „{ $name }“ konnte nicht hinzugefügt werden. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Privates Lesen · nichts wird gespeichert
reader-private-spoken = Privates Lesen: Nichts wird gespeichert
# The back button of a file outside a library, and its tooltip.
reader-back-library = Bibliothek
reader-back-library-tip = Zurück zur Bibliothek
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Zurück zum Buch
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Zurück zu { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Schließt dieses Buch und führt dorthin zurück, wo du es geöffnet hast
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Inhalt
reader-find = Suchen
reader-find-tip = In diesem Buch suchen { $shortcut }
reader-text = Text
reader-text-tip = Text und Layout
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = Die Kapitel und die Lesezeichen
reader-text-holds = Größe, Seitenfarbe, Stil, Schrift, Abstand und Layout
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = Die Pfeiltasten nach oben und unten lesen eine Zeile vor. Die Taste „Bild ab“ blättert die Seite um. Tab führt zum nächsten Link oder zur nächsten Fußnote, und die Eingabetaste öffnet das Ziel. Die Umschalttaste mit einer Pfeiltaste wählt Text aus, und { $word } wählt ein Wort aus. { $start } führt zum Anfang des Buchs, und { $end } führt zum Ende des Buchs. { $page } führt anhand der Seitenzahl zu einer Seite. { $menu } öffnet das Menü des Texts. { $toolbar } führt zur Symbolleiste. { $tab ->
    [highlights] { $highlights } öffnet die Markierungen des Buchs. F1 nennt diese Tasten erneut.
   *[none] F1 nennt diese Tasten erneut.
}
# The turn buttons beside the pages.
reader-previous-page = Vorherige Seite
reader-next-page = Nächste Seite
# The text of a page that the app still lays out.
reader-loading = Wird geladen …

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Schließen
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Bereich „Inhalt“ schließen
# The tabs of the panel.
reader-contents-tab = Inhalt
reader-bookmarks-tab = Lesezeichen
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = Kein Kapitel hat diesen Namen
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] 1 Kapitel: { $first }. Die Pfeiltaste nach unten führt dorthin.
   *[other] { $count } Kapitel, das erste: { $first }. Die Pfeiltaste nach unten führt zu ihnen.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Inhalt
reader-contents-tabs = Inhalt und Lesezeichen
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = Die Tabs „Inhalt“ und „Lesezeichen“ sind oben im Bereich.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, Seite { $page }
reader-contents-row-page-here = { $title }, Seite { $page }, du bist hier
reader-contents-row-here = { $title }, du bist hier
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Teile von { $title }
# The title of the empty list of bookmarks.
reader-bookmarks-none = Noch keine Lesezeichen
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Lesezeichen entfernen
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab oder { $menu } führt zu „Entfernen“.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Lesezeichen entfernt
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Lesezeichen entfernen: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Lesezeichen entfernen: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Lesezeichen hinzugefügt
reader-bookmark-added-page = Lesezeichen auf Seite { $page } hinzugefügt
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Lesezeichen am Anfang von Seite { $page } hinzugefügt, auf der Doppelseite mit den Seiten { $page } bis { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = Noch keine Lesezeichen. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Markierungen
reader-highlights-tab-tip = Markierungen { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Inhalt, Lesezeichen und Markierungen
reader-contents-tabs-highlights = Inhalt, Lesezeichen und Markierungen
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = Die Tabs „Inhalt“, „Lesezeichen“ und „Markierungen“ sind oben im Bereich.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Markierungen in diesem Buch
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = Markierung in { $colour }, { $chapter }, Seite { $page }: { $text }
reader-highlight-row-spoken-about = Markierung in { $colour }, { $chapter }, etwa Seite { $page }: { $text }
reader-highlight-row-spoken-no-page = Markierung in { $colour }, { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Notiz: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Notiz: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = Die Pfeiltasten nach oben und unten führen von Markierung zu Markierung. Die Eingabetaste zeigt die Markierung auf ihrer Seite, mit ihren Farben, ihrer Notiz, „Kopieren“ und „Löschen“.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = Die Pfeiltasten nach oben und unten führen von Markierung zu Markierung. Die Eingabetaste zeigt die Markierung auf ihrer Seite.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = Noch keine Markierungen
reader-highlights-empty-line = Wähle Wörter auf der Seite aus und wähle dann eine Farbe.
reader-highlights-empty-private = Beim privaten Lesen entstehen keine Markierungen.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = Noch keine Markierungen. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = Die Markierungen konnten nicht geladen werden
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = Die Markierungen konnten nicht geladen werden. { $reason }
reader-highlights-try-again = Erneut versuchen
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Exportieren
reader-highlights-open-in-notebook = Im Notizbuch öffnen

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Vorheriger Treffer { $shortcut }
reader-find-next-tip = Nächster Treffer { $shortcut }
reader-find-done = Fertig
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Zurück zu deiner Lesestelle { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Führt dorthin zurück, wo du gelesen hast
reader-stay-here = Hier bleiben
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Macht diese Seite zu deiner Lesestelle, an der sich das Buch beim nächsten Mal öffnet
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Deine Lesestelle bleibt bei { $place }. Drücke Esc und dann Tab, um „Zurück zu { $place }“ und „Hier bleiben“ in der Fußzeile zu erreichen.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = Du warst bei { $place }. Drücke { $shortcut }, um dorthin zurückzugehen.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Deine Lesestelle ist jetzt hier
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Treffer { $current } von { $count }: { $context }
reader-find-spoken-position = Treffer { $current } von { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Treffer { $current } von { $count }: { $context }. Die Eingabetaste zeigt ihn auf der Seite.
   *[other] Treffer { $current } von { $count }: { $context }. Die Eingabetaste zeigt ihn auf der Seite, und ein weiteres Drücken der Eingabetaste oder { $next } führt zum nächsten Treffer.
}
reader-find-spoken-position-keys = { $total ->
    [one] Treffer { $current } von { $count }. Die Eingabetaste zeigt ihn auf der Seite.
   *[other] Treffer { $current } von { $count }. Die Eingabetaste zeigt ihn auf der Seite, und ein weiteres Drücken der Eingabetaste oder { $next } führt zum nächsten Treffer.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Treffer { $current } von { $count }: { $context } Die Eingabetaste zeigt ihn auf der Seite.
   *[other] Treffer { $current } von { $count }: { $context } Die Eingabetaste zeigt ihn auf der Seite, und ein weiteres Drücken der Eingabetaste oder { $next } führt zum nächsten Treffer.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Gehe zu Seite … { $shortcut } · Seiten bei dieser Textgröße
# The title of the popover for a screen reader.
reader-go-to-page-title = Gehe zu Seite
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Seite
reader-go-to-page-go = Los

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Anhören
reader-listen-tip = Anhören · ein Wort auswählen, um dort zu beginnen
reader-listen-stop-tip = Anhören stoppen
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Zurück zur Stimme
reader-listen-back-to-voice-tip = Gerade vorgelesenen Satz anzeigen
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Hier anhören
reader-listen-here-tip = Ab dem Anfang dieser Seite anhören
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = Noch keine Stimmen für { $language }.
reader-listen-close = Schließen
# The buttons of the offer of a voice.
reader-listen-offer-stop = Stoppen
reader-listen-offer-voices = Stimmen …
reader-listen-offer-later = Nicht jetzt
reader-listen-offer-try-again = Erneut versuchen
reader-listen-offer-download = Herunterladen
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Pausieren · Leertaste
reader-listen-play-tip = Wiedergeben · Leertaste
# The line of the player bar at the end of the book.
reader-listen-ended = Das Ende des Buchs
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Wird mit { $voice } vorgelesen. Die Wiedergabeleiste ist unter der Seite: Tab erreicht sie nach der Seitenzahl.
reader-listen-started-no-voice = Wird vorgelesen. Die Wiedergabeleiste ist unter der Seite: Tab erreicht sie nach der Seitenzahl.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Kapitel: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Vorheriger Satz
reader-listen-next = Nächster Satz
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Geschwindigkeit
reader-listen-voices = Stimmen …
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Wird vorgelesen
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Wird vorgelesen, { $chapter }, { $left }
reader-listen-player-chapter = Wird vorgelesen, { $chapter }
reader-listen-player-left = Wird vorgelesen, { $left }
reader-listen-speed-spoken = Geschwindigkeit, { $speed }
reader-listen-voice-spoken = Stimme, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Stimme
reader-listen-voice-menu-book = Die Stimme, die du hier wählst, wird zur Stimme dieses Buchs.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = „Automatisch“ hat { $voice } gewählt: Dieses Buch hat keine eigene Stimme. Die Eingabetaste macht { $voice } zur Stimme dieses Buchs.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Liest das Buch vor: seine aufgezeichnete Vertonung, falls es eine hat, sonst eine Stimme.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Wendungen
reader-lookup-derivatives = Ableitungen
reader-lookup-origin = Herkunft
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
reader-lookup-spoken-example = Zum Beispiel: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = Aus dem Eintrag { $headword }:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = In „Meine Wörter“
reader-lookup-save = In „Meine Wörter“ speichern
reader-lookup-unsave-tip = Aus „Meine Wörter“ entfernen
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Nachgeschlagen:{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] Kein Eintrag in den Wörterbüchern auf diesem Mac.
   *[other] Kein Eintrag in den Wörterbüchern auf diesem Computer.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Aktiviere weitere Wörterbücher unter „Lexikon › Einstellungen“.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Einstellungen › Lesen › Nachschlagen
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Ab hier anhören
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Markieren
reader-menu-add-note = Notiz hinzufügen
reader-menu-edit-note = Notiz bearbeiten
reader-menu-copy = Kopieren
reader-menu-delete-highlight = Markierung löschen
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: „{ $text }“
reader-menu-spoken-long = { $target } von „{ $start }“ bis „{ $end }“
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, mit der Notiz „{ $note }“
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, keine Notiz: „{ $text }“
reader-menu-spoken-long-no-note-first = { $target }, keine Notiz, von „{ $start }“ bis „{ $end }“
reader-menu-target-selection = Auswahl
reader-menu-target-highlight = Markierung
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = Markierung in { $colour }
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Notiz hinzufügen oder Farbe ändern
reader-menu-edit-note-colour-spoken = Notiz bearbeiten oder Farbe ändern
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Wort „{ $word }“ nachschlagen
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = Hier ist kein Text. Wähle mit der Umschalttaste und einer Pfeiltaste Text aus und drücke dann die Menütaste.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Notiz schreiben
reader-find-placeholder = Im Buch suchen
reader-contents-placeholder = Kapitel suchen

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Farbe
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Markierung
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Esc führt zurück zur Seite; die Markierung bleibt.
reader-highlight-delete = Markierung löschen
reader-highlight-copy = Kopieren
reader-highlight-add-note = Notiz hinzufügen
reader-highlight-edit-note = Notiz bearbeiten
reader-highlight-edit-note-tip = Notiz bearbeiten
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } für eine neue Zeile
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } für eine neue Zeile. Die Farbe der Markierung steht vor der Notiz: Drücke zweimal { $back }.
reader-note-cancel = Abbrechen
reader-note-save = Notiz speichern
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Lässt die Notiz, wie sie war. Eine neue Farbe ist bereits gespeichert.
reader-note-save-spoken-tip = Speichert die Notiz. Eine neue Farbe ist bereits gespeichert.
# The live status after "Save note" closed the editor.
reader-note-saved = Notiz gespeichert
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Markierung ohne Notiz gespeichert
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = Die Markierung hat jetzt die Farbe { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = Markierung in { $colour } erstellt: „{ $text }“
reader-highlight-made-no-text = Markierung in { $colour } erstellt
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = Die Markierung wurde nicht gespeichert. { $reason }
# The popover of a selection.
reader-selection-add-note = Notiz hinzufügen
reader-selection-private = Keine Markierungen beim privaten Lesen
reader-selection-copy-tip = Kopieren { $shortcut }
reader-selection-find = Im Buch suchen
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Nachschlagen · oder ein Wort gedrückt halten
reader-selection-listen = Ab hier anhören
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Zur Fußnote springen
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Fußnoten
# The rows of the second level of the panel.
reader-text-font = Schrift
reader-text-spacing = Abstand
reader-text-layout = Layout
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Hinzufügen
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Schrift entfernen
reader-text-add-font = Schrift hinzufügen …
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = Nicht auf diesem Computer
# The tooltips of the size stepper.
reader-text-smaller = Kleinerer Text
reader-text-larger = Größerer Text
# The name of the page colours for a screen reader.
reader-text-page-colour = Seitenfarbe
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } von { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Folgt dem hellen oder dunklen Design der App
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Anpassen
reader-text-customize-title = Anpassen
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Anpassen, Schrift { $font }, Ansicht { $view }
reader-text-customize-tip = Öffnet Schrift, Abstand und Layout.
# The labels of the groups of the first level.
reader-text-page = Seite
reader-text-style = Stil
# The note under the fonts.
reader-text-fonts-note = Atkinson wurde für Menschen mit Sehschwäche entwickelt. Lexend wurde für leichteres Lesen entwickelt.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Für Menschen mit Sehschwäche entwickelt, { $index } von { $count }
reader-text-font-easier-reading-spoken = Für leichteres Lesen entwickelt, { $index } von { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Folgt dem Design der App, hell oder dunkel, { $index } von { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Zeile
reader-text-letters = Buchstaben
reader-text-words = Wörter
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Zeilenabstand
reader-text-letters-spoken = Buchstabenabstand
reader-text-words-spoken = Wortabstand
reader-text-view = Ansicht
reader-text-margins = Ränder
reader-text-page-turn = Umblättern
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Umblättern, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = „Weniger Bewegung“ ist aktiviert: Seiten werden überblendet.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Text
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Zurück zu „Text und Layout“
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Auf { $style } zurücksetzen
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] Gilt für jedes Buch auf diesem Mac.
   *[other] Gilt für jedes Buch auf diesem Computer.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Anpassen: Schrift, Abstand und Layout. Gilt für jedes Buch auf diesem Mac.
   *[other] Anpassen: Schrift, Abstand und Layout. Gilt für jedes Buch auf diesem Computer.
}
# The status of the library window while it opens a book.
reader-opening = Buch wird geöffnet
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = Nicht in deiner Bibliothek
reader-file-not-in-library-tip = Nichts wird gespeichert, bis das Buch in einer Bibliothek ist
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Hinzufügen zu
# The button that closes a notice of the reader.
reader-notice-dismiss = Schließen

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Abschnitt { $number }
