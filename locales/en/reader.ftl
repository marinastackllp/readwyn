## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Image without a description

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Page
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Scroll view

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Place in the book

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = p. { $page } of { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = p. { $page } of …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Page { $page } of { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Page { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Pages { $first } to { $last } of { $total }
reader-spoken-pages-counting = Pages { $first } to { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. The pages of this view are counted again.
reader-pages-view = Pages view
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. This line is on page { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = No text on this page
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] An image, and no text on this page
   *[other] { $count } images, and no text on this page
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
# The button of the bar of the file.
reader-add-to-library = Add to { $library }
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Your place is not saved
reader-file-place-not-saved-until-add = Your place is not saved until you add this book
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Add the book to keep highlights
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Add the book to a library to keep a bookmark
# The empty list of bookmarks.
reader-file-no-bookmarks = Add the book to a library to keep a bookmark.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Opened from { $library }.
reader-opened-from-named = Opened from your { $library }.
reader-opened-from = Opened from your { $library } library.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = Opened at your place from { $device }.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } opens one book at a time. The other file did not open. Open it on its own.
   *[other] { -brand-name } opens one book at a time. The other { $count } files did not open. Open each on its own.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] 1 page left in chapter
   *[other] { $shown } pages left in chapter
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Last page in chapter
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] 1 page left in book
   *[other] { $shown } pages left in book
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = Nothing is saved
reader-private-saved-page = Your saved place stays at p. { $page }
reader-private-saved-place = Your saved place stays where it was
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Back to { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · this page
reader-bookmark-here = this page
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = No bookmarks in private reading
reader-bookmark-tip-remove = Remove bookmark · { $shortcut }
reader-bookmark-tip-add = Add bookmark · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Full screen
reader-full-screen-tip = Full screen · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Exit full screen
reader-full-screen-exit-tip = Exit full screen · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Full screen. The bars are hidden. { $shortcut } leaves full screen.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Full screen off.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Marks page { $page }
# The line of the empty list.
reader-bookmarks-empty-private = Private reading saves no bookmark.
reader-bookmarks-empty-place = Press { $shortcut } to mark this place.
reader-bookmarks-empty-page = Press { $shortcut } to mark this page.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · you are here
reader-contents-here = you are here

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = No matches
reader-find-position = { $current } of { $count }
reader-find-matches = { $count ->
    [one] 1 match
   *[other] { $shown } matches
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] 1 match · in any case, also inside words
   *[other] { $shown } matches · in any case, also inside words
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = p. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = Download { $name }
reader-lookup-stop = Stop
reader-lookup-try-again = Try again
# The titles of the popover.
reader-lookup-not-ready = No dictionary is ready
reader-lookup-downloading = Downloading { $name }
reader-lookup-ready = { $name } is ready
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Stop downloading { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = Getting { $name } ready
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows has no dictionary of its own.
   *[other] Linux has no dictionary of its own.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows has no dictionary of its own. { $offer }
   *[other] Linux has no dictionary of its own. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } works offline.
reader-lookup-offer-language = { $name } works offline, in { $language }.
reader-lookup-offer-size = { $name } works offline: about { $size }, once.
reader-lookup-offer-language-size = { $name } works offline, in { $language }: about { $size }, once.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Speaking, { $voice }
reader-lookup-speaking = Speaking

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Note { $label }
reader-footnote-title = Note
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } is not available offline. It opens when its library is back.
reader-open-away-no-title = This book is not available offline. It opens when its library is back.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, selected
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = End of the book
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Start of the book
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Row { $row }, column { $column }
reader-caret-cell-header = Row { $row }, column { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = { $colour } highlight
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = Look up “{ $text }”
reader-find-label = Find “{ $text }” in the book

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normal
reader-spacing-custom = Custom
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = Could not add “{ $name }”. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Private reading · nothing is saved
reader-private-spoken = Private reading: nothing is saved
# The back button of a file outside a library, and its tooltip.
reader-back-library = Library
reader-back-library-tip = Back to the library
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Back to the book
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Back to { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Closes this book and goes back to where you opened it
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Contents
reader-find = Find
reader-find-tip = Find in this book { $shortcut }
reader-text = Text
reader-text-tip = Text and layout
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = The chapters and the bookmarks
reader-text-holds = The size, the page colour, the style, the font, the spacing, and the layout
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = Up and Down read a line. Page Down turns the page. Tab goes to the next link or note, and Return follows it. Shift with an arrow key selects text, and { $word } selects a word. { $start } goes to the start of the book, and { $end } goes to the end of the book. { $page } goes to a page by its number. { $menu } opens the menu of the text. { $toolbar } goes to the toolbar. { $tab ->
    [highlights] { $highlights } opens the highlights of the book. F1 says these keys again.
   *[none] F1 says these keys again.
}
# The turn buttons beside the pages.
reader-previous-page = Previous page
reader-next-page = Next page
# The text of a page that the app still lays out.
reader-loading = Loading…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Close
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Close the contents panel
# The tabs of the panel.
reader-contents-tab = Contents
reader-bookmarks-tab = Bookmarks
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = No chapter has this name
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] 1 chapter: { $first }. Down goes to it.
   *[other] { $count } chapters, the first: { $first }. Down goes to them.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Contents
reader-contents-tabs = Contents and bookmarks
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = The tabs Contents and Bookmarks are at the top of the panel.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, page { $page }
reader-contents-row-page-here = { $title }, page { $page }, you are here
reader-contents-row-here = { $title }, you are here
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Parts of { $title }
# The title of the empty list of bookmarks.
reader-bookmarks-none = No bookmarks yet
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Remove bookmark
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab or { $menu } goes to Remove.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Bookmark removed
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Remove bookmark: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Remove bookmark: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Bookmark added
reader-bookmark-added-page = Bookmark added on page { $page }
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Bookmark added at the start of page { $page }, on the spread of pages { $page } to { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = No bookmarks yet. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Highlights
reader-highlights-tab-tip = Highlights { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Contents, bookmarks, and highlights
reader-contents-tabs-highlights = Contents, bookmarks, and highlights
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = The tabs Contents, Bookmarks, and Highlights are at the top of the panel.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Highlights of this book
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = { $colour } highlight, { $chapter }, page { $page }: { $text }
reader-highlight-row-spoken-about = { $colour } highlight, { $chapter }, page about { $page }: { $text }
reader-highlight-row-spoken-no-page = { $colour } highlight, { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Note: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Note: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = Up and Down go from highlight to highlight. Return shows the highlight on its page, with its colours, its note, Copy, and Delete.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = Up and Down go from highlight to highlight. Return shows the highlight on its page.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = No highlights yet
reader-highlights-empty-line = Select words on the page, then choose a colour.
reader-highlights-empty-private = Private reading makes no highlight.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = No highlights yet. { $line }
# The tab Highlights when this copy of the book has none of the highlights
# (design/quire/ReaderHighlightsNotInCopy.dc.html). `$count` is at least 1. A screen reader hears
# the same words.
reader-highlights-not-in-copy = { $count ->
    [one] This copy does not have your highlight
   *[other] This copy does not have your { $count } highlights
}
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = The highlights did not load
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = The highlights did not load. { $reason }
reader-highlights-try-again = Try again
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Export
reader-highlights-open-in-notebook = Open in Notebook

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Previous match { $shortcut }
reader-find-next-tip = Next match { $shortcut }
reader-find-done = Done
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Back to where you were reading { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Goes back to where you were reading
reader-stay-here = Stay here
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Makes this page your reading place, where the book opens next time
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Your reading place stays at { $place }. Press Escape, then Tab, to reach Back to { $place } and Stay here in the footer.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = You were at { $place }. Press { $shortcut } to go back there.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Your reading place is now here
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Match { $current } of { $count }: { $context }
reader-find-spoken-position = Match { $current } of { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Match { $current } of { $count }: { $context }. Return shows it on the page.
   *[other] Match { $current } of { $count }: { $context }. Return shows it on the page, and Return again or { $next } goes to the next match.
}
reader-find-spoken-position-keys = { $total ->
    [one] Match { $current } of { $count }. Return shows it on the page.
   *[other] Match { $current } of { $count }. Return shows it on the page, and Return again or { $next } goes to the next match.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Match { $current } of { $count }: { $context } Return shows it on the page.
   *[other] Match { $current } of { $count }: { $context } Return shows it on the page, and Return again or { $next } goes to the next match.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Go to page… { $shortcut } · Pages at this text size
# The title of the popover for a screen reader.
reader-go-to-page-title = Go to page
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Page
reader-go-to-page-go = Go

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Listen
reader-listen-tip = Listen · select a word to start there
reader-listen-stop-tip = Stop listening
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Back to voice
reader-listen-back-to-voice-tip = Show the sentence that is read
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Listen here
reader-listen-here-tip = Listen from the top of this page
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = No voices for { $language } yet.
reader-listen-close = Close
# The buttons of the offer of a voice.
reader-listen-offer-stop = Stop
reader-listen-offer-voices = Voices…
reader-listen-offer-later = Not now
reader-listen-offer-try-again = Try again
reader-listen-offer-download = Download
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Pause · Space
reader-listen-play-tip = Play · Space
# The line of the player bar at the end of the book.
reader-listen-ended = The end of the book
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Listening with { $voice }. The player bar is under the page: Tab reaches it after the page number.
reader-listen-started-no-voice = Listening. The player bar is under the page: Tab reaches it after the page number.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Chapter: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Previous sentence
reader-listen-next = Next sentence
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Speed
reader-listen-voices = Voices…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Listening
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Listening, { $chapter }, { $left }
reader-listen-player-chapter = Listening, { $chapter }
reader-listen-player-left = Listening, { $left }
reader-listen-speed-spoken = Speed, { $speed }
reader-listen-voice-spoken = Voice, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Voice
reader-listen-voice-menu-book = The voice that you choose here becomes the voice of this book.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = Automatic picked { $voice }: this book has no voice of its own. Return makes { $voice } the voice of this book.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Reads the book aloud: its recorded narration if it has one, else a voice.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Phrases
reader-lookup-derivatives = Derivatives
reader-lookup-origin = Origin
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
reader-lookup-spoken-example = For example: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = From the entry { $headword }:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = In My Words
reader-lookup-save = Save to My Words
reader-lookup-unsave-tip = Remove from My Words
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Looked up{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] No entry in the dictionaries on this Mac.
   *[other] No entry in the dictionaries on this computer.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Turn on more dictionaries in Dictionary › Settings.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Settings › Reading › Look up
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Listen from here
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Highlight
reader-menu-add-note = Add note
reader-menu-edit-note = Edit note
reader-menu-copy = Copy
reader-menu-delete-highlight = Delete highlight
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } from “{ $start }” to “{ $end }”
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, with the note “{ $note }”
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, no note: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, no note, from “{ $start }” to “{ $end }”
reader-menu-target-selection = Selection
reader-menu-target-highlight = Highlight
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = { $colour } highlight
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Add note or change the colour
reader-menu-edit-note-colour-spoken = Edit note or change the colour
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Look up the word “{ $word }”
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = No text here. Select text with Shift and an arrow key, then press the menu key.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Write a note.
reader-find-placeholder = Search in the book
reader-contents-placeholder = Find a chapter

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Colour
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Highlight
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Escape goes back to the page; the highlight stays.
reader-highlight-delete = Delete highlight
reader-highlight-copy = Copy
reader-highlight-add-note = Add note
reader-highlight-edit-note = Edit note
reader-highlight-edit-note-tip = Edit note
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } for a new line
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } for a new line. The colour of the highlight is before the note: press { $back } twice.
reader-note-cancel = Cancel
reader-note-save = Save note
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Leaves the note as it was. A new colour is kept already.
reader-note-save-spoken-tip = Keeps the note. A new colour is kept already.
# The live status after "Save note" closed the editor.
reader-note-saved = Note saved
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Highlight saved without a note
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = The highlight is now { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = { $colour } highlight made: “{ $text }”
reader-highlight-made-no-text = { $colour } highlight made
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = The highlight was not saved. { $reason }
# The error of a change that the library or this computer did not store, in the reader or, after
# the book closed, in the library window. The setting is the look of the text, the speed or the
# voice of Listen, or a closed offer. The word is one of My Words. `$reason` is one or more whole
# sentences: a message of fault.ftl. For a font, it can also be core-font-unreadable;
# core-font-not-removed shows alone. For a highlight, a note, a bookmark, a word, the place and the
# voice, it can also be core-book-gone, core-highlight-gone, core-library-newer,
# core-library-damaged, core-library-unread, core-library-unread-nameless, core-libraries-moving, core-call-not-run,
# core-secret-store-failed, client-other-mac-unreachable, client-bad-answer,
# client-cant-reach-address, client-not-readwyn, client-did-not-allow-this-mac,
# client-removed-this-mac, client-not-the-paired, client-waiting-to-allow, client-needs-to-know,
# server-level-too-low, server-removed-this-mac, server-stopped-sharing or server-call-unknown.
reader-highlight-colour-not-saved = The colour of the highlight was not saved. { $reason }
reader-highlight-not-deleted = The highlight was not deleted. { $reason }
reader-highlight-not-restored = The highlight was not restored. { $reason }
reader-note-not-saved = The note was not saved. { $reason }
reader-setting-not-saved = The setting was not saved. { $reason }
reader-font-not-removed = The font was not removed. { $reason }
reader-bookmark-not-saved = The bookmark was not saved. { $reason }
reader-bookmark-not-removed = The bookmark was not removed. { $reason }
reader-word-not-saved = The word was not saved. { $reason }
reader-word-not-removed = The word was not removed. { $reason }
reader-place-not-saved = Your place was not saved. { $reason }
# The error of a chapter that the reader needs.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
reader-chapter-not-loaded = The chapter did not load. { $reason }
# The error of the dictionary popover.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
reader-word-not-looked-up = The word was not looked up. { $reason }
# The error of "Find in book".
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
reader-search-stopped = The search stopped. { $reason }
# The errors of Listen: a start, or a play after a pause; a stop or a pause; a step to another
# sentence or another place; another voice; and the page that turns with the voice.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
reader-listen-not-started = Listening did not start. { $reason }
reader-listen-not-stopped = Listening did not stop. { $reason }
reader-listen-not-moved = Listening did not move to the other place. { $reason }
reader-listen-voice-not-changed = The voice was not changed. { $reason }
reader-listen-not-followed = The page did not follow the voice. { $reason }
# The popover of a selection.
reader-selection-add-note = Add note
reader-selection-private = No highlights in private reading
reader-selection-copy-tip = Copy { $shortcut }
reader-selection-find = Find in the book
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Look up · or hold a word
reader-selection-listen = Listen from here
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Go to the note
# A picture of the book in the whole window (design/quire/ReaderPicture.dc.html). The name
# of the view for a screen reader if the book gives no description of the picture.
reader-picture-title = Picture
# What a screen reader says after the name of a picture on the page that opens on a click
# or on Return.
reader-picture-opens = Opens the picture in the whole window
# The button at the start of the top bar, and its tooltip.
reader-picture-back = Back to the page
reader-picture-back-tip = Back to the page · Esc
# The tooltip of the button with the zoom, as "200%": it makes the picture as large as the
# window again.
reader-picture-fit = Back to fit · { $shortcut }
# What a screen reader says after the name of the view. `$larger` is the key of the zoom
# ("Ctrl++").
reader-picture-keys = Escape goes back to the page. { $larger } makes the picture larger, and the arrow keys move it.
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Notes
# The rows of the second level of the panel.
reader-text-font = Font
reader-text-spacing = Spacing
reader-text-layout = Layout
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Add
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Remove font
reader-text-add-font = Add font…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = Not on this computer
# The tooltips of the size stepper.
reader-text-smaller = Smaller text
reader-text-larger = Larger text
# The name of the page colours for a screen reader.
reader-text-page-colour = Page colour
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } of { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Follows the light or dark look of the app
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Customize
reader-text-customize-title = Customize
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Customize, font { $font }, view { $view }
reader-text-customize-tip = Opens the font, the spacing, and the layout.
# The labels of the groups of the first level.
reader-text-page = Page
reader-text-style = Style
# The note under the fonts.
reader-text-fonts-note = Atkinson is made for low vision. Lexend is made for easier reading.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Made for low vision, { $index } of { $count }
reader-text-font-easier-reading-spoken = Made for easier reading, { $index } of { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Follows the theme of the app, light or dark, { $index } of { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Line
reader-text-letters = Letters
reader-text-words = Words
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Line spacing
reader-text-letters-spoken = Letter spacing
reader-text-words-spoken = Word spacing
reader-text-view = View
reader-text-margins = Margins
reader-text-page-turn = Page turn
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Page turn, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = Less motion is on: pages fade.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Text
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Back to Text and layout
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Reset to { $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] Applies to every book on this Mac.
   *[other] Applies to every book on this computer.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Customize: the font, the spacing, and the layout. Applies to every book on this Mac.
   *[other] Customize: the font, the spacing, and the layout. Applies to every book on this computer.
}
# The status of the library window while it opens a book.
reader-opening = Opening the book
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = Not in your library
reader-file-not-in-library-tip = Nothing is saved until the book is in a library
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Add to
# The button that closes a notice of the reader.
reader-notice-dismiss = Dismiss

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Section { $number }
