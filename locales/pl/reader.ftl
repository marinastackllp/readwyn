## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Obraz bez opisu

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Strona
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Widok przewijania

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Miejsce w książce

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = str. { $page } z { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = str. { $page } z …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Strona { $page } z { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Strona { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Strony od { $first } do { $last } z { $total }
reader-spoken-pages-counting = Strony od { $first } do { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. Strony tego widoku są liczone od nowa.
reader-pages-view = Widok stron
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. Ten wiersz jest na stronie { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = Brak tekstu na tej stronie
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] Obraz, brak tekstu na tej stronie
    [few] { $count } obrazy, brak tekstu na tej stronie
    [many] { $count } obrazów, brak tekstu na tej stronie
   *[other] { $count } obrazu, brak tekstu na tej stronie
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] 1 książka
    [few] { $count } książki
    [many] { $count } książek
   *[other] { $count } książki
}
# The button of the bar of the file.
reader-add-to-library = Dodaj do biblioteki „{ $library }”
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Miejsce w książce nie jest zapisywane
reader-file-place-not-saved-until-add = Miejsce w książce nie jest zapisywane, dopóki nie dodasz tej książki
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Dodaj książkę, aby zachować zakreślenia
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Dodaj książkę do biblioteki, aby zachować zakładkę
# The empty list of bookmarks.
reader-file-no-bookmarks = Dodaj książkę do biblioteki, aby zachować zakładkę.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Otwarto z biblioteki „{ $library }”.
reader-opened-from-named = Otwarto z Twojej biblioteki „{ $library }”.
reader-opened-from = Otwarto z Twojej biblioteki „{ $library }”.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = Otwarto w miejscu w książce z Twojego urządzenia ({ $device }).
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } otwiera jedną książkę naraz. Nie otwarto drugiego pliku. Otwórz go osobno.
    [few] { -brand-name } otwiera jedną książkę naraz. Nie otwarto pozostałych { $count } plików. Otwórz każdy z nich osobno.
    [many] { -brand-name } otwiera jedną książkę naraz. Nie otwarto pozostałych { $count } plików. Otwórz każdy z nich osobno.
   *[other] { -brand-name } otwiera jedną książkę naraz. Nie otwarto pozostałych { $count } pliku. Otwórz każdy z nich osobno.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] Do końca rozdziału: 1 strona
    [few] Do końca rozdziału: { $shown } strony
    [many] Do końca rozdziału: { $shown } stron
   *[other] Do końca rozdziału: { $shown } strony
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Ostatnia strona rozdziału
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] Do końca książki: 1 strona
    [few] Do końca książki: { $shown } strony
    [many] Do końca książki: { $shown } stron
   *[other] Do końca książki: { $shown } strony
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = Nic nie jest zapisywane
reader-private-saved-page = Zapisane miejsce pozostaje na str. { $page }
reader-private-saved-place = Zapisane miejsce pozostaje bez zmian
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Wróć do { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = str. { $page }
reader-bookmark-page-here = str. { $page } · ta strona
reader-bookmark-here = ta strona
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = Brak zakładek podczas prywatnego czytania
reader-bookmark-tip-remove = Usuń zakładkę · { $shortcut }
reader-bookmark-tip-add = Dodaj zakładkę · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Pełny ekran
reader-full-screen-tip = Pełny ekran · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Wyłącz pełny ekran
reader-full-screen-exit-tip = Wyłącz pełny ekran · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Pełny ekran. Paski są ukryte. Klawisz { $shortcut } wyłącza pełny ekran.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Pełny ekran wyłączony.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Oznacza stronę { $page }
# The line of the empty list.
reader-bookmarks-empty-private = Prywatne czytanie nie zapisuje zakładek.
reader-bookmarks-empty-place = Naciśnij { $shortcut }, aby oznaczyć to miejsce.
reader-bookmarks-empty-page = Naciśnij { $shortcut }, aby oznaczyć tę stronę.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · jesteś tutaj
reader-contents-here = jesteś tutaj

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = Brak wyników
reader-find-position = { $current } z { $count }
reader-find-matches = { $count ->
    [one] 1 wynik
    [few] { $shown } wyniki
    [many] { $shown } wyników
   *[other] { $shown } wyniku
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] 1 wynik · bez względu na wielkość liter, także wewnątrz słów
    [few] { $shown } wyniki · bez względu na wielkość liter, także wewnątrz słów
    [many] { $shown } wyników · bez względu na wielkość liter, także wewnątrz słów
   *[other] { $shown } wyniku · bez względu na wielkość liter, także wewnątrz słów
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = str. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = Pobierz { $name }
reader-lookup-stop = Zatrzymaj
reader-lookup-try-again = Spróbuj ponownie
# The titles of the popover.
reader-lookup-not-ready = Żaden słownik nie jest gotowy
reader-lookup-downloading = Pobieranie słownika { $name }
reader-lookup-ready = Słownik { $name } jest gotowy
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Zatrzymaj pobieranie słownika { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = Przygotowywanie słownika { $name }
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows nie ma własnego słownika.
   *[other] Linux nie ma własnego słownika.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows nie ma własnego słownika. { $offer }
   *[other] Linux nie ma własnego słownika. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = Słownik { $name } działa offline.
reader-lookup-offer-language = Słownik { $name } działa offline (język { $language }).
reader-lookup-offer-size = Słownik { $name } działa offline: jednorazowe pobranie, około { $size }.
reader-lookup-offer-language-size = Słownik { $name } działa offline (język { $language }): jednorazowe pobranie, około { $size }.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Odczytywanie: { $voice }
reader-lookup-speaking = Odczytywanie

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Przypis { $label }
reader-footnote-title = Przypis
# The notice of a book that is on a server and not on this computer.
reader-open-away = Książka „{ $title }” nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
reader-open-away-no-title = Ta książka nie jest dostępna offline. Otworzy się, gdy jej biblioteka znów będzie dostępna.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, zaznaczone
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = Koniec książki
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Początek książki
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Wiersz { $row }, kolumna { $column }
reader-caret-cell-header = Wiersz { $row }, kolumna { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = Zakreślenie, kolor { $colour }
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = Sprawdź „{ $text }”
reader-find-label = Znajdź „{ $text }” w książce

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normalne
reader-spacing-custom = Własne
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = Nie udało się dodać czcionki „{ $name }”. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Prywatne czytanie · nic nie jest zapisywane
reader-private-spoken = Prywatne czytanie: nic nie jest zapisywane
# The back button of a file outside a library, and its tooltip.
reader-back-library = Biblioteka
reader-back-library-tip = Wróć do biblioteki
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Wróć do książki
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Wróć do książki „{ $title }”
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Zamyka tę książkę i wraca tam, skąd została otwarta
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Spis treści
reader-find = Znajdź
reader-find-tip = Znajdź w tej książce { $shortcut }
reader-text = Tekst
reader-text-tip = Tekst i układ
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = Rozdziały i zakładki
reader-text-holds = Rozmiar, kolor strony, styl, czcionka, odstępy i układ
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = Klawisze strzałek w górę i w dół odczytują wiersz. Klawisz Page Down przewraca stronę. Klawisz Tab przechodzi do następnego linku lub przypisu, a klawisz Return go otwiera. Klawisz Shift z klawiszem strzałki zaznacza tekst, a skrót { $word } zaznacza słowo. Skrót { $start } przechodzi na początek książki, a skrót { $end } – na koniec książki. Skrót { $page } przechodzi do strony o podanym numerze. Skrót { $menu } otwiera menu tekstu. Skrót { $toolbar } przechodzi do paska narzędzi. { $tab ->
    [highlights] Skrót { $highlights } otwiera zakreślenia książki. Klawisz F1 ponownie odczytuje te klawisze.
   *[none] Klawisz F1 ponownie odczytuje te klawisze.
}
# The turn buttons beside the pages.
reader-previous-page = Poprzednia strona
reader-next-page = Następna strona
# The text of a page that the app still lays out.
reader-loading = Wczytywanie…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Zamknij
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Zamknij panel spisu treści
# The tabs of the panel.
reader-contents-tab = Spis treści
reader-bookmarks-tab = Zakładki
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = Brak rozdziału o tej nazwie
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] 1 rozdział: { $first }. Klawisz strzałki w dół przechodzi do niego.
    [few] { $count } rozdziały, pierwszy: { $first }. Klawisz strzałki w dół przechodzi do nich.
    [many] { $count } rozdziałów, pierwszy: { $first }. Klawisz strzałki w dół przechodzi do nich.
   *[other] { $count } rozdziału, pierwszy: { $first }. Klawisz strzałki w dół przechodzi do nich.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Spis treści
reader-contents-tabs = Spis treści i zakładki
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = Karty „Spis treści” i „Zakładki” są u góry panelu.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, strona { $page }
reader-contents-row-page-here = { $title }, strona { $page }, jesteś tutaj
reader-contents-row-here = { $title }, jesteś tutaj
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Części: { $title }
# The title of the empty list of bookmarks.
reader-bookmarks-none = Nie ma jeszcze zakładek
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Usuń zakładkę
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Klawisz Tab lub skrót { $menu } przechodzi do przycisku „Usuń”.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Usunięto zakładkę
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Usuń zakładkę: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Usuń zakładkę: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Dodano zakładkę
reader-bookmark-added-page = Dodano zakładkę na stronie { $page }
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Dodano zakładkę na początku strony { $page }, na rozkładówce stron od { $page } do { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = Nie ma jeszcze zakładek. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Zakreślenia
reader-highlights-tab-tip = Zakreślenia { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Spis treści, zakładki i zakreślenia
reader-contents-tabs-highlights = Spis treści, zakładki i zakreślenia
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = Karty „Spis treści”, „Zakładki” i „Zakreślenia” są u góry panelu.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Zakreślenia w tej książce
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = Zakreślenie, kolor { $colour }, { $chapter }, strona { $page }: { $text }
reader-highlight-row-spoken-about = Zakreślenie, kolor { $colour }, { $chapter }, około strony { $page }: { $text }
reader-highlight-row-spoken-no-page = Zakreślenie, kolor { $colour }, { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Notatka: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Notatka: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = Klawisze strzałek w górę i w dół przechodzą od zakreślenia do zakreślenia. Klawisz Return pokazuje zakreślenie na jego stronie, z kolorami, notatką oraz przyciskami „Kopiuj” i „Usuń zakreślenie”.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = Klawisze strzałek w górę i w dół przechodzą od zakreślenia do zakreślenia. Klawisz Return pokazuje zakreślenie na jego stronie.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = Nie ma jeszcze zakreśleń
reader-highlights-empty-line = Zaznacz słowa na stronie, a potem wybierz kolor.
reader-highlights-empty-private = Prywatne czytanie nie tworzy zakreśleń.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = Nie ma jeszcze zakreśleń. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = Nie udało się wczytać zakreśleń
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = Nie udało się wczytać zakreśleń. { $reason }
reader-highlights-try-again = Spróbuj ponownie
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Eksportuj
reader-highlights-open-in-notebook = Otwórz w Notatniku

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Poprzedni wynik { $shortcut }
reader-find-next-tip = Następny wynik { $shortcut }
reader-find-done = Gotowe
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Wróć do miejsca czytania { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Wraca do miejsca czytania
reader-stay-here = Zostań tutaj
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Ustawia tę stronę jako miejsce w książce: tu książka otworzy się następnym razem
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Twoje miejsce w książce pozostaje na { $place }. Naciśnij klawisz Esc, a potem klawisz Tab, aby przejść do przycisków „Wróć do { $place }” i „Zostań tutaj” w stopce.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = Czytanie było na { $place }. Naciśnij { $shortcut }, aby tam wrócić.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Twoje miejsce w książce jest teraz tutaj
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Wynik { $current } z { $count }: { $context }
reader-find-spoken-position = Wynik { $current } z { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie.
    [few] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
    [many] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
   *[other] Wynik { $current } z { $count }: { $context }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
}
reader-find-spoken-position-keys = { $total ->
    [one] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie.
    [few] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
    [many] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
   *[other] Wynik { $current } z { $count }. Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie.
    [few] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
    [many] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
   *[other] Wynik { $current } z { $count }: { $context } Klawisz Return pokazuje go na stronie, a ponowne naciśnięcie klawisza Return lub skrót { $next } przechodzi do następnego wyniku.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Idź do strony… { $shortcut } · Strony przy tym rozmiarze tekstu
# The title of the popover for a screen reader.
reader-go-to-page-title = Idź do strony
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Strona
reader-go-to-page-go = Przejdź

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Słuchaj
reader-listen-tip = Słuchaj · zaznacz słowo, aby zacząć od niego
reader-listen-stop-tip = Zatrzymaj słuchanie
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Wróć do zdania
reader-listen-back-to-voice-tip = Pokaż odczytywane zdanie
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Słuchaj stąd
reader-listen-here-tip = Słuchaj od początku tej strony
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = Nie ma jeszcze głosów (język { $language }).
reader-listen-close = Zamknij
# The buttons of the offer of a voice.
reader-listen-offer-stop = Zatrzymaj
reader-listen-offer-voices = Głosy…
reader-listen-offer-later = Nie teraz
reader-listen-offer-try-again = Spróbuj ponownie
reader-listen-offer-download = Pobierz
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Wstrzymaj · Spacja
reader-listen-play-tip = Odtwórz · Spacja
# The line of the player bar at the end of the book.
reader-listen-ended = Koniec książki
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Słuchanie: { $voice }. Pasek odtwarzacza jest pod stroną: klawisz Tab przechodzi do niego po numerze strony.
reader-listen-started-no-voice = Słuchanie. Pasek odtwarzacza jest pod stroną: klawisz Tab przechodzi do niego po numerze strony.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Rozdział: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Poprzednie zdanie
reader-listen-next = Następne zdanie
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Szybkość
reader-listen-voices = Głosy…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Słuchanie
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Słuchanie, { $chapter }, { $left }
reader-listen-player-chapter = Słuchanie, { $chapter }
reader-listen-player-left = Słuchanie, { $left }
reader-listen-speed-spoken = Szybkość, { $speed }
reader-listen-voice-spoken = Głos, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Głos
reader-listen-voice-menu-book = Głos wybrany tutaj staje się głosem tej książki.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = Automatycznie wybrano głos { $voice }: ta książka nie ma własnego głosu. Klawisz Return ustawia { $voice } jako głos tej książki.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Odczytuje książkę na głos: odtwarza jej nagraną narrację, jeśli ją ma, a jeśli nie – używa głosu.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Wyrażenia
reader-lookup-derivatives = Wyrazy pochodne
reader-lookup-origin = Pochodzenie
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
reader-lookup-spoken-example = Na przykład: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = Z hasła { $headword }:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = Na liście „Moje słowa”
reader-lookup-save = Zapisz na liście „Moje słowa”
reader-lookup-unsave-tip = Usuń z listy „Moje słowa”
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Sprawdzane słowo:{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] Brak hasła w słownikach na tym Macu.
   *[other] Brak hasła w słownikach na tym komputerze.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Włącz więcej słowników w menu Słownik › Ustawienia.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Ustawienia › Czytanie › Sprawdzanie w słowniku
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Słuchaj od tego miejsca
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Zakreśl
reader-menu-add-note = Dodaj notatkę
reader-menu-edit-note = Edytuj notatkę
reader-menu-copy = Kopiuj
reader-menu-delete-highlight = Usuń zakreślenie
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: „{ $text }”
reader-menu-spoken-long = { $target } od „{ $start }” do „{ $end }”
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, z notatką „{ $note }”
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, bez notatki: „{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, bez notatki, od „{ $start }” do „{ $end }”
reader-menu-target-selection = Zaznaczenie
reader-menu-target-highlight = Zakreślenie
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = Zakreślenie, kolor { $colour }
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Dodaj notatkę lub zmień kolor
reader-menu-edit-note-colour-spoken = Edytuj notatkę lub zmień kolor
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Sprawdź słowo „{ $word }”
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = Brak tekstu w tym miejscu. Zaznacz tekst klawiszem Shift i klawiszem strzałki, a potem naciśnij klawisz menu.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Napisz notatkę.
reader-find-placeholder = Szukaj w książce
reader-contents-placeholder = Znajdź rozdział

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Kolor
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Zakreślenie
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Klawisz Esc wraca do strony; zakreślenie zostaje.
reader-highlight-delete = Usuń zakreślenie
reader-highlight-copy = Kopiuj
reader-highlight-add-note = Dodaj notatkę
reader-highlight-edit-note = Edytuj notatkę
reader-highlight-edit-note-tip = Edytuj notatkę
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } – nowy wiersz
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = Skrót { $shortcut } – nowy wiersz. Kolor zakreślenia jest przed notatką: naciśnij dwa razy skrót { $back }.
reader-note-cancel = Anuluj
reader-note-save = Zapisz notatkę
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Zostawia notatkę bez zmian. Nowy kolor jest już zapisany.
reader-note-save-spoken-tip = Zapisuje notatkę. Nowy kolor jest już zapisany.
# The live status after "Save note" closed the editor.
reader-note-saved = Zapisano notatkę
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Zapisano zakreślenie bez notatki
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = Nowy kolor zakreślenia: { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = Utworzono zakreślenie, kolor { $colour }: „{ $text }”
reader-highlight-made-no-text = Utworzono zakreślenie, kolor { $colour }
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = Nie zapisano zakreślenia. { $reason }
# The popover of a selection.
reader-selection-add-note = Dodaj notatkę
reader-selection-private = Brak zakreśleń podczas prywatnego czytania
reader-selection-copy-tip = Kopiuj { $shortcut }
reader-selection-find = Znajdź w książce
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Sprawdź · lub przytrzymaj słowo
reader-selection-listen = Słuchaj od tego miejsca
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Przejdź do przypisu
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Przypisy
# The rows of the second level of the panel.
reader-text-font = Czcionka
reader-text-spacing = Odstępy
reader-text-layout = Układ
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Dodaj
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Usuń czcionkę
reader-text-add-font = Dodaj czcionkę…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = Brak na tym komputerze
# The tooltips of the size stepper.
reader-text-smaller = Mniejszy tekst
reader-text-larger = Większy tekst
# The name of the page colours for a screen reader.
reader-text-page-colour = Kolor strony
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } z { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Według jasnego lub ciemnego wyglądu aplikacji
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Dostosuj
reader-text-customize-title = Dostosuj
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Dostosuj, czcionka { $font }, widok { $view }
reader-text-customize-tip = Otwiera ustawienia czcionki, odstępów i układu.
# The labels of the groups of the first level.
reader-text-page = Strona
reader-text-style = Styl
# The note under the fonts.
reader-text-fonts-note = Czcionka Atkinson jest przeznaczona dla osób słabowidzących. Czcionka Lexend ułatwia czytanie.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Dla osób słabowidzących, { $index } z { $count }
reader-text-font-easier-reading-spoken = Ułatwia czytanie, { $index } z { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Według motywu aplikacji, jasnego lub ciemnego, { $index } z { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Wiersze
reader-text-letters = Litery
reader-text-words = Słowa
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Odstęp między wierszami
reader-text-letters-spoken = Odstęp między literami
reader-text-words-spoken = Odstęp między słowami
reader-text-view = Widok
reader-text-margins = Marginesy
reader-text-page-turn = Przewracanie stron
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Przewracanie stron, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = Opcja „Mniej ruchu” jest włączona: strony zmieniają się przez przenikanie.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Tekst
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Wróć do panelu „Tekst i układ”
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Przywróć styl { $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] Dotyczy wszystkich książek na tym Macu.
   *[other] Dotyczy wszystkich książek na tym komputerze.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Dostosuj: czcionka, odstępy i układ. Dotyczy wszystkich książek na tym Macu.
   *[other] Dostosuj: czcionka, odstępy i układ. Dotyczy wszystkich książek na tym komputerze.
}
# The status of the library window while it opens a book.
reader-opening = Otwieranie książki
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = Poza Twoją biblioteką
reader-file-not-in-library-tip = Nic nie jest zapisywane, dopóki książka nie trafi do biblioteki
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Dodaj do
# The button that closes a notice of the reader.
reader-notice-dismiss = Zamknij

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Sekcja { $number }
