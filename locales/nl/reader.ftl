## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Afbeelding zonder beschrijving

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Pagina
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Scrollweergave

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Leespositie in het boek

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = p. { $page } van { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = p. { $page } van …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Pagina { $page } van { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Pagina { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Pagina’s { $first } tot en met { $last } van { $total }
reader-spoken-pages-counting = Pagina’s { $first } tot en met { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. De pagina’s van deze weergave worden opnieuw geteld.
reader-pages-view = Paginaweergave
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. Deze regel staat op pagina { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = Geen tekst op deze pagina
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] Eén afbeelding en geen tekst op deze pagina
   *[other] { $count } afbeeldingen en geen tekst op deze pagina
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] 1 boek
   *[other] { $count } boeken
}
# The button of the bar of the file.
reader-add-to-library = Voeg toe aan { $library }
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Je leespositie wordt niet bewaard
reader-file-place-not-saved-until-add = Je leespositie wordt pas bewaard als je dit boek toevoegt
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Voeg het boek toe om markeringen te bewaren
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Voeg het boek toe aan een bibliotheek om een bladwijzer te bewaren
# The empty list of bookmarks.
reader-file-no-bookmarks = Voeg het boek toe aan een bibliotheek om een bladwijzer te bewaren.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Geopend vanuit { $library }.
reader-opened-from-named = Geopend vanuit je { $library }.
reader-opened-from = Geopend vanuit je bibliotheek ‘{ $library }’.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = Geopend op je leespositie van { $device }.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } opent één boek tegelijk. Het andere bestand is niet geopend. Open het afzonderlijk.
   *[other] { -brand-name } opent één boek tegelijk. De andere { $count } bestanden zijn niet geopend. Open elk bestand afzonderlijk.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] Nog 1 pagina in dit hoofdstuk
   *[other] Nog { $shown } pagina’s in dit hoofdstuk
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Laatste pagina van dit hoofdstuk
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] Nog 1 pagina in dit boek
   *[other] Nog { $shown } pagina’s in dit boek
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = Er wordt niets bewaard
reader-private-saved-page = Je bewaarde leespositie blijft op p. { $page }
reader-private-saved-place = Je bewaarde leespositie blijft ongewijzigd
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Terug naar { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · deze pagina
reader-bookmark-here = deze pagina
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = Geen bladwijzers bij privé lezen
reader-bookmark-tip-remove = Haal bladwijzer weg · { $shortcut }
reader-bookmark-tip-add = Voeg bladwijzer toe · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Volledig scherm
reader-full-screen-tip = Volledig scherm · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Verlaat volledig scherm
reader-full-screen-exit-tip = Verlaat volledig scherm · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Volledig scherm. De balken zijn verborgen. Met { $shortcut } verlaat je volledig scherm.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Volledig scherm uit.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Zet een bladwijzer bij pagina { $page }
# The line of the empty list.
reader-bookmarks-empty-private = Bij privé lezen wordt geen bladwijzer bewaard.
reader-bookmarks-empty-place = Druk op { $shortcut } om een bladwijzer op deze plek te zetten.
reader-bookmarks-empty-page = Druk op { $shortcut } om een bladwijzer bij deze pagina te zetten.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · je bent hier
reader-contents-here = je bent hier

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = Geen resultaten
reader-find-position = { $current } van { $count }
reader-find-matches = { $count ->
    [one] 1 resultaat
   *[other] { $shown } resultaten
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] 1 resultaat · hoofdletterongevoelig, ook binnen woorden
   *[other] { $shown } resultaten · hoofdletterongevoelig, ook binnen woorden
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = p. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = Download { $name }
reader-lookup-stop = Stop
reader-lookup-try-again = Probeer opnieuw
# The titles of the popover.
reader-lookup-not-ready = Geen woordenboek klaar voor gebruik
reader-lookup-downloading = { $name } wordt gedownload
reader-lookup-ready = { $name } is klaar voor gebruik
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Stop de download van { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = { $name } wordt voorbereid
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows heeft geen eigen woordenboek.
   *[other] Linux heeft geen eigen woordenboek.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows heeft geen eigen woordenboek. { $offer }
   *[other] Linux heeft geen eigen woordenboek. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } werkt offline.
reader-lookup-offer-language = { $name } werkt offline, in het { $language }.
reader-lookup-offer-size = { $name } werkt offline: eenmalig een download van ongeveer { $size }.
reader-lookup-offer-language-size = { $name } werkt offline, in het { $language }: eenmalig een download van ongeveer { $size }.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Voorlezen, { $voice }
reader-lookup-speaking = Voorlezen

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Voetnoot { $label }
reader-footnote-title = Voetnoot
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
reader-open-away-no-title = Dit boek is niet offline beschikbaar. Het opent zodra de bibliotheek weer bereikbaar is.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, geselecteerd
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = Einde van het boek
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Begin van het boek
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Rij { $row }, kolom { $column }
reader-caret-cell-header = Rij { $row }, kolom { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = Markering ({ $colour })
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = Zoek ‘{ $text }’ op
reader-find-label = Zoek ‘{ $text }’ in het boek

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normaal
reader-spacing-custom = Aangepast
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = ‘{ $name }’ kon niet worden toegevoegd. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Privé lezen · er wordt niets bewaard
reader-private-spoken = Privé lezen: er wordt niets bewaard
# The back button of a file outside a library, and its tooltip.
reader-back-library = Bibliotheek
reader-back-library-tip = Terug naar de bibliotheek
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Terug naar het boek
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Terug naar { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Sluit dit boek en gaat terug naar waar je het opende
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Inhoud
reader-find = Zoek
reader-find-tip = Zoek in dit boek { $shortcut }
reader-text = Tekst
reader-text-tip = Tekst en opmaak
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = De hoofdstukken en de bladwijzers
reader-text-holds = De grootte, de paginakleur, de stijl, het lettertype, de afstand en de opmaak
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = Met de pijltoetsen omhoog en omlaag lees je een regel. Met de Page Down-toets sla je de pagina om. Met de Tab-toets ga je naar de volgende link of voetnoot, en met de Return-toets volg je die. Met de Shift-toets en een pijltoets selecteer je tekst, en met { $word } selecteer je een woord. Met { $start } ga je naar het begin van het boek, en met { $end } naar het einde van het boek. Met { $page } ga je naar een pagina op nummer. Met { $menu } open je het menu van de tekst. Met { $toolbar } ga je naar de knoppenbalk. { $tab ->
    [highlights] Met { $highlights } open je de markeringen van het boek. F1 zegt deze toetsen opnieuw.
   *[none] F1 zegt deze toetsen opnieuw.
}
# The turn buttons beside the pages.
reader-previous-page = Vorige pagina
reader-next-page = Volgende pagina
# The text of a page that the app still lays out.
reader-loading = Laden…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Sluit
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Sluit het paneel Inhoud
# The tabs of the panel.
reader-contents-tab = Inhoud
reader-bookmarks-tab = Bladwijzers
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = Geen hoofdstuk met deze naam
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] 1 hoofdstuk: { $first }. Met de pijltoets omlaag ga je ernaartoe.
   *[other] { $count } hoofdstukken, het eerste: { $first }. Met de pijltoets omlaag ga je ernaartoe.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Inhoud
reader-contents-tabs = Inhoud en bladwijzers
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = De tabbladen Inhoud en Bladwijzers staan boven aan het paneel.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, pagina { $page }
reader-contents-row-page-here = { $title }, pagina { $page }, je bent hier
reader-contents-row-here = { $title }, je bent hier
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Onderdelen van { $title }
# The title of the empty list of bookmarks.
reader-bookmarks-none = Nog geen bladwijzers
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Haal bladwijzer weg
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Met de Tab-toets of { $menu } ga je naar ‘Haal weg’.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Bladwijzer weggehaald
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Haal bladwijzer weg: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Haal bladwijzer weg: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Bladwijzer toegevoegd
reader-bookmark-added-page = Bladwijzer toegevoegd op pagina { $page }
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Bladwijzer toegevoegd aan het begin van pagina { $page }, op de pagina’s { $page } tot en met { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = Nog geen bladwijzers. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Markeringen
reader-highlights-tab-tip = Markeringen { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Inhoud, bladwijzers en markeringen
reader-contents-tabs-highlights = Inhoud, bladwijzers en markeringen
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = De tabbladen Inhoud, Bladwijzers en Markeringen staan boven aan het paneel.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Markeringen van dit boek
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = Markering ({ $colour }), { $chapter }, pagina { $page }: { $text }
reader-highlight-row-spoken-about = Markering ({ $colour }), { $chapter }, ongeveer pagina { $page }: { $text }
reader-highlight-row-spoken-no-page = Markering ({ $colour }), { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Notitie: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Notitie: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = Met de pijltoetsen omhoog en omlaag ga je van markering naar markering. Met de Return-toets toon je de markering op de pagina, met de kleuren, de notitie, ‘Kopieer’ en ‘Verwijder markering’.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = Met de pijltoetsen omhoog en omlaag ga je van markering naar markering. Met de Return-toets toon je de markering op de pagina.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = Nog geen markeringen
reader-highlights-empty-line = Selecteer woorden op de pagina en kies daarna een kleur.
reader-highlights-empty-private = Bij privé lezen worden geen markeringen gemaakt.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = Nog geen markeringen. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = De markeringen konden niet worden geladen
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = De markeringen konden niet worden geladen. { $reason }
reader-highlights-try-again = Probeer opnieuw
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Exporteer
reader-highlights-open-in-notebook = Open in Notitieboek

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Vorig resultaat { $shortcut }
reader-find-next-tip = Volgend resultaat { $shortcut }
reader-find-done = Gereed
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Terug naar waar je las { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Gaat terug naar waar je las
reader-stay-here = Blijf hier
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Maakt deze pagina je leespositie, waar het boek de volgende keer opent
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Je leespositie blijft op { $place }. Druk op de Esc-toets en daarna op de Tab-toets om ‘Terug naar { $place }’ en ‘Blijf hier’ in de onderbalk te bereiken.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = Je was bij { $place }. Druk op { $shortcut } om daarheen terug te gaan.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Je leespositie is nu hier
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Resultaat { $current } van { $count }: { $context }
reader-find-spoken-position = Resultaat { $current } van { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Resultaat { $current } van { $count }: { $context }. Met de Return-toets toon je het op de pagina.
   *[other] Resultaat { $current } van { $count }: { $context }. Met de Return-toets toon je het op de pagina, en als je nog eens op de Return-toets of op { $next } drukt, ga je naar het volgende resultaat.
}
reader-find-spoken-position-keys = { $total ->
    [one] Resultaat { $current } van { $count }. Met de Return-toets toon je het op de pagina.
   *[other] Resultaat { $current } van { $count }. Met de Return-toets toon je het op de pagina, en als je nog eens op de Return-toets of op { $next } drukt, ga je naar het volgende resultaat.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Resultaat { $current } van { $count }: { $context } Met de Return-toets toon je het op de pagina.
   *[other] Resultaat { $current } van { $count }: { $context } Met de Return-toets toon je het op de pagina, en als je nog eens op de Return-toets of op { $next } drukt, ga je naar het volgende resultaat.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Ga naar pagina… { $shortcut } · Pagina’s bij deze tekstgrootte
# The title of the popover for a screen reader.
reader-go-to-page-title = Ga naar pagina
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Pagina
reader-go-to-page-go = Ga

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Luister
reader-listen-tip = Luister · selecteer een woord om daar te beginnen
reader-listen-stop-tip = Stop met luisteren
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Terug naar voorlezen
reader-listen-back-to-voice-tip = Toon de zin die wordt voorgelezen
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Luister vanaf hier
reader-listen-here-tip = Luister vanaf het begin van deze pagina
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = Nog geen stemmen in het { $language }.
reader-listen-close = Sluit
# The buttons of the offer of a voice.
reader-listen-offer-stop = Stop
reader-listen-offer-voices = Stemmen…
reader-listen-offer-later = Niet nu
reader-listen-offer-try-again = Probeer opnieuw
reader-listen-offer-download = Download
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Pauzeer · Spatiebalk
reader-listen-play-tip = Speel af · Spatiebalk
# The line of the player bar at the end of the book.
reader-listen-ended = Het einde van het boek
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Luisteren met { $voice }. De afspeelbalk staat onder de pagina: met de Tab-toets bereik je die na het paginanummer.
reader-listen-started-no-voice = Luisteren. De afspeelbalk staat onder de pagina: met de Tab-toets bereik je die na het paginanummer.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Hoofdstuk: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Vorige zin
reader-listen-next = Volgende zin
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Snelheid
reader-listen-voices = Stemmen…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Luisteren
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Luisteren, { $chapter }, { $left }
reader-listen-player-chapter = Luisteren, { $chapter }
reader-listen-player-left = Luisteren, { $left }
reader-listen-speed-spoken = Snelheid, { $speed }
reader-listen-voice-spoken = Stem, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Stem
reader-listen-voice-menu-book = De stem die je hier kiest, wordt de stem van dit boek.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = ‘Automatisch’ heeft { $voice } gekozen: dit boek heeft geen eigen stem. Met de Return-toets wordt { $voice } de stem van dit boek.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Leest het boek voor: de ingesproken audio als het boek die heeft, anders een stem.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Uitdrukkingen
reader-lookup-derivatives = Afleidingen
reader-lookup-origin = Herkomst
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
reader-lookup-spoken-example = Bijvoorbeeld: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = Uit het item { $headword }:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = In Mijn woorden
reader-lookup-save = Bewaar in Mijn woorden
reader-lookup-unsave-tip = Haal weg uit Mijn woorden
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Opgezocht{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] Geen item in de woordenboeken op deze Mac.
   *[other] Geen item in de woordenboeken op deze computer.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Schakel meer woordenboeken in via Woordenboek › Instellingen.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Instellingen › Lezen › Opzoeken
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Luister vanaf hier
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Markeer
reader-menu-add-note = Voeg notitie toe
reader-menu-edit-note = Wijzig notitie
reader-menu-copy = Kopieer
reader-menu-delete-highlight = Verwijder markering
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: ‘{ $text }’
reader-menu-spoken-long = { $target } van ‘{ $start }’ tot ‘{ $end }’
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, met de notitie ‘{ $note }’
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, geen notitie: ‘{ $text }’
reader-menu-spoken-long-no-note-first = { $target }, geen notitie, van ‘{ $start }’ tot ‘{ $end }’
reader-menu-target-selection = Selectie
reader-menu-target-highlight = Markering
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = Markering ({ $colour })
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Voeg notitie toe of wijzig de kleur
reader-menu-edit-note-colour-spoken = Wijzig notitie of kleur
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Zoek het woord ‘{ $word }’ op
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = Hier is geen tekst. Selecteer tekst met de Shift-toets en een pijltoets en druk daarna op de menutoets.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Schrijf notitie.
reader-find-placeholder = Zoek in het boek
reader-contents-placeholder = Zoek hoofdstuk

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Kleur
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Markering
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Met de Esc-toets ga je terug naar de pagina; de markering blijft.
reader-highlight-delete = Verwijder markering
reader-highlight-copy = Kopieer
reader-highlight-add-note = Voeg notitie toe
reader-highlight-edit-note = Wijzig notitie
reader-highlight-edit-note-tip = Wijzig notitie
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } voor een nieuwe regel
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } voor een nieuwe regel. De kleur van de markering staat vóór de notitie: druk twee keer op { $back }.
reader-note-cancel = Annuleer
reader-note-save = Bewaar notitie
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Laat de notitie zoals die was. Een nieuwe kleur is al bewaard.
reader-note-save-spoken-tip = Bewaart de notitie. Een nieuwe kleur is al bewaard.
# The live status after "Save note" closed the editor.
reader-note-saved = Notitie bewaard
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Markering bewaard zonder notitie
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = Kleur van de markering: { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = Markering ({ $colour }) gemaakt: ‘{ $text }’
reader-highlight-made-no-text = Markering ({ $colour }) gemaakt
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = De markering is niet bewaard. { $reason }
# The popover of a selection.
reader-selection-add-note = Voeg notitie toe
reader-selection-private = Geen markeringen bij privé lezen
reader-selection-copy-tip = Kopieer { $shortcut }
reader-selection-find = Zoek in het boek
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Zoek op · of houd een woord ingedrukt
reader-selection-listen = Luister vanaf hier
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Ga naar voetnoot
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Voetnoten
# The rows of the second level of the panel.
reader-text-font = Lettertype
reader-text-spacing = Afstand
reader-text-layout = Opmaak
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Voeg toe
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Haal lettertype weg
reader-text-add-font = Voeg lettertype toe…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = Niet op deze computer
# The tooltips of the size stepper.
reader-text-smaller = Kleinere tekst
reader-text-larger = Grotere tekst
# The name of the page colours for a screen reader.
reader-text-page-colour = Paginakleur
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } van { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Volgt de lichte of donkere weergave van de app
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Pas aan
reader-text-customize-title = Pas aan
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Pas aan, lettertype { $font }, weergave { $view }
reader-text-customize-tip = Opent het lettertype, de afstand en de opmaak.
# The labels of the groups of the first level.
reader-text-page = Pagina
reader-text-style = Stijl
# The note under the fonts.
reader-text-fonts-note = Atkinson is gemaakt voor slechtzienden. Lexend is gemaakt om makkelijker te lezen.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Gemaakt voor slechtzienden, { $index } van { $count }
reader-text-font-easier-reading-spoken = Gemaakt om makkelijker te lezen, { $index } van { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Volgt het thema van de app, licht of donker, { $index } van { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Regels
reader-text-letters = Letters
reader-text-words = Woorden
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Regelafstand
reader-text-letters-spoken = Letterafstand
reader-text-words-spoken = Woordafstand
reader-text-view = Weergave
reader-text-margins = Marges
reader-text-page-turn = Bladeren
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Bladeren, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = ‘Minder beweging’ staat aan: pagina’s vervagen.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Tekst
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Terug naar Tekst en opmaak
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Zet terug naar { $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] Geldt voor elk boek op deze Mac.
   *[other] Geldt voor elk boek op deze computer.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Pas aan: het lettertype, de afstand en de opmaak. Geldt voor elk boek op deze Mac.
   *[other] Pas aan: het lettertype, de afstand en de opmaak. Geldt voor elk boek op deze computer.
}
# The status of the library window while it opens a book.
reader-opening = Het boek wordt geopend
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = Niet in je bibliotheek
reader-file-not-in-library-tip = Er wordt niets bewaard tot het boek in een bibliotheek staat
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Voeg toe aan
# The button that closes a notice of the reader.
reader-notice-dismiss = Sluit

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Sectie { $number }
