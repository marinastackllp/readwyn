## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Image sans description

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Page
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Affichage en défilement

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Position dans le livre

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = p. { $page } sur { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = p. { $page } sur …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Page { $page } sur { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Page { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Pages { $first } à { $last } sur { $total }
reader-spoken-pages-counting = Pages { $first } à { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view } : { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view } : { $place }. Les pages de cet affichage sont recomptées.
reader-pages-view = Affichage en pages
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. Cette ligne est à la page { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = Aucun texte sur cette page
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] Une image et aucun texte sur cette page
    [many] { $count } images et aucun texte sur cette page
   *[other] { $count } images et aucun texte sur cette page
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] { $count } livre
    [many] { $count } livres
   *[other] { $count } livres
}
# The button of the bar of the file.
reader-add-to-library = Ajouter à « { $library } »
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Votre position n’est pas enregistrée
reader-file-place-not-saved-until-add = Votre position n’est pas enregistrée tant que vous n’ajoutez pas ce livre
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Ajoutez le livre pour conserver les surlignages
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Ajoutez le livre à une bibliothèque pour conserver un signet
# The empty list of bookmarks.
reader-file-no-bookmarks = Ajoutez le livre à une bibliothèque pour conserver un signet.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Ouvert depuis « { $library } ».
reader-opened-from-named = Ouvert depuis votre bibliothèque « { $library } ».
reader-opened-from = Ouvert depuis votre bibliothèque « { $library } ».
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = Ouvert à votre position sur votre { $device }.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } ouvre un seul livre à la fois. L’autre fichier ne s’est pas ouvert. Ouvrez-le séparément.
    [many] { -brand-name } ouvre un seul livre à la fois. Les { $count } autres fichiers ne se sont pas ouverts. Ouvrez-les un par un.
   *[other] { -brand-name } ouvre un seul livre à la fois. Les { $count } autres fichiers ne se sont pas ouverts. Ouvrez-les un par un.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] { $count } page restante dans ce chapitre
    [many] { $shown } pages restantes dans ce chapitre
   *[other] { $shown } pages restantes dans ce chapitre
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Dernière page du chapitre
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] { $count } page restante dans ce livre
    [many] { $shown } pages restantes dans ce livre
   *[other] { $shown } pages restantes dans ce livre
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = Rien n’est enregistré
reader-private-saved-page = Votre position enregistrée reste à la p. { $page }
reader-private-saved-place = Votre position enregistrée reste inchangée
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Retour à { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = p. { $page }
reader-bookmark-page-here = p. { $page } · cette page
reader-bookmark-here = cette page
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = Aucun signet en lecture privée
reader-bookmark-tip-remove = Retirer le signet · { $shortcut }
reader-bookmark-tip-add = Ajouter un signet · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Plein écran
reader-full-screen-tip = Plein écran · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Quitter le plein écran
reader-full-screen-exit-tip = Quitter le plein écran · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Plein écran. Les barres sont masquées. { $shortcut } quitte le plein écran.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Plein écran désactivé.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Marque la page { $page }
# The line of the empty list.
reader-bookmarks-empty-private = La lecture privée n’enregistre aucun signet.
reader-bookmarks-empty-place = Appuyez sur { $shortcut } pour marquer cette position.
reader-bookmarks-empty-page = Appuyez sur { $shortcut } pour marquer cette page.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · vous êtes ici
reader-contents-here = vous êtes ici

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = Aucun résultat
reader-find-position = { $current } sur { $count }
reader-find-matches = { $count ->
    [one] { $count } résultat
    [many] { $shown } résultats
   *[other] { $shown } résultats
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] { $count } résultat · sans tenir compte de la casse, même dans les mots
    [many] { $shown } résultats · sans tenir compte de la casse, même dans les mots
   *[other] { $shown } résultats · sans tenir compte de la casse, même dans les mots
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = p. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = Télécharger { $name }
reader-lookup-stop = Arrêter
reader-lookup-try-again = Réessayer
# The titles of the popover.
reader-lookup-not-ready = Aucun dictionnaire n’est prêt
reader-lookup-downloading = Téléchargement du dictionnaire { $name }
reader-lookup-ready = Le dictionnaire { $name } est prêt
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Arrêter le téléchargement du dictionnaire { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = Préparation du dictionnaire { $name }
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows n’a pas de dictionnaire intégré.
   *[other] Linux n’a pas de dictionnaire intégré.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows n’a pas de dictionnaire intégré. { $offer }
   *[other] Linux n’a pas de dictionnaire intégré. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } fonctionne hors ligne.
reader-lookup-offer-language = { $name } ({ $language }) fonctionne hors ligne.
reader-lookup-offer-size = { $name } fonctionne hors ligne : environ { $size }, à télécharger une seule fois.
reader-lookup-offer-language-size = { $name } ({ $language }) fonctionne hors ligne : environ { $size }, à télécharger une seule fois.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Prononciation : { $voice }
reader-lookup-speaking = Prononciation en cours

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Note { $label }
reader-footnote-title = Note
# The notice of a book that is on a server and not on this computer.
reader-open-away = « { $title } » n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
reader-open-away-no-title = Ce livre n’est pas disponible hors ligne. Il s’ouvrira quand sa bibliothèque sera de nouveau disponible.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, sélectionné
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = Fin du livre
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Début du livre
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Ligne { $row }, colonne { $column }
reader-caret-cell-header = Ligne { $row }, colonne { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = Surlignage { $colour }
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = Chercher « { $text } »
reader-find-label = Rechercher « { $text } » dans le livre

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normal
reader-spacing-custom = Personnalisé
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = Impossible d’ajouter « { $name } ». { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Lecture privée · rien n’est enregistré
reader-private-spoken = Lecture privée : rien n’est enregistré
# The back button of a file outside a library, and its tooltip.
reader-back-library = Bibliothèque
reader-back-library-tip = Retour à la bibliothèque
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Retour au livre
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Retour à « { $title } »
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Ferme ce livre et revient là où vous l’avez ouvert
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Table des matières
reader-find = Rechercher
reader-find-tip = Rechercher dans ce livre { $shortcut }
reader-text = Texte
reader-text-tip = Texte et mise en page
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = Les chapitres et les signets
reader-text-holds = La taille, la couleur de la page, le style, la police, l’espacement et la mise en page
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = Flèche haut et Flèche bas lisent une ligne. Page suivante tourne la page. Tab va au lien ou à la note suivante, et Retour l’ouvre. Maj avec une touche fléchée sélectionne du texte, et { $word } sélectionne un mot. { $start } va au début du livre, et { $end } va à la fin du livre. { $page } va à une page par son numéro. { $menu } ouvre le menu du texte. { $toolbar } va à la barre d’outils. { $tab ->
    [highlights] { $highlights } ouvre les surlignages du livre. F1 répète ces touches.
   *[none] F1 répète ces touches.
}
# The turn buttons beside the pages.
reader-previous-page = Page précédente
reader-next-page = Page suivante
# The text of a page that the app still lays out.
reader-loading = Chargement…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Fermer
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Fermer le panneau de la table des matières
# The tabs of the panel.
reader-contents-tab = Table des matières
reader-bookmarks-tab = Signets
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = Aucun chapitre ne porte ce nom
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] { $count } chapitre : { $first }. Flèche bas y mène.
    [many] { $count } chapitres, le premier : { $first }. Flèche bas y mène.
   *[other] { $count } chapitres, le premier : { $first }. Flèche bas y mène.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Table des matières
reader-contents-tabs = Table des matières et signets
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = Les onglets Table des matières et Signets sont en haut du panneau.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, page { $page }
reader-contents-row-page-here = { $title }, page { $page }, vous êtes ici
reader-contents-row-here = { $title }, vous êtes ici
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Parties de « { $title } »
# The title of the empty list of bookmarks.
reader-bookmarks-none = Aucun signet pour l’instant
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Retirer le signet
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab ou { $menu } mène au bouton Retirer.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Signet retiré
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Retirer le signet : { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Retirer le signet : { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Signet ajouté
reader-bookmark-added-page = Signet ajouté à la page { $page }
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Signet ajouté au début de la page { $page }, sur la double page qui va de la page { $page } à la page { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = Aucun signet pour l’instant. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Surlignages
reader-highlights-tab-tip = Surlignages { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Table des matières, signets et surlignages
reader-contents-tabs-highlights = Table des matières, signets et surlignages
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = Les onglets Table des matières, Signets et Surlignages sont en haut du panneau.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Surlignages de ce livre
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = Surlignage { $colour }, { $chapter }, page { $page } : { $text }
reader-highlight-row-spoken-about = Surlignage { $colour }, { $chapter }, vers la page { $page } : { $text }
reader-highlight-row-spoken-no-page = Surlignage { $colour }, { $chapter } : { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Note : { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Note : { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = Flèche haut et Flèche bas passent d’un surlignage à l’autre. Retour affiche le surlignage sur sa page, avec ses couleurs, sa note, Copier et Supprimer.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = Flèche haut et Flèche bas passent d’un surlignage à l’autre. Retour affiche le surlignage sur sa page.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = Aucun surlignage pour l’instant
reader-highlights-empty-line = Sélectionnez des mots sur la page, puis choisissez une couleur.
reader-highlights-empty-private = La lecture privée ne crée aucun surlignage.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = Aucun surlignage pour l’instant. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = Impossible de charger les surlignages
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = Impossible de charger les surlignages. { $reason }
reader-highlights-try-again = Réessayer
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Exporter
reader-highlights-open-in-notebook = Ouvrir dans le Carnet

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Résultat précédent { $shortcut }
reader-find-next-tip = Résultat suivant { $shortcut }
reader-find-done = Terminé
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Retour à votre position de lecture { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Revient là où vous lisiez
reader-stay-here = Rester ici
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Fait de cette page votre position de lecture, où le livre s’ouvrira la prochaine fois
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Votre position de lecture reste à { $place }. Appuyez sur Échap, puis sur Tab, pour atteindre « Retour à { $place } » et « Rester ici » dans le pied de page.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = Vous étiez à { $place }. Appuyez sur { $shortcut } pour y revenir.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Votre position de lecture est maintenant ici
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Résultat { $current } sur { $count } : { $context }
reader-find-spoken-position = Résultat { $current } sur { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Résultat { $current } sur { $count } : { $context }. Retour l’affiche sur la page.
    [many] Résultat { $current } sur { $count } : { $context }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
   *[other] Résultat { $current } sur { $count } : { $context }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
}
reader-find-spoken-position-keys = { $total ->
    [one] Résultat { $current } sur { $count }. Retour l’affiche sur la page.
    [many] Résultat { $current } sur { $count }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
   *[other] Résultat { $current } sur { $count }. Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Résultat { $current } sur { $count } : { $context } Retour l’affiche sur la page.
    [many] Résultat { $current } sur { $count } : { $context } Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
   *[other] Résultat { $current } sur { $count } : { $context } Retour l’affiche sur la page, et Retour à nouveau ou { $next } va au résultat suivant.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Aller à la page… { $shortcut } · Pages à cette taille du texte
# The title of the popover for a screen reader.
reader-go-to-page-title = Aller à la page
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Page
reader-go-to-page-go = Aller

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Écouter
reader-listen-tip = Écouter · sélectionnez un mot pour commencer là
reader-listen-stop-tip = Arrêter l’écoute
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Retour à la voix
reader-listen-back-to-voice-tip = Afficher la phrase lue
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Écouter ici
reader-listen-here-tip = Écouter depuis le haut de cette page
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = { $language } : aucune voix pour l’instant.
reader-listen-close = Fermer
# The buttons of the offer of a voice.
reader-listen-offer-stop = Arrêter
reader-listen-offer-voices = Voix…
reader-listen-offer-later = Pas maintenant
reader-listen-offer-try-again = Réessayer
reader-listen-offer-download = Télécharger
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Pause · Espace
reader-listen-play-tip = Lire · Espace
# The line of the player bar at the end of the book.
reader-listen-ended = Fin du livre
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Écoute en cours : { $voice }. La barre de lecture est sous la page : Tab l’atteint après le numéro de page.
reader-listen-started-no-voice = Écoute en cours. La barre de lecture est sous la page : Tab l’atteint après le numéro de page.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Chapitre : { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Phrase précédente
reader-listen-next = Phrase suivante
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Vitesse
reader-listen-voices = Voix…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Écoute
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Écoute, { $chapter }, { $left }
reader-listen-player-chapter = Écoute, { $chapter }
reader-listen-player-left = Écoute, { $left }
reader-listen-speed-spoken = Vitesse, { $speed }
reader-listen-voice-spoken = Voix, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Voix
reader-listen-voice-menu-book = La voix que vous choisissez ici devient la voix de ce livre.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = Le réglage Automatique a choisi la voix { $voice } : ce livre n’a pas sa propre voix. Retour fait de la voix { $voice } la voix de ce livre.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Lit le livre à voix haute : sa narration enregistrée s’il en a une, sinon une voix.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Locutions
reader-lookup-derivatives = Dérivés
reader-lookup-origin = Étymologie
# The entry of Look up for a screen reader, as one text in reading order. A part of speech
# ("noun") before its senses.
reader-lookup-spoken-part = { $name } :
# A numbered sense: its number ("2"), its labels ("informal", "countable"), and its text,
# which ends with a full stop.
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label } : { $text }
# A sense without a number (the only sense of a part of speech, or a sub-sense) with its
# labels.
reader-lookup-spoken-sense-plain-label = { $label } : { $text }
# The example of a sense, which ends with a full stop.
reader-lookup-spoken-example = Par exemple : { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = Dans l’entrée { $headword } :
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term } : { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading } : { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = Dans Mes mots
reader-lookup-save = Enregistrer dans Mes mots
reader-lookup-unsave-tip = Retirer de Mes mots
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Vous avez cherché{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] Aucune entrée dans les dictionnaires de ce Mac.
   *[other] Aucune entrée dans les dictionnaires de cet ordinateur.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Activez d’autres dictionnaires dans Dictionnaire › Réglages.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Réglages › Lecture › Chercher
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Écouter à partir d’ici
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Surligner
reader-menu-add-note = Ajouter une note
reader-menu-edit-note = Modifier la note
reader-menu-copy = Copier
reader-menu-delete-highlight = Supprimer le surlignage
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target } : « { $text } »
reader-menu-spoken-long = { $target } de « { $start } » à « { $end } »
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, avec la note « { $note } »
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, sans note : « { $text } »
reader-menu-spoken-long-no-note-first = { $target }, sans note, de « { $start } » à « { $end } »
reader-menu-target-selection = Sélection
reader-menu-target-highlight = Surlignage
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = Surlignage { $colour }
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Ajouter une note ou changer la couleur
reader-menu-edit-note-colour-spoken = Modifier la note ou changer la couleur
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Chercher le mot « { $word } »
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = Aucun texte ici. Sélectionnez du texte avec Maj et une touche fléchée, puis appuyez sur la touche de menu.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Écrire une note.
reader-find-placeholder = Rechercher dans le livre
reader-contents-placeholder = Rechercher un chapitre

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Couleur
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Surlignage
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Échap revient à la page ; le surlignage reste.
reader-highlight-delete = Supprimer le surlignage
reader-highlight-copy = Copier
reader-highlight-add-note = Ajouter une note
reader-highlight-edit-note = Modifier la note
reader-highlight-edit-note-tip = Modifier la note
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } pour une nouvelle ligne
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } pour une nouvelle ligne. La couleur du surlignage est avant la note : appuyez deux fois sur { $back }.
reader-note-cancel = Annuler
reader-note-save = Enregistrer la note
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Laisse la note telle qu’elle était. Une nouvelle couleur est déjà enregistrée.
reader-note-save-spoken-tip = Enregistre la note. Une nouvelle couleur est déjà enregistrée.
# The live status after "Save note" closed the editor.
reader-note-saved = Note enregistrée
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Surlignage enregistré sans note
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = Couleur du surlignage : { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = Surlignage { $colour } créé : « { $text } »
reader-highlight-made-no-text = Surlignage { $colour } créé
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = Le surlignage n’a pas été enregistré. { $reason }
# The popover of a selection.
reader-selection-add-note = Ajouter une note
reader-selection-private = Aucun surlignage en lecture privée
reader-selection-copy-tip = Copier { $shortcut }
reader-selection-find = Rechercher dans le livre
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Chercher · ou maintenez un mot
reader-selection-listen = Écouter à partir d’ici
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Aller à la note
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Notes
# The rows of the second level of the panel.
reader-text-font = Police
reader-text-spacing = Espacement
reader-text-layout = Mise en page
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Ajouter
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Retirer la police
reader-text-add-font = Ajouter une police…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = Absente de cet ordinateur
# The tooltips of the size stepper.
reader-text-smaller = Texte plus petit
reader-text-larger = Texte plus grand
# The name of the page colours for a screen reader.
reader-text-page-colour = Couleur de la page
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } sur { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Suit l’apparence claire ou sombre de l’app
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Personnaliser
reader-text-customize-title = Personnaliser
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Personnaliser, police { $font }, affichage { $view }
reader-text-customize-tip = Ouvre la police, l’espacement et la mise en page.
# The labels of the groups of the first level.
reader-text-page = Page
reader-text-style = Style
# The note under the fonts.
reader-text-fonts-note = Atkinson est conçue pour les personnes malvoyantes. Lexend est conçue pour faciliter la lecture.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Conçue pour les personnes malvoyantes, { $index } sur { $count }
reader-text-font-easier-reading-spoken = Conçue pour faciliter la lecture, { $index } sur { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Suit le thème de l’app, clair ou sombre, { $index } sur { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Interligne
reader-text-letters = Lettres
reader-text-words = Mots
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Interligne
reader-text-letters-spoken = Espacement des lettres
reader-text-words-spoken = Espacement des mots
reader-text-view = Affichage
reader-text-margins = Marges
reader-text-page-turn = Transition de page
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Transition de page, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = « Moins d’animations » est activé : les pages tournent en fondu.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Texte
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Retour à « Texte et mise en page »
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Revenir à { $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] S’applique à tous les livres de ce Mac.
   *[other] S’applique à tous les livres de cet ordinateur.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personnaliser : la police, l’espacement et la mise en page. S’applique à tous les livres de ce Mac.
   *[other] Personnaliser : la police, l’espacement et la mise en page. S’applique à tous les livres de cet ordinateur.
}
# The status of the library window while it opens a book.
reader-opening = Ouverture du livre
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = Pas dans votre bibliothèque
reader-file-not-in-library-tip = Rien n’est enregistré tant que le livre n’est pas dans une bibliothèque
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Ajouter à
# The button that closes a notice of the reader.
reader-notice-dismiss = Fermer

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Section { $number }
