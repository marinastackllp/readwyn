reader-image-no-description = Image without a description

reader-page-document = Page
reader-scroll-document = Scroll view

reader-math-part = { $words } { $role }

reader-track = Place in the book

reader-page-line = p. { $page } of { $total }
reader-page-line-counting = p. { $page } of …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Page { $page } of { $total }
reader-spoken-page-counting = Page { $page }
reader-spoken-pages-of = Pages { $first } to { $last } of { $total }
reader-spoken-pages-counting = Pages { $first } to { $last }
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. The pages of this view are counted again.
reader-pages-view = Pages view
reader-spoken-place-caret = { $place }. This line is on page { $page }.
reader-page-no-text = No text on this page
reader-page-images-no-text = { $count ->
    [one] An image, and no text on this page
   *[other] { $count } images, and no text on this page
}

reader-add-target-books = { $count ->
    [one] 1 book
   *[other] { $count } books
}
reader-add-to-library = Add to { $library }
reader-file-place-not-saved = Your place is not saved
reader-file-place-not-saved-until-add = Your place is not saved until you add this book
reader-file-no-highlights = Add the book to keep highlights
reader-file-no-bookmark-tip = Add the book to a library to keep a bookmark
reader-file-no-bookmarks = Add the book to a library to keep a bookmark.
reader-opened-from-own = Opened from { $library }.
reader-opened-from-named = Opened from your { $library }.
reader-opened-from = Opened from your { $library } library.
reader-opened-at-device-place = Opened at your place from { $device }.
reader-other-files = { $count ->
    [one] { -brand-name } opens one book at a time. The other file did not open. Open it on its own.
   *[other] { -brand-name } opens one book at a time. The other { $count } files did not open. Open each on its own.
}

reader-pages-left-chapter = { $count ->
    [one] 1 page left in chapter
   *[other] { $shown } pages left in chapter
}
reader-pages-left-chapter-last = Last page in chapter
reader-pages-left-book = { $count ->
    [one] 1 page left in book
   *[other] { $shown } pages left in book
}
reader-private-nothing-saved = Nothing is saved
reader-private-saved-page = Your saved place stays at p. { $page }
reader-private-saved-place = Your saved place stays where it was
reader-back-to-place = Back to { $place }

reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · this page
reader-bookmark-here = this page
reader-bookmark-tip-private = No bookmarks in private reading
reader-bookmark-tip-remove = Remove bookmark · { $shortcut }
reader-bookmark-tip-add = Add bookmark · { $shortcut }
reader-full-screen = Full screen
reader-full-screen-tip = Full screen · { $shortcut }
reader-full-screen-exit = Exit full screen
reader-full-screen-exit-tip = Exit full screen · { $shortcut }
reader-full-screen-spoken = Full screen. The bars are hidden. { $shortcut } leaves full screen.
reader-full-screen-left = Full screen off.
reader-bookmark-marks-page = Marks page { $page }
reader-bookmarks-empty-private = Private reading saves no bookmark.
reader-bookmarks-empty-place = Press { $shortcut } to mark this place.
reader-bookmarks-empty-page = Press { $shortcut } to mark this page.

reader-contents-page-here = { $page } · you are here
reader-contents-here = you are here

reader-find-no-matches = No matches
reader-find-position = { $current } of { $count }
reader-find-matches = { $count ->
    [one] 1 match
   *[other] { $shown } matches
}
reader-find-count = { $count ->
    [one] 1 match · in any case, also inside words
   *[other] { $shown } matches · in any case, also inside words
}
reader-find-place-page = p. { $page }

reader-lookup-download = Download { $name }
reader-lookup-stop = Stop
reader-lookup-try-again = Try again
reader-lookup-not-ready = No dictionary is ready
reader-lookup-downloading = Downloading { $name }
reader-lookup-ready = { $name } is ready
reader-lookup-stop-spoken = Stop downloading { $name }
reader-lookup-getting-ready-spoken = Getting { $name } ready
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows has no dictionary of its own.
   *[other] Linux has no dictionary of its own.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows has no dictionary of its own. { $offer }
   *[other] Linux has no dictionary of its own. { $offer }
}
reader-lookup-offer = { $name } works offline.
reader-lookup-offer-language = { $name } works offline, in { $language }.
reader-lookup-offer-size = { $name } works offline: about { $size }, once.
reader-lookup-offer-language-size = { $name } works offline, in { $language }: about { $size }, once.
reader-lookup-speaking-voice = Speaking, { $voice }
reader-lookup-speaking = Speaking

reader-footnote-title-label = Note { $label }
reader-footnote-title = Note
reader-open-away = { $title } is not available offline. It opens when its library is back.
reader-open-away-no-title = This book is not available offline. It opens when its library is back.
reader-key-selected = { $words }, selected
reader-end-of-book = End of the book
reader-start-of-book = Start of the book
reader-caret-cell = Row { $row }, column { $column }
reader-caret-cell-header = Row { $row }, column { $column }, { $header }
reader-caret-highlight = { $colour } highlight
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = Look up “{ $text }”
reader-find-label = Find “{ $text }” in the book

reader-text-size = { $size } pt
reader-spacing-normal = Normal
reader-spacing-custom = Custom
reader-font-failed = Could not add “{ $name }”. { $reason }

reader-private = Private reading · nothing is saved
reader-private-spoken = Private reading: nothing is saved
reader-back-library = Library
reader-back-library-tip = Back to the library
reader-back-book-tip = Back to the book
reader-back-book-spoken = Back to { $title }
reader-back-book-spoken-tip = Closes this book and goes back to where you opened it
reader-aa = Aa
reader-contents = Contents
reader-find = Find
reader-find-tip = Find in this book { $shortcut }
reader-text = Text
reader-text-tip = Text and layout
reader-contents-holds = The chapters and the bookmarks
reader-text-holds = The size, the page colour, the style, the font, the spacing, and the layout
reader-keys-spoken = Up and Down read a line. Page Down turns the page. Tab goes to the next link or note, and Return follows it. Shift with an arrow key selects text, and { $word } selects a word. { $start } goes to the start of the book, and { $end } goes to the end of the book. { $page } goes to a page by its number. { $menu } opens the menu of the text. { $toolbar } goes to the toolbar. { $tab ->
    [highlights] { $highlights } opens the highlights of the book. F1 says these keys again.
   *[none] F1 says these keys again.
}
reader-previous-page = Previous page
reader-next-page = Next page
reader-loading = Loading…

reader-contents-close = Close
reader-contents-close-spoken = Close the contents panel
reader-contents-tab = Contents
reader-bookmarks-tab = Bookmarks
reader-contents-no-match = No chapter has this name
reader-contents-filter-spoken = { $count ->
    [one] 1 chapter: { $first }. Down goes to it.
   *[other] { $count } chapters, the first: { $first }. Down goes to them.
}
reader-contents-panel = Contents
reader-contents-tabs = Contents and bookmarks
reader-contents-panel-spoken = The tabs Contents and Bookmarks are at the top of the panel.
reader-contents-row-page = { $title }, page { $page }
reader-contents-row-page-here = { $title }, page { $page }, you are here
reader-contents-row-here = { $title }, you are here
reader-contents-parts = Parts of { $title }
reader-bookmarks-none = No bookmarks yet
reader-bookmark-remove-tip = Remove bookmark
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Tab or { $menu } goes to Remove.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Bookmark removed
reader-bookmark-remove-spoken = Remove bookmark: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Remove bookmark: { $title }
reader-bookmark-added = Bookmark added
reader-bookmark-added-page = Bookmark added on page { $page }
reader-bookmark-added-spread = Bookmark added at the start of page { $page }, on the spread of pages { $page } to { $last }
reader-bookmarks-none-spoken = No bookmarks yet. { $line }
reader-highlights-tab = Highlights
reader-highlights-tab-tip = Highlights { $shortcut }
reader-contents-panel-highlights = Contents, bookmarks, and highlights
reader-contents-tabs-highlights = Contents, bookmarks, and highlights
reader-contents-panel-highlights-spoken = The tabs Contents, Bookmarks, and Highlights are at the top of the panel.
reader-highlights-list = Highlights of this book
reader-highlight-row-spoken = { $colour } highlight, { $chapter }, page { $page }: { $text }
reader-highlight-row-spoken-about = { $colour } highlight, { $chapter }, page about { $page }: { $text }
reader-highlight-row-spoken-no-page = { $colour } highlight, { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. Note: { $note }
reader-highlight-row-spoken-note-ended = { $row } Note: { $note }
reader-highlight-row-keys = Up and Down go from highlight to highlight. Return shows the highlight on its page, with its colours, its note, Copy, and Delete.
reader-highlight-row-keys-private = Up and Down go from highlight to highlight. Return shows the highlight on its page.
reader-highlights-none = No highlights yet
reader-highlights-empty-line = Select words on the page, then choose a colour.
reader-highlights-empty-private = Private reading makes no highlight.
reader-highlights-none-spoken = No highlights yet. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] This copy does not have your highlight
   *[other] This copy does not have your { $count } highlights
}
reader-highlights-not-loaded = The highlights did not load
reader-highlights-not-loaded-spoken = The highlights did not load. { $reason }
reader-highlights-try-again = Try again
reader-highlights-export = Export
reader-highlights-open-in-notebook = Open in Notebook

reader-find-previous-tip = Previous match { $shortcut }
reader-find-next-tip = Next match { $shortcut }
reader-find-done = Done
reader-back-tip = Back to where you were reading { $shortcut }
reader-back-spoken-tip = Goes back to where you were reading
reader-stay-here = Stay here
reader-stay-spoken-tip = Makes this page your reading place, where the book opens next time
reader-back-kept = Your reading place stays at { $place }. Press Escape, then Tab, to reach Back to { $place } and Stay here in the footer.
reader-back-offered = You were at { $place }. Press { $shortcut } to go back there.
reader-stayed = Your reading place is now here
reader-find-spoken-match = Match { $current } of { $count }: { $context }
reader-find-spoken-position = Match { $current } of { $count }
reader-find-spoken-match-keys = { $total ->
    [one] Match { $current } of { $count }: { $context }. Return shows it on the page.
   *[other] Match { $current } of { $count }: { $context }. Return shows it on the page, and Return again or { $next } goes to the next match.
}
reader-find-spoken-position-keys = { $total ->
    [one] Match { $current } of { $count }. Return shows it on the page.
   *[other] Match { $current } of { $count }. Return shows it on the page, and Return again or { $next } goes to the next match.
}
reader-find-spoken-match-keys-ended = { $total ->
    [one] Match { $current } of { $count }: { $context } Return shows it on the page.
   *[other] Match { $current } of { $count }: { $context } Return shows it on the page, and Return again or { $next } goes to the next match.
}

reader-go-to-page-pages-tip = Go to page… { $shortcut } · Pages at this text size
reader-go-to-page-title = Go to page
reader-go-to-page-field = Page
reader-go-to-page-go = Go

reader-listen = Listen
reader-listen-tip = Listen · select a word to start there
reader-listen-stop-tip = Stop listening
reader-listen-back-to-voice = Back to voice
reader-listen-back-to-voice-tip = Show the sentence that is read
reader-listen-here = Listen here
reader-listen-here-tip = Listen from the top of this page
reader-listen-no-voices = No voices for { $language } yet.
reader-listen-close = Close
reader-listen-offer-stop = Stop
reader-listen-offer-voices = Voices…
reader-listen-offer-later = Not now
reader-listen-offer-try-again = Try again
reader-listen-offer-download = Download
reader-listen-pause-tip = Pause · Space
reader-listen-play-tip = Play · Space
reader-listen-ended = The end of the book
reader-listen-started = Listening with { $voice }. The player bar is under the page: Tab reaches it after the page number.
reader-listen-started-no-voice = Listening. The player bar is under the page: Tab reaches it after the page number.
reader-listen-chapter = Chapter: { $title }
reader-listen-previous = Previous sentence
reader-listen-next = Next sentence
reader-listen-speed = Speed
reader-listen-voices = Voices…
reader-listen-player = Listening
reader-listen-player-chapter-left = Listening, { $chapter }, { $left }
reader-listen-player-chapter = Listening, { $chapter }
reader-listen-player-left = Listening, { $left }
reader-listen-speed-spoken = Speed, { $speed }
reader-listen-voice-spoken = Voice, { $voice }
reader-listen-voice-menu = Voice
reader-listen-voice-menu-book = The voice that you choose here becomes the voice of this book.
reader-listen-voice-automatic-tip = Automatic picked { $voice }: this book has no voice of its own. Return makes { $voice } the voice of this book.
reader-listen-spoken-tip = Reads the book aloud: its recorded narration if it has one, else a voice.

reader-lookup-phrases = Phrases
reader-lookup-derivatives = Derivatives
reader-lookup-origin = Origin
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = For example: { $example }
reader-lookup-spoken-parent = From the entry { $headword }:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = In My Words
reader-lookup-save = Save to My Words
reader-lookup-unsave-tip = Remove from My Words
reader-lookup-looked-up = Looked up{ " " }
reader-lookup-no-entry = { $system ->
    [mac] No entry in the dictionaries on this Mac.
   *[other] No entry in the dictionaries on this computer.
}
reader-lookup-turn-on-more = Turn on more dictionaries in Dictionary › Settings.
reader-lookup-settings-path = Settings › Reading › Look up
reader-lookup-listen-tip = Listen from here
reader-menu-highlight = Highlight
reader-menu-add-note = Add note
reader-menu-edit-note = Edit note
reader-menu-copy = Copy
reader-menu-delete-highlight = Delete highlight
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } from “{ $start }” to “{ $end }”
reader-menu-spoken-note = { $menu }, with the note “{ $note }”
reader-menu-spoken-no-note-first = { $target }, no note: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, no note, from “{ $start }” to “{ $end }”
reader-menu-target-selection = Selection
reader-menu-target-highlight = Highlight
reader-menu-target-highlight-colour = { $colour } highlight
reader-menu-add-note-colour-spoken = Add note or change the colour
reader-menu-edit-note-colour-spoken = Edit note or change the colour
reader-menu-look-up-spoken = Look up the word “{ $word }”
reader-menu-no-text = No text here. Select text with Shift and an arrow key, then press the menu key.
reader-note-placeholder = Write a note.
reader-find-placeholder = Search in the book
reader-contents-placeholder = Find a chapter

reader-highlight-colour = Colour
reader-highlight-popover = Highlight
reader-highlight-popover-spoken = Escape goes back to the page; the highlight stays.
reader-highlight-delete = Delete highlight
reader-highlight-copy = Copy
reader-highlight-add-note = Add note
reader-highlight-edit-note = Edit note
reader-highlight-edit-note-tip = Edit note
reader-note-new-line = { $shortcut } for a new line
reader-note-editor-spoken = { $shortcut } for a new line. The colour of the highlight is before the note: press { $back } twice.
reader-note-cancel = Cancel
reader-note-save = Save note
reader-note-cancel-spoken-tip = Leaves the note as it was. A new colour is kept already.
reader-note-save-spoken-tip = Keeps the note. A new colour is kept already.
reader-note-saved = Note saved
reader-highlight-saved-no-note = Highlight saved without a note
reader-highlight-colour-saved = The highlight is now { $colour }
reader-highlight-made = { $colour } highlight made: “{ $text }”
reader-highlight-made-no-text = { $colour } highlight made
reader-highlight-not-saved = The highlight was not saved. { $reason }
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
reader-chapter-not-loaded = The chapter did not load. { $reason }
reader-word-not-looked-up = The word was not looked up. { $reason }
reader-search-stopped = The search stopped. { $reason }
reader-listen-not-started = Listening did not start. { $reason }
reader-listen-not-stopped = Listening did not stop. { $reason }
reader-listen-not-moved = Listening did not move to the other place. { $reason }
reader-listen-voice-not-changed = The voice was not changed. { $reason }
reader-listen-not-followed = The page did not follow the voice. { $reason }
reader-selection-add-note = Add note
reader-selection-private = No highlights in private reading
reader-selection-copy-tip = Copy { $shortcut }
reader-selection-find = Find in the book
reader-selection-look-up = Look up · or hold a word
reader-selection-listen = Listen from here
reader-footnote-go-to-note = Go to the note
reader-picture-title = Picture
reader-picture-opens = Opens the picture in the whole window
reader-picture-back = Back to the page
reader-picture-back-tip = Back to the page · Esc
reader-picture-fit = Back to fit · { $shortcut }
reader-picture-keys = Escape goes back to the page. { $larger } makes the picture larger, and the arrow keys move it.
reader-notes-heading = Notes
reader-text-font = Font
reader-text-spacing = Spacing
reader-text-layout = Layout
reader-text-add-font-prompt = Add
reader-text-remove-font = Remove font
reader-text-add-font = Add font…
reader-text-font-missing = Not on this computer
reader-text-smaller = Smaller text
reader-text-larger = Larger text
reader-text-page-colour = Page colour
reader-text-choice-place-spoken = { $index } of { $count }
reader-text-page-app-tip = Follows the light or dark look of the app
reader-text-customize-row = Customize
reader-text-customize-title = Customize
reader-text-customize-spoken = Customize, font { $font }, view { $view }
reader-text-customize-tip = Opens the font, the spacing, and the layout.
reader-text-page = Page
reader-text-style = Style
reader-text-fonts-note = Atkinson is made for low vision. Lexend is made for easier reading.
reader-text-font-low-vision-spoken = Made for low vision, { $index } of { $count }
reader-text-font-easier-reading-spoken = Made for easier reading, { $index } of { $count }
reader-text-page-app-spoken = Follows the theme of the app, light or dark, { $index } of { $count }
reader-text-line = Line
reader-text-letters = Letters
reader-text-words = Words
reader-text-line-spoken = Line spacing
reader-text-letters-spoken = Letter spacing
reader-text-words-spoken = Word spacing
reader-text-view = View
reader-text-margins = Margins
reader-text-page-turn = Page turn
reader-text-turn-spoken = Page turn, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = Less motion is on: pages fade.
reader-text-back = Text
reader-text-back-spoken = Back to Text and layout
reader-text-reset-to-style = Reset to { $style }
reader-text-applies = { $system ->
    [mac] Applies to every book on this Mac.
   *[other] Applies to every book on this computer.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Customize: the font, the spacing, and the layout. Applies to every book on this Mac.
   *[other] Customize: the font, the spacing, and the layout. Applies to every book on this computer.
}
reader-opening = Opening the book
reader-file-not-in-library = Not in your library
reader-file-not-in-library-tip = Nothing is saved until the book is in a library
reader-add-menu-heading = Add to
reader-notice-dismiss = Dismiss

reader-toc-section = Section { $number }
