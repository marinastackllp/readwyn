## The notebook: the export of the highlights and of My Words (crates/ryn-api/src/notebook.rs
## and words.rs), and the boards Notebook*.dc.html of design/quire/.

# The formats of an export.
notebook-format-markdown = Markdown
notebook-format-plain-text = Texto sin formato
# The name of the file of an export: "Middlemarch - Highlights.md".
notebook-export-file = { $title } - Resaltados.{ $extension }
# The title of a book without a title, in the name of the file.
notebook-untitled = Sin título
# The book of a word in the export of My Words, after the word: "  ardent, in Middlemarch".
notebook-word-in-book = , en { $title }

### The Notebook screen: crates/ryn-view/src/notebook/ and crates/ryn-ui/src/notebook/.

notebook-title = Cuaderno
# The tabs of the head.
notebook-tab-highlights = Resaltados
notebook-tab-words = Mis palabras
# The placeholders of the search fields.
notebook-search-highlights = Buscar en resaltados y notas
notebook-search-words = Buscar en mis palabras
notebook-export = Exportar
notebook-exported = Exportado.
# The toast after an export (design/quire/NotebookExported.dc.html): the name of the saved
# file, and the button that shows the file in the file manager of the system.
notebook-exported-file = Se exportó “{ $file }”.
notebook-show-in-folder = { $system ->
    [mac] Mostrar en Finder
    [windows] Mostrar en el Explorador de archivos
   *[other] Mostrar en la carpeta
}
# What a screen reader hears after the toast of an export: the file and its folder. "Saved
# “Middlemarch - Highlights.md” in /home/ann/Documents."
notebook-exported-spoken = Se guardó “{ $file }” en { $folder }.
# What a screen reader hears as the file chooser of an export opens: the folder in which it
# opens, because the chooser does not say it. "Opening the file chooser in
# /home/ann/Documents…"
notebook-export-chooser-opens = Abriendo el selector de archivos en { $folder }…
# The export failed, and no fault of the computer tells why.
notebook-could-not-save = No se guardó el archivo. Elige otra carpeta y vuelve a intentarlo.
notebook-copy-all-highlights = Copiar todo
notebook-open-book = Abrir libro
# The status while the app opens the book.
notebook-opening-book = Abriendo el libro
notebook-not-offline = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.

### The highlights.

# The counts of a book: "12 highlights", "12 highlights · 3 notes".
notebook-book-line = { $highlights ->
    [one] 1 resaltado
    [many] { $highlights } de resaltados
   *[other] { $highlights } resaltados
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 resaltado
    [many] { $highlights } de resaltados
   *[other] { $highlights } resaltados
} · { $notes ->
    [one] 1 nota
    [many] { $notes } de notas
   *[other] { $notes } notas
}
# The first colour chip, with the count of every highlight: "All 12".
notebook-chip-all = Todos { $count }
# The device that highlights came from. It follows "From" in book-unplaced-from ("From this
# Mac") and "came from" in notebook-unplaced, so it is the object of "from".
notebook-source-this-mac = { $system ->
    [mac] esta Mac
   *[other] este equipo
}
notebook-from-a-kobo = un Kobo
# Highlights without a place in the book. "from" is a Kobo, or the name of a device.
notebook-unplaced = { $system ->
    [mac] Estos resaltados vienen de { $from }. La copia de esta Mac es otra edición y no tiene su texto, así que no tienen página ni contexto. Se quedan en el Cuaderno y en el dispositivo.
   *[other] Estos resaltados vienen de { $from }. La copia de este equipo es otra edición y no tiene su texto, así que no tienen página ni contexto. Se quedan en el Cuaderno y en el dispositivo.
}
# Highlights from notes.txt of an Android Tolino without a place in the book.
notebook-unplaced-tolino = Estos resaltados vienen de un Tolino. El archivo notes.txt no indica ninguna posición en el libro, y su texto marcado no aparece exactamente una vez en el libro, así que no tienen página ni contexto. Se quedan en el Cuaderno.
# The count of the results of a search.
notebook-matches = { $count ->
    [one] 1 coincidencia
    [many] { $count } de coincidencias
   *[other] { $count } coincidencias
}
notebook-no-hits = No hay resaltados ni notas que contengan “{ $query }”.
notebook-no-highlights-yet = Aún no hay resaltados. Resalta en el lector o sincroniza un dispositivo.
notebook-loading = Cargando…
# What a screen reader says of a highlight after its text: its colour ("Yellow"), and its
# page ("page 3").
notebook-highlight-spoken = Resaltado { $colour }
notebook-highlight-spoken-page = Resaltado { $colour }, { $page }
# The same with the note of the highlight: "Yellow highlight, page 3. Note: Ask about the tea".
notebook-highlight-spoken-note = { $highlight }. Nota: { $note }
# The page of a highlight for a screen reader. The list shows "p. 3", "~p. 3", or "~37%", and
# a screen reader reads "p." and "~" as letters and signs.
notebook-page-spoken = página { $page }
notebook-page-estimated-spoken = aproximadamente página { $page }
notebook-percent-spoken = aproximadamente al { $percent } %
# The keys of the list of highlights, said after the first highlight of a list of more than
# one: "Yellow highlight, page 1. Up and Down arrows go from highlight to highlight, and
# Return goes to its actions."
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Las teclas de flecha arriba y abajo van de resaltado en resaltado, y Retorno va a sus acciones.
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
    [one] Exportar 1 resaltado
    [many] Exportar { $count } de resaltados
   *[other] Exportar { $count } resaltados
}
# The button of a highlight that opens its colour menu (design/quire/BookHighlightsColour.dc.html):
# "Colour: Yellow".
notebook-highlight-colour = Color: { $colour }
# The heading and the name of the colour menu of a highlight.
notebook-colour-menu = Color
# What a screen reader says of the first highlight of the Highlights tab of a book: the
# highlight, then the buttons before the list.
notebook-book-first-row = { $highlight } Mayús+Tab va a Abrir en Cuaderno, Exportar y Copiar todo.

### My Words.

# The count of words of a book.
notebook-words = { $count ->
    [one] 1 palabra
    [many] { $count } de palabras
   *[other] { $count } palabras
}
# The line of "All books".
notebook-all-words = { $count ->
    [one] 1 palabra
    [many] { $count } de palabras
   *[other] { $count } palabras
} · todas las bibliotecas
notebook-all-books = Todos los libros
notebook-words-loading = Cargando…
notebook-no-words-yet = Aún no hay palabras
notebook-no-words-help = Mantén presionada una palabra en el lector para consultarla y luego guárdala en Mis palabras.
# The text of an empty My Words while the sidebar has Sync (NotebookWordsEmpty.dc.html): the
# words of a Kobo or a Kindle come in only with a sync. "Go to Sync" opens the Sync page.
notebook-no-words-help-sync = Mantén presionada una palabra en el lector para consultarla y luego guárdala en Mis palabras. Las palabras guardadas en un Kobo o un Kindle llegan con una sincronización: revisa Dispositivo → { -brand-name } en la página Sincronización.
notebook-go-to-sync = Ir a Sincronización
notebook-no-words-hold = Ninguna palabra contiene “{ $query }”.
notebook-words-order = Más recientes primero · haz clic en una palabra para ver su entrada completa
notebook-copy-all-words = Copiar todo
# The book of a looked-up word, after the word: "in Middlemarch".
notebook-term-in-book = en { $title }
notebook-no-entry = { $system ->
    [mac] No hay ninguna entrada en los diccionarios de esta Mac.
   *[other] No hay ninguna entrada en los diccionarios de este equipo.
}
# The line of a term while no dictionary is ready (design/quire/LinuxNotebookWords.dc.html).
notebook-no-dictionary = No hay ningún diccionario listo. Descarga uno en Ajustes › Lectura › Consultar.
# The button that removes the chosen words.
notebook-remove-words = { $count ->
    [0] Quitar
    [one] Quitar
    [many] Quitar { $count } de palabras
   *[other] Quitar { $count } palabras
}
# The name of that button for a screen reader, with the word that it removes: "Remove
# forlorn", "Remove 2 words of fog". It starts with the label of the button.
notebook-remove-words-name = { $count ->
    [0] Quitar { $word }
    [one] Quitar { $word }
    [many] Quitar { $count } de palabras de { $word }
   *[other] Quitar { $count } palabras de { $word }
}
# The key that reaches the Remove button of a word, in the description of the word for a
# screen reader. "remove" is a text of notebook-remove-words: "Tab goes to Remove."
notebook-word-remove-keys = Tab va a { $remove }.
# The description of a word with its first sense: "Sad and alone. Tab goes to Remove."
# "keys" is a text of notebook-word-remove-keys.
notebook-word-description = { $sense } { $keys }
# What a screen reader says after a remove: "Removed forlorn from My Words."
notebook-words-removed = { $count ->
    [one] Se quitó { $word } de Mis palabras.
    [many] Se quitaron de Mis palabras { $count } de palabras de { $word }.
   *[other] Se quitaron de Mis palabras { $count } palabras de { $word }.
}
