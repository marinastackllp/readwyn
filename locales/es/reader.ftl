## The reader (design/quire/Reader*.dc.html).

# The name that a screen reader says for an image of a book that has no description.
reader-image-no-description = Imagen sin descripción

# The name that a screen reader says for the document of the page of a book. While a
# screen reader reads, the document holds the text of the whole chapter.
reader-page-document = Página
# The name of the same document in the view Scroll: the screen reader hears that the view
# now scrolls.
reader-scroll-document = Vista de desplazamiento

# What VoiceOver says for a part of a formula: the words of the part, then the name of its
# role. For example "a plus b numerator".
reader-math-part = { $words } { $role }

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
reader-track = Punto de lectura del libro

## The footer of the reader (design/quire/Reader.dc.html, design/quire/ReaderPrivate.dc.html).

# The page under the pages, and the pages of the book once the app counted them.
reader-page-line = pág. { $page } de { $total }
# The page under the pages while the app counts the pages of the book
# (design/quire/ReaderCounting.dc.html).
reader-page-line-counting = pág. { $page } de …
# The place that a screen reader says after a page turn: the pages in words, then the
# percent ("Page 12 of 300, 4%").
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Página { $page } de { $total }
# While the app counts the pages of the book: the place says no total yet, and the footer
# says it again once the total is known (`ryn_view::reader::folio::SpokenPlace`).
reader-spoken-page-counting = Página { $page }
# A spread of two pages: two pages of a book side by side, or two pages of a comic.
reader-spoken-pages-of = Páginas { $first } a { $last } de { $total }
reader-spoken-pages-counting = Páginas { $first } a { $last }
# The first place after a change of the view names the view (`$view` is "Scroll view" or
# "Pages view"): the pages of the view Scroll are counted again ("Scroll view: Page 226,
# 28%").
reader-spoken-place-in-view = { $view }: { $place }
# The same before the total of the pages of the new view is known.
reader-spoken-place-in-view-counting = { $view }: { $place }. Las páginas de esta vista se vuelven a contar.
reader-pages-view = Vista de páginas
# The place of the page on a spread of two pages, for Where Am I of a screen reader, when the
# caret is on the second page (`$place` is "Pages 12 to 13 of 32, 33%").
reader-spoken-place-caret = { $place }. Esta línea está en la página { $page }.
# The one line that a screen reader reads on a page without text (a cover that is only a
# picture).
reader-page-no-text = No hay texto en esta página
# The same line on a page without text that has pictures: the number of the pictures.
reader-page-images-no-text = { $count ->
    [one] Esta página tiene una imagen y no tiene texto
    [many] Esta página tiene { $count } de imágenes y no tiene texto
   *[other] Esta página tiene { $count } imágenes y no tiene texto
}

## A file that the reader opened from outside a library (design/quire/ReaderOpenedFile*.dc.html,
## design/quire/ReaderOpenedOtherLibrary.dc.html).

# The book count of a library in the menu "Add to". The menu does not group the digits.
reader-add-target-books = { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
}
# The button of the bar of the file.
reader-add-to-library = Agregar a { $library }
# The footer of the file: without a library that can take it, and with one.
reader-file-place-not-saved = Tu punto de lectura no se guarda
reader-file-place-not-saved-until-add = Tu punto de lectura no se guarda hasta que agregues este libro
# The text of the selection popover in the place of the colours.
reader-file-no-highlights = Agrega el libro para conservar los resaltados
# The tooltip of the bookmark button, which is off.
reader-file-no-bookmark-tip = Agrega el libro a una biblioteca para conservar un marcador
# The empty list of bookmarks.
reader-file-no-bookmarks = Agrega el libro a una biblioteca para conservar un marcador.
# The notice of a book of another library. The name of a library that starts with "My"
# ("My library"), and a name that ends with "library" ("Home library"), are not repeated.
reader-opened-from-own = Abierto desde { $library }.
reader-opened-from-named = Abierto desde tu { $library }.
reader-opened-from = Abierto desde tu biblioteca { $library }.
# The notice of a book that opens at the progress that a sync of an e-reader brought,
# not at the place where the reader left it. `$device` is the maker: "Kobo" or "Kindle".
reader-opened-at-device-place = Abierto en el punto de lectura de tu { $device }.
# The sentence for the other files of a double click on several files.
reader-other-files = { $count ->
    [one] { -brand-name } abre un libro a la vez. El otro archivo no se abrió. Ábrelo por separado.
    [many] { -brand-name } abre un libro a la vez. Los otros { $count } de archivos no se abrieron. Abre cada uno por separado.
   *[other] { -brand-name } abre un libro a la vez. Los otros { $count } archivos no se abrieron. Abre cada uno por separado.
}

## The pages left and private reading in the footer (design/quire/Reader.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pages after the pages on screen, to the next entry of the table of contents. The
# pages are the pages at the current text size, as "p. 195 of 880".
reader-pages-left-chapter = { $count ->
    [one] Queda 1 página del capítulo
    [many] Quedan { $shown } de páginas del capítulo
   *[other] Quedan { $shown } páginas del capítulo
}
# The pages on screen are the last pages of the chapter.
reader-pages-left-chapter-last = Última página del capítulo
# The pages left of a chapter that runs to the end of the book: after the last entry of the
# table of contents, and in a book whose table of contents has one entry.
reader-pages-left-book = { $count ->
    [one] Queda 1 página del libro
    [many] Quedan { $shown } de páginas del libro
   *[other] Quedan { $shown } páginas del libro
}
# The saved place of private reading, at the right of the footer.
reader-private-nothing-saved = No se guarda nada
reader-private-saved-page = Tu punto de lectura guardado sigue en la pág. { $page }
reader-private-saved-place = Tu punto de lectura guardado sigue donde estaba
# The item of the footer after a search or a jump, with the place before it: "Back to p. 196",
# "Back to 42%".
reader-back-to-place = Volver a { $place }

## The bookmarks (design/quire/ReaderBookmarks*.dc.html, design/quire/ReaderPrivateBookmarks.dc.html).

# The right of the first line of a row of the list, and of the row of the page on screen.
reader-bookmark-page = pág. { $page }
reader-bookmark-page-here = pág. { $page } · esta página
reader-bookmark-here = esta página
# The tooltip of the bookmark button. `$shortcut` is the key that sets a bookmark ("⌘D").
reader-bookmark-tip-private = No hay marcadores en la lectura privada
reader-bookmark-tip-remove = Quitar marcador · { $shortcut }
reader-bookmark-tip-add = Agregar marcador · { $shortcut }
# The button of the top bar of the reader and of the comic reader that makes the window full
# screen and hides the bars (`ReaderFullScreen.dc.html`). `$shortcut` is its key: "⌃⌘F" on
# macOS, "F11" on Linux and Windows.
reader-full-screen = Pantalla completa
reader-full-screen-tip = Pantalla completa · { $shortcut }
# The same button in full screen, when the pointer shows the top bar: it gives the reader its
# bars back. `$shortcut` is the key that does it too ("Esc").
reader-full-screen-exit = Salir de pantalla completa
reader-full-screen-exit-tip = Salir de pantalla completa · { $shortcut }
# What a screen reader hears when full screen starts: the bars hide, and come back while the
# keyboard focus is in them. `$shortcut` is the key that leaves full screen ("Esc").
reader-full-screen-spoken = Pantalla completa. Las barras están ocultas. Presiona { $shortcut } para salir de la pantalla completa.
# What a screen reader hears when full screen ends.
reader-full-screen-left = Pantalla completa desactivada.
# The description of the button that adds a bookmark, for a screen reader: the page of the
# book that it marks.
reader-bookmark-marks-page = Marca la página { $page }
# The line of the empty list.
reader-bookmarks-empty-private = La lectura privada no guarda marcadores.
reader-bookmarks-empty-place = Presiona { $shortcut } para marcar este punto.
reader-bookmarks-empty-page = Presiona { $shortcut } para marcar esta página.

## The contents (design/quire/ReaderContents.dc.html).

# The page column of the row of the reading place.
reader-contents-page-here = { $page } · estás aquí
reader-contents-here = estás aquí

## Find in the book (design/quire/ReaderFind.dc.html).

# The count in the field of Find: no match, the current match of all, or the count.
reader-find-no-matches = Sin coincidencias
reader-find-position = { $current } de { $count }
reader-find-matches = { $count ->
    [one] 1 coincidencia
    [many] { $shown } de coincidencias
   *[other] { $shown } coincidencias
}
# The head of the list of results. "in any case" means that the search ignores capital and
# small letters.
reader-find-count = { $count ->
    [one] 1 coincidencia · sin distinguir mayúsculas, también dentro de palabras
    [many] { $shown } de coincidencias · sin distinguir mayúsculas, también dentro de palabras
   *[other] { $shown } coincidencias · sin distinguir mayúsculas, también dentro de palabras
}
# The place that "Back to" names, if the page of the book is known.
reader-find-place-page = pág. { $page }

## Look up without a ready dictionary (design/quire/LinuxReaderLookup.dc.html,
## design/quire/SettingsWordNet.dc.html), and the speak button of Look up.

# The button of the dictionary that the app downloads.
reader-lookup-download = Descargar { $name }
reader-lookup-stop = Detener
reader-lookup-try-again = Reintentar
# The titles of the popover.
reader-lookup-not-ready = No hay ningún diccionario listo
reader-lookup-downloading = Descargando { $name }
reader-lookup-ready = { $name } está listo
# The name of the button "Stop" for a screen reader: what it stops.
reader-lookup-stop-spoken = Detener la descarga de { $name }
# The name of the progress bar for a screen reader while the app makes the index of the
# downloaded dictionary (the line "Getting it ready · 50%").
reader-lookup-getting-ready-spoken = Preparando { $name }
# The line of the popover on a system without a dictionary of its own: every system other
# than macOS.
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows no tiene un diccionario propio.
   *[other] Linux no tiene un diccionario propio.
}
# The same line before the offer of a dictionary.
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows no tiene un diccionario propio. { $offer }
   *[other] Linux no tiene un diccionario propio. { $offer }
}
# The offer of a dictionary: its name, its language and its size if they are known.
# "about { $size }, once" means that the app downloads about that much, one time only.
reader-lookup-offer = { $name } funciona sin conexión.
reader-lookup-offer-language = { $name } funciona sin conexión, en { $language }.
reader-lookup-offer-size = { $name } funciona sin conexión: aprox. { $size }, una sola vez.
reader-lookup-offer-language-size = { $name } funciona sin conexión, en { $language }: aprox. { $size }, una sola vez.
# The line beside the speak button while it speaks, with the voice of the book
# ("English (UK)").
reader-lookup-speaking-voice = Hablando, { $voice }
reader-lookup-speaking = Hablando

## The page of the book.

# The title of the footnote popover (design/quire/ReaderNote.dc.html): with the text of the
# reference ("Note 1"), and without it.
reader-footnote-title-label = Nota { $label }
reader-footnote-title = Nota
# The notice of a book that is on a server and not on this computer.
reader-open-away = { $title } no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
reader-open-away-no-title = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
# What a screen reader says of the words that a key selected.
reader-key-selected = { $words }, seleccionado
# What a screen reader hears when ↓, the word key, or a turn forward is at the last line or
# the last spread of the book.
reader-end-of-book = Fin del libro
# What a screen reader hears when a turn back is at the first spread of the book.
reader-start-of-book = Principio del libro
# What a screen reader hears when a caret key, or the screen reader itself, moves the caret
# into another cell of a table: its row and its column, from 1. The second form also gives
# the text of the header cell of the column (`$header`, "High").
reader-caret-cell = Fila { $row }, columna { $column }
reader-caret-cell-header = Fila { $row }, columna { $column }, { $header }
# What a screen reader hears when a caret key moves the caret onto a word or a line with a
# highlight that the word or the line before did not have. `$colour` is its colour ("Pink").
reader-caret-highlight = Resaltado { $colour }
# The two at once: the cell (`$cell`, one of the reader-caret-cell messages), then the
# highlight (`$highlight`, reader-caret-highlight).
reader-caret-cell-highlight = { $cell }. { $highlight }
# The items of the selection menu (design/quire/ReaderSelect.dc.html). `$text` is the
# selected text, which "Find" shortens.
reader-look-up-label = Consultar “{ $text }”
reader-find-label = Buscar “{ $text }” en el libro

## Text and layout (design/quire/ReaderTextSimple.dc.html, design/quire/ReaderFonts*.dc.html,
## design/quire/ReaderSpacing.dc.html).

# The size of the stepper: "19 pt", with a fraction only if the size has one.
reader-text-size = { $size } pt
# The summary of the row "Spacing".
reader-spacing-normal = Normal
reader-spacing-custom = Personalizado
# The error of a font file that the app could not add. `$reason` is the reason of the
# backend.
reader-font-failed = No se pudo agregar “{ $name }”. { $reason }

## The bars of the reader (design/quire/Reader.dc.html, design/quire/ReaderBars.dc.html,
## design/quire/ReaderPrivate.dc.html).

# The pill of private reading in the top bar, and its tooltip.
reader-private = Lectura privada · no se guarda nada
reader-private-spoken = Lectura privada: no se guarda nada
# The back button of a file outside a library, and its tooltip.
reader-back-library = Biblioteca
reader-back-library-tip = Volver a la biblioteca
# The tooltip of the back button that has the title of the book.
reader-back-book-tip = Volver al libro
# The back button that has the title of the book, for a screen reader: what it does and the
# title that it shows.
reader-back-book-spoken = Volver a { $title }
# The description of that button for a screen reader: in the book itself, "Back to" its own
# title did not say that the button closes it.
reader-back-book-spoken-tip = Cierra este libro y vuelve a donde lo abriste
# The glyph of the button "Text" and of the font rows: a picture of letters. A translation
# can use the letters of its script.
reader-aa = Aa
# The buttons of the top bar: their labels and tooltips. `$shortcut` is the key ("⌘F").
reader-contents = Contenido
reader-find = Buscar
reader-find-tip = Buscar en este libro { $shortcut }
reader-text = Texto
reader-text-tip = Texto y diseño
# What the panels of the buttons Contents and Text hold, for a screen reader: the
# description of each button.
reader-contents-holds = Los capítulos y los marcadores
reader-text-holds = El tamaño, el color de la página, el estilo, el tipo de letra, el espaciado y el diseño
# The keys of the page, for a screen reader: when a book opens, and with F1. `$word` is the
# key that selects the next word ("Ctrl+Shift+→"), `$start` the key of the start of the book
# ("Ctrl+Home"), `$end` the key of the end of the book ("Ctrl+End"), `$page` the key of Go
# to page ("Ctrl+Alt+G"), `$menu` the menu key ("Shift+F10"), and `$toolbar` the key back to
# the top bar ("Shift+Tab"). `$tab` is "highlights" for a book of a library, whose contents
# panel has the tab Highlights, and "none" for a book file; `$highlights` is the key that
# opens that tab ("Ctrl+Shift+H").
reader-keys-spoken = Las teclas de flecha arriba y abajo leen una línea. Avanzar página pasa la página. Tab va al siguiente enlace o a la siguiente nota, y Retorno lo abre. Mayúsculas con una tecla de flecha selecciona texto, y { $word } selecciona una palabra. { $start } va al principio del libro, y { $end } va al final del libro. { $page } va a una página por su número. { $menu } abre el menú del texto. { $toolbar } va a la barra de herramientas. { $tab ->
    [highlights] { $highlights } abre los resaltados del libro. F1 vuelve a decir estas teclas.
   *[none] F1 vuelve a decir estas teclas.
}
# The turn buttons beside the pages.
reader-previous-page = Página anterior
reader-next-page = Página siguiente
# The text of a page that the app still lays out.
reader-loading = Cargando…

## Contents and bookmarks (design/quire/ReaderContents.dc.html, design/quire/ReaderBookmarks*.dc.html).

reader-contents-close = Cerrar
# The name of the Close button of the Contents panel for a screen reader: on Windows the window has its own Close button.
reader-contents-close-spoken = Cerrar el panel de contenido
# The tabs of the panel.
reader-contents-tab = Contenido
reader-bookmarks-tab = Marcadores
# The line of the contents if the filter matches no chapter.
reader-contents-no-match = Ningún capítulo tiene este nombre
# What a screen reader hears when the filter of the contents changes: the number of the
# chapters that it finds, the title of the first (`$first`), and the key that reaches them.
reader-contents-filter-spoken = { $count ->
    [one] 1 capítulo: { $first }. La flecha abajo va a él.
    [many] { $count } de capítulos, el primero: { $first }. La flecha abajo va a ellos.
   *[other] { $count } capítulos, el primero: { $first }. La flecha abajo va a ellos.
}
# The contents panel and its tabs, for a screen reader.
reader-contents-panel = Contenido
reader-contents-tabs = Contenido y marcadores
# The description of the contents panel and of its field "Find a chapter" for a screen
# reader: the panel opens with the focus in its field, after the tabs.
reader-contents-panel-spoken = Las pestañas Contenido y Marcadores están en la parte superior del panel.
# A row of the contents for a screen reader: the title, then its page in the book, and on the
# row of the reading place "you are here".
reader-contents-row-page = { $title }, página { $page }
reader-contents-row-page-here = { $title }, página { $page }, estás aquí
reader-contents-row-here = { $title }, estás aquí
# The button before a row that shows or hides the entries under it, for a screen reader.
reader-contents-parts = Partes de { $title }
# The title of the empty list of bookmarks.
reader-bookmarks-none = Aún no hay marcadores
# The tooltip of the button that removes a bookmark of the list.
reader-bookmark-remove-tip = Quitar marcador
# A row of the list of bookmarks for a screen reader: its title, its page ("p. 12"), and its
# date ("Today"). The passage of the row follows as its description.
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
# The end of the description of a row that has a remove button: the keys that reach it.
# `$menu` is the menu key ("Shift+F10").
reader-bookmark-row-remove-hint = Tab o { $menu } va a Quitar.
# The description of a row that has a passage and a remove button: the passage ends as a
# sentence, and the keys that reach Remove (reader-bookmark-row-remove-hint) follow.
reader-bookmark-row-described = { $passage }. { $hint }
# The same when the passage ends a sentence ("…it was late."): no second full stop.
reader-bookmark-row-described-ended = { $passage } { $hint }
# The live status after the remove button of a row removed its bookmark.
reader-bookmark-removed = Marcador quitado
# The name of the button that removes a bookmark of the list, for a screen reader: the
# title and the page ("p. 4") of its bookmark.
reader-bookmark-remove-spoken = Quitar marcador: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Quitar marcador: { $title }
# The live status after the bookmark button or ⌘D set a bookmark: with the page of the book
# when the app knows it.
reader-bookmark-added = Marcador agregado
reader-bookmark-added-page = Marcador agregado en la página { $page }
# The same on a spread of two pages: the bookmark is at the start of the spread.
reader-bookmark-added-spread = Marcador agregado al principio de la página { $page }, en la doble página de la { $page } a la { $last }
# What a screen reader hears when the tab Bookmarks shows a list without a bookmark.
reader-bookmarks-none-spoken = Aún no hay marcadores. { $line }
# The tab Highlights of the panel (design/quire/ReaderHighlights.dc.html), and its tooltip
# with the key that opens the panel on it: `$shortcut` is "⇧⌘H" or "Ctrl+Shift+H".
reader-highlights-tab = Resaltados
reader-highlights-tab-tip = Resaltados { $shortcut }
# The panel and its tabs when it has the tab Highlights, for a screen reader.
reader-contents-panel-highlights = Contenido, marcadores y resaltados
reader-contents-tabs-highlights = Contenido, marcadores y resaltados
# The description of the panel and of its field "Find a chapter" when the panel has the tab
# Highlights.
reader-contents-panel-highlights-spoken = Las pestañas Contenido, Marcadores y Resaltados están en la parte superior del panel.
# The list of the tab Highlights, for a screen reader.
reader-highlights-list = Resaltados de este libro
# A row of the tab Highlights for a screen reader: the colour ("Yellow"), the chapter, the
# page, and the highlighted text. "page about 196" is an estimated page.
reader-highlight-row-spoken = Resaltado { $colour }, { $chapter }, página { $page }: { $text }
reader-highlight-row-spoken-about = Resaltado { $colour }, { $chapter }, aproximadamente página { $page }: { $text }
reader-highlight-row-spoken-no-page = Resaltado { $colour }, { $chapter }: { $text }
# The same with the note of the highlight. `$row` is one of the three texts above.
reader-highlight-row-spoken-note = { $row }. Nota: { $note }
# The same when the highlighted text ends a sentence: no second full stop.
reader-highlight-row-spoken-note-ended = { $row } Nota: { $note }
# The description of the first row and of the row that takes the focus: the keys of the
# list.
reader-highlight-row-keys = Las teclas de flecha arriba y abajo van de resaltado en resaltado. Retorno muestra el resaltado en su página, con sus colores, su nota, Copiar y Eliminar.
# The same in private reading, which changes no highlight.
reader-highlight-row-keys-private = Las teclas de flecha arriba y abajo van de resaltado en resaltado. Retorno muestra el resaltado en su página.
# The tab Highlights without a highlight (design/quire/ReaderHighlightsEmpty.dc.html).
reader-highlights-none = Aún no hay resaltados
reader-highlights-empty-line = Selecciona palabras en la página y luego elige un color.
reader-highlights-empty-private = La lectura privada no crea resaltados.
# What a screen reader hears when the tab Highlights shows a list without a highlight.
reader-highlights-none-spoken = Aún no hay resaltados. { $line }
# The tab Highlights when its highlights did not load
# (design/quire/ReaderHighlightsFailed.dc.html). The reason is under the title.
reader-highlights-not-loaded = No se pudieron cargar los resaltados
# What a screen reader hears when that tab shows. `$reason` is one or more whole sentences.
reader-highlights-not-loaded-spoken = No se pudieron cargar los resaltados. { $reason }
reader-highlights-try-again = Reintentar
# The buttons at the foot of the tab Highlights.
reader-highlights-export = Exportar
reader-highlights-open-in-notebook = Abrir en Cuaderno

## The find bar (design/quire/ReaderFind.dc.html).

# The tooltips of the step buttons. `$shortcut` is the key ("⌘G").
reader-find-previous-tip = Coincidencia anterior { $shortcut }
reader-find-next-tip = Coincidencia siguiente { $shortcut }
reader-find-done = Listo
# The tooltip of "Back to p. 196" in the footer, and the button beside it.
reader-back-tip = Volver a donde estabas leyendo { $shortcut }
# The description of "Back to p. 196" for a screen reader, without the key.
reader-back-spoken-tip = Vuelve a donde estabas leyendo
reader-stay-here = Quedarse aquí
# The description of "Stay here" for a screen reader: what the button does.
reader-stay-spoken-tip = Hace de esta página tu punto de lectura, donde el libro se abre la próxima vez
# The live status when a search first moves the page: the reading place stays where it was
# (`$place` is "p. 196" or "12%"), and the keys that reach the way back and "Stay here" in
# the footer: Escape gives the focus to the page, and Tab goes on to the footer.
reader-back-kept = Tu punto de lectura se queda en { $place }. Presiona Escape y luego Tab para llegar a “Volver a { $place }” y “Quedarse aquí”, en el pie de página.
# The live status after a jump from the contents, a bookmark, or a highlight: the place before
# the jump (`$place` is "p. 196" or "12%"), and the key that goes back to it (`$shortcut` is
# "⌘[" or "Alt+←").
reader-back-offered = Estabas en { $place }. Presiona { $shortcut } para volver ahí.
# The live status after "Stay here": the page that shows is the reading place now.
reader-stayed = Tu punto de lectura está ahora aquí
# What a screen reader hears of the search: the current match and the text around it.
# The other states say the count of the field (reader-find-no-matches, reader-find-matches).
reader-find-spoken-match = Coincidencia { $current } de { $count }: { $context }
reader-find-spoken-position = Coincidencia { $current } de { $count }
# The same for a match that the page does not show yet, with the keys: Return shows it on
# the page, and Return again or `$next` (the key of the next match, "Ctrl+G") goes to the
# next match. `$total` is the number of the matches, for the selector.
reader-find-spoken-match-keys = { $total ->
    [one] Coincidencia { $current } de { $count }: { $context }. Retorno la muestra en la página.
    [many] Coincidencia { $current } de { $count }: { $context }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
   *[other] Coincidencia { $current } de { $count }: { $context }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
}
reader-find-spoken-position-keys = { $total ->
    [one] Coincidencia { $current } de { $count }. Retorno la muestra en la página.
    [many] Coincidencia { $current } de { $count }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
   *[other] Coincidencia { $current } de { $count }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
}
# The same as reader-find-spoken-match-keys when the text around the match ends a sentence
# ("…a winter night."): the keys follow without a second full stop.
reader-find-spoken-match-keys-ended = { $total ->
    [one] Coincidencia { $current } de { $count }: { $context } Retorno la muestra en la página.
    [many] Coincidencia { $current } de { $count }: { $context } Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
   *[other] Coincidencia { $current } de { $count }: { $context } Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
}

## Go to page (design/quire/ReaderGoToPage.dc.html).

# The tooltip of the page in the footer. `$shortcut` is the key ("⌥⌘G"). The pages are the pages
# of the reader at this text size, not the estimated pages of a printed book of the book screen.
reader-go-to-page-pages-tip = Ir a la página… { $shortcut } · Páginas con este tamaño del texto
# The title of the popover for a screen reader.
reader-go-to-page-title = Ir a la página
# The label of the field, and its name for a screen reader.
reader-go-to-page-field = Página
reader-go-to-page-go = Ir

## Listening in the reader (design/quire/ReaderListening*.dc.html,
## design/quire/ReaderListenOffer*.dc.html).

# The button of the top bar: its label, and its tooltip while the player bar is closed
# and open. The closed tooltip also tells how to start at a word (Listen from here of the
# selection popover); a screen reader says only the part before " · ".
reader-listen = Escuchar
reader-listen-tip = Escuchar · selecciona una palabra para empezar ahí
reader-listen-stop-tip = Dejar de escuchar
# The button that goes back to the sentence that the voice reads, and its tooltip.
reader-listen-back-to-voice = Volver a la voz
reader-listen-back-to-voice-tip = Mostrar la frase que se lee
# The button that reads from the page on screen, and its tooltip.
reader-listen-here = Escuchar aquí
reader-listen-here-tip = Escuchar desde el principio de esta página
# The offer of a voice: a language without a voice to download.
reader-listen-no-voices = Aún no hay voces en { $language }.
reader-listen-close = Cerrar
# The buttons of the offer of a voice.
reader-listen-offer-stop = Detener
reader-listen-offer-voices = Voces…
reader-listen-offer-later = Ahora no
reader-listen-offer-try-again = Reintentar
reader-listen-offer-download = Descargar
# The tooltip of the play button of the player bar.
reader-listen-pause-tip = Pausar · Espacio
reader-listen-play-tip = Reproducir · Espacio
# The line of the player bar at the end of the book.
reader-listen-ended = Fin del libro
# The live status when listening starts: the voice ("Narration", "Emma, British,
# Natural", as the voice chip says it) and the place of the player bar, and how Tab
# reaches it: after the page and the footer. The second form is for a voice that the app
# does not know yet.
reader-listen-started = Escuchando con { $voice }. La barra del reproductor está debajo de la página: Tab llega a ella después del número de página.
reader-listen-started-no-voice = Escuchando. La barra del reproductor está debajo de la página: Tab llega a ella después del número de página.
# The live status when the voice goes into another chapter: the title of the chapter.
reader-listen-chapter = Capítulo: { $title }
# The tooltips of the step buttons of the player bar.
reader-listen-previous = Frase anterior
reader-listen-next = Frase siguiente
# The heading of the speed menu, and the item of the voice menu that opens the picker.
reader-listen-speed = Velocidad
reader-listen-voices = Voces…
# The player bar for a screen reader, and its two menu buttons: the name of the setting,
# then its value ("Speed, 1.5×", "Voice, Emma").
reader-listen-player = Escuchando
# The name of the player bar for a screen reader, with the chapter that the voice reads
# (`$chapter`, its title in the contents) and the line of the time left (`$left`, "12 min
# left in chapter"), or one of them.
reader-listen-player-chapter-left = Escuchando, { $chapter }, { $left }
reader-listen-player-chapter = Escuchando, { $chapter }
reader-listen-player-left = Escuchando, { $left }
reader-listen-speed-spoken = Velocidad, { $speed }
reader-listen-voice-spoken = Voz, { $voice }
# The voice menu of the player bar for a screen reader: its name, and the description of
# the menu and of the voice chip when the voice that the menu chooses becomes the voice of
# the book (a book of a library).
reader-listen-voice-menu = Voz
reader-listen-voice-menu-book = La voz que elijas aquí pasa a ser la voz de este libro.
# The description of the item of the voice menu of the voice that Automatic picked, for a
# screen reader: what Return on it does. The item says its voice as the voice chip does
# ("Emma, British, Natural (Automatic)", listen-voice-automatic).
reader-listen-voice-automatic-tip = La opción Automática eligió { $voice }: este libro no tiene voz propia. Retorno hace que { $voice } sea la voz de este libro.
# The description of the Listen button of the top bar for a screen reader: what plays, in
# one sentence. Orca says it each time the focus passes the button.
reader-listen-spoken-tip = Lee el libro en voz alta: su narración grabada, si la tiene; si no, una voz.

## Look up (design/quire/ReaderLookup.dc.html) and the selection menu
## (design/quire/ReaderSelect.dc.html).

# The heads of the parts of an entry of a dictionary.
reader-lookup-phrases = Expresiones
reader-lookup-derivatives = Derivados
reader-lookup-origin = Origen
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
reader-lookup-spoken-example = Por ejemplo: { $example }
# The entry that holds a phrase: "give" for "give up". Its parts of speech follow.
reader-lookup-spoken-parent = De la entrada { $headword }:
# A phrase of the entry ("forlorn hope"), then its senses.
reader-lookup-spoken-phrase = { $term }: { $text }
# A part of the entry after its head (`$heading`: reader-lookup-phrases,
# reader-lookup-derivatives, or reader-lookup-origin), then its text.
reader-lookup-spoken-section = { $heading }: { $text }
# The save button of My Words: a saved term, a term that is not saved, and the tooltip
# of a saved term.
reader-lookup-saved = En Mis palabras
reader-lookup-save = Guardar en Mis palabras
reader-lookup-unsave-tip = Quitar de Mis palabras
# The line under the head of an entry of another form of the word. The looked-up text
# follows in bold. The space at the end stays.
reader-lookup-looked-up = Consultado:{ " " }
# The popover without an entry.
reader-lookup-no-entry = { $system ->
    [mac] No hay ninguna entrada en los diccionarios de esta Mac.
   *[other] No hay ninguna entrada en los diccionarios de este equipo.
}
# The line under it, on macOS only: the settings of the Dictionary app of macOS.
reader-lookup-turn-on-more = Activa más diccionarios en Diccionario › Configuración.
# The place of the settings of Look up, at the foot of the popover without an entry.
reader-lookup-settings-path = Ajustes › Lectura › Consultar
# The tooltip of the button that reads from the looked-up word.
reader-lookup-listen-tip = Escuchar desde aquí
# The items of the selection menu. "Highlight" is a verb: it highlights the selected text.
reader-menu-highlight = Resaltar
reader-menu-add-note = Agregar nota
reader-menu-edit-note = Editar nota
reader-menu-copy = Copiar
reader-menu-delete-highlight = Eliminar resaltado
# The name of the right-click menu of text for a screen reader: what its items act on
# (`$target`, one of the reader-menu-target messages), with its words. A long text gives
# its first and its last words.
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } desde “{ $start }” hasta “{ $end }”
# The name of the menu of a highlight for a screen reader: the name above (`$menu`), then
# the note of the highlight.
reader-menu-spoken-note = { $menu }, con la nota “{ $note }”
# The name of the menu of a highlight without a note: "no note" after the target and before
# the words, so that the name does not end with it (Orca says "menu" after the name).
reader-menu-spoken-no-note-first = { $target }, sin nota: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, sin nota, desde “{ $start }” hasta “{ $end }”
reader-menu-target-selection = Selección
reader-menu-target-highlight = Resaltado
# `$colour` is the colour of the highlight ("Pink").
reader-menu-target-highlight-colour = Resaltado { $colour }
# The names of the items "Add note" and "Edit note" on a highlight, for a screen reader: the
# dialog that they open also has the colour of the highlight.
reader-menu-add-note-colour-spoken = Agregar nota o cambiar el color
reader-menu-edit-note-colour-spoken = Editar nota o cambiar el color
# The name of the item "Look up" for a screen reader: it looks up one word, the word under
# the start of the selection.
reader-menu-look-up-spoken = Consultar la palabra “{ $word }”
# What a screen reader hears when the menu key has no text to act on.
reader-menu-no-text = No hay texto aquí. Selecciona texto con Mayúsculas y una tecla de flecha, y luego presiona la tecla de menú.
# The placeholders of the fields of the reader: the note of a highlight, the find bar, and
# the filter of the contents.
reader-note-placeholder = Escribir una nota.
reader-find-placeholder = Buscar en el libro
reader-contents-placeholder = Buscar un capítulo

## The popovers of a highlight, of a selection, and of a note (design/quire/ReaderSelect.dc.html,
## design/quire/ReaderNotePopover.dc.html, design/quire/ReaderNote.dc.html).

# The name of the colour dots for a screen reader.
reader-highlight-colour = Color
# The name of the popover of a highlight for a screen reader.
reader-highlight-popover = Resaltado
# The description of the popover of a highlight for a screen reader: the way out of it.
reader-highlight-popover-spoken = Escape vuelve a la página; el resaltado se conserva.
reader-highlight-delete = Eliminar resaltado
reader-highlight-copy = Copiar
reader-highlight-add-note = Agregar nota
reader-highlight-edit-note = Editar nota
reader-highlight-edit-note-tip = Editar nota
# The hint under the field of a note. `$shortcut` is the key ("⇧Return").
reader-note-new-line = { $shortcut } para una línea nueva
# The description of the note editor for a screen reader: the hint under the note
# (`$shortcut` is the key, "Shift+Enter"), and the way back to the colours, which are before
# the note and the trash (`$back` is the key, "Shift+Tab").
reader-note-editor-spoken = { $shortcut } para una línea nueva. El color del resaltado está antes de la nota: presiona { $back } dos veces.
reader-note-cancel = Cancelar
reader-note-save = Guardar nota
# The descriptions of Cancel and "Save note" for a screen reader: they act only on the note,
# and a colour of the dialog is stored at once.
reader-note-cancel-spoken-tip = Deja la nota como estaba. Un color nuevo ya está guardado.
reader-note-save-spoken-tip = Guarda la nota. Un color nuevo ya está guardado.
# The live status after "Save note" closed the editor.
reader-note-saved = Nota guardada
# The live status after "Save note" closed the editor without a text.
reader-highlight-saved-no-note = Resaltado guardado sin nota
# The live status after a colour of the dialog of a highlight was stored ("Pink").
reader-highlight-colour-saved = El resaltado ahora es { $colour }
# The live status when a selection became a highlight: its colour ("Green") and the start
# of its words. The second form is for a highlight whose words the app does not have.
reader-highlight-made = Resaltado { $colour } creado: “{ $text }”
reader-highlight-made-no-text = Resaltado { $colour } creado
# The line of the footer when a new highlight that showed at once was not stored: the
# highlight goes, and the selection comes back. `$reason` is the error.
reader-highlight-not-saved = No se guardó el resaltado. { $reason }
# The popover of a selection.
reader-selection-add-note = Agregar nota
reader-selection-private = No hay resaltados en la lectura privada
reader-selection-copy-tip = Copiar { $shortcut }
reader-selection-find = Buscar en el libro
# The tooltip of the button that looks up a selection of one to four words. It also names
# the other way: a press and hold on a word looks it up.
reader-selection-look-up = Consultar · o mantén presionada una palabra
reader-selection-listen = Escuchar desde aquí
# The button of the footnote popover that goes to the note in the book.
reader-footnote-go-to-note = Ir a la nota
# The heading over the notes that a chapter prints after its text, under a short rule
# (design/quire/ReaderFootnoteEnd.dc.html).
reader-notes-heading = Notas
# The rows of the second level of the panel.
reader-text-font = Tipo de letra
reader-text-spacing = Espaciado
reader-text-layout = Diseño
# The button of the file dialog that adds font files.
reader-text-add-font-prompt = Agregar
# The tooltip of the button that removes an added font, and the tile that adds one.
reader-text-remove-font = Quitar tipo de letra
reader-text-add-font = Agregar tipo de letra…
# The line of a font tile in place of the sample "Aa" when the computer does not have
# the font: the text of the book shows in another font.
reader-text-font-missing = No está en este equipo
# The tooltips of the size stepper.
reader-text-smaller = Texto más pequeño
reader-text-larger = Texto más grande
# The name of the page colours for a screen reader.
reader-text-page-colour = Color de la página
# The place of a choice of the panel (a page colour, a style, a font, an item of a row) for a
# screen reader: the description of its radio button, "2 of 5".
reader-text-choice-place-spoken = { $index } de { $count }
# The tooltip of the page colour "App".
reader-text-page-app-tip = Sigue el aspecto claro u oscuro de la app
# The row of the first level that opens the second level, and the title of the second
# level.
reader-text-customize-row = Personalizar
reader-text-customize-title = Personalizar
# The row "Customize" for a screen reader: each value with its name (`$font` is "Literata",
# `$view` is "Pages" or "Scroll"), and what the second level holds.
reader-text-customize-spoken = Personalizar, tipo de letra { $font }, vista { $view }
reader-text-customize-tip = Abre el tipo de letra, el espaciado y el diseño.
# The labels of the groups of the first level.
reader-text-page = Página
reader-text-style = Estilo
# The note under the fonts.
reader-text-fonts-note = Atkinson está pensado para la baja visión. Lexend está pensado para facilitar la lectura.
# The description of the fonts Atkinson and Lexend for a screen reader: what the note under
# the fonts says of the font, then its place, "7 of 8".
reader-text-font-low-vision-spoken = Pensado para la baja visión, { $index } de { $count }
reader-text-font-easier-reading-spoken = Pensado para facilitar la lectura, { $index } de { $count }
# The description of the page colour "App" for a screen reader: the page follows the light or
# the dark theme of the app; then its place, "1 of 5".
reader-text-page-app-spoken = Sigue el tema de la app, claro u oscuro, { $index } de { $count }
# The rows of Spacing and Layout. "Line", "Letters", and "Words" are the space between the
# lines, the letters, and the words. "View" is the row that chooses Pages or Scroll.
reader-text-line = Línea
reader-text-letters = Letras
reader-text-words = Palabras
# The names that a screen reader says for the three choices of the row Spacing: the space
# between the lines, between the letters, and between the words.
reader-text-line-spoken = Interlineado
reader-text-letters-spoken = Espaciado entre letras
reader-text-words-spoken = Espaciado entre palabras
reader-text-view = Vista
reader-text-margins = Márgenes
reader-text-page-turn = Paso de página
# The select of the page turn and the rows of the second level, for a screen reader: the
# name of the setting, then its value ("Page turn, Curl", "Font, Charter").
reader-text-turn-spoken = Paso de página, { $turn }
reader-text-row-spoken = { $row }, { $summary }
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
reader-text-less-motion-fades = Menos movimiento está activado: las páginas pasan con un fundido.
# The way back of the second level, and the button that resets the settings.
reader-text-back = Texto
# The name of the way back for a screen reader: the level that it goes back to.
reader-text-back-spoken = Volver a Texto y diseño
# The button that puts back the font, the spacing, and the margins of the style: "Reset to
# Classic".
reader-text-reset-to-style = Restablecer a { $style }
# The note at the foot of the panel.
reader-text-applies = { $system ->
    [mac] Se aplica a todos los libros de esta Mac.
   *[other] Se aplica a todos los libros de este equipo.
}
# The description of the Text panel at its second level for a screen reader: its title,
# what it holds, and the note at the foot of the panel.
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personalizar: el tipo de letra, el espaciado y el diseño. Se aplica a todos los libros de esta Mac.
   *[other] Personalizar: el tipo de letra, el espaciado y el diseño. Se aplica a todos los libros de este equipo.
}
# The status of the library window while it opens a book.
reader-opening = Abriendo el libro
# The chip of a file outside a library, and its tooltip.
reader-file-not-in-library = No está en tu biblioteca
reader-file-not-in-library-tip = No se guarda nada hasta que el libro esté en una biblioteca
# The heading of the menu "Add to" of a file.
reader-add-menu-heading = Agregar a
# The button that closes a notice of the reader.
reader-notice-dismiss = Cerrar

## The reader of a book file: crates/ryn-reader.

# The title of a part of the contents of a book that has no contents: "Section 3".
reader-toc-section = Sección { $number }
