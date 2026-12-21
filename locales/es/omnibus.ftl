## The merge of books into one book and the split of a book: crates/ryn-view/src/omnibus/,
## crates/ryn-ui/src/omnibus/, and the boards EpubMerge.dc.html and EpubSplit.dc.html of
## design/quire/. "shown" is a count with a group separator.

# A count of books and a count of pages, in the other texts.
omnibus-books = { $count ->
    [one] 1 libro
    [many] { $shown } de libros
   *[other] { $shown } libros
}
omnibus-pages = { $count ->
    [one] 1 página
    [many] { $shown } de páginas
   *[other] { $shown } páginas
}
omnibus-more-actions = Más acciones
omnibus-cancel = Cancelar

### The merge sheet.

# The item of the "…" menu of the selection bar, and its second line.
omnibus-merge-menu = Combinar en un libro…
omnibus-merge-line = Un libro nuevo a partir de los { $books }
omnibus-merge-needs-epub = Cada libro necesita un EPUB
# The second line of the item while fewer than two books of the selection show.
omnibus-merge-needs-two = Selecciona dos o más libros
# The status while the app reads the books.
omnibus-reading-books = Leyendo los libros
omnibus-merge-title = Combinar en un libro
# The heading with more than two authors: "4 books · Ann, Bo and 2 other authors".
omnibus-heading-many-authors = { $books } · { $first }, { $second } y { $others ->
    [one] 1 autor más
    [many] { $others } de autores más
   *[other] { $others } autores más
}
omnibus-books-in-order = Libros, en orden
omnibus-move-up = Mover arriba
omnibus-move-down = Mover abajo
omnibus-title = Título
omnibus-authors = Autores
omnibus-add-author = Agregar autor
omnibus-series = Serie
# The placeholder of the series.
omnibus-series-none = Ninguna
omnibus-number = Número en la serie
omnibus-change-cover = Cambiar portada
omnibus-no-cover = Sin portada
omnibus-cover-of = La portada de { $title }
omnibus-cover-pages = Empezar cada libro con su portada
omnibus-cover-pages-line = Cada libro se abre en su propia página de portada.
omnibus-remove-books = Quitar los libros combinados
# The line under the switch. "go" means that the books leave the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-books-on = Activado: los { $count } libros salen de la biblioteca, con sus resaltados, su progreso y sus lecturas.
omnibus-remove-books-off = Desactivado: los { $count } libros se quedan, con sus resaltados, su progreso y sus lecturas.
omnibus-summary = El nuevo libro tiene un solo EPUB con una entrada de contenido para cada libro.
omnibus-summary-pages = El nuevo libro tiene un solo EPUB con una entrada de contenido para cada libro. Aprox. { $pages }.
# The button: "Merge 3 books".
omnibus-merge = Combinar { $books }
omnibus-title-needed = Ponle un título al nuevo libro.
omnibus-number-invalid = El número en la serie no es un número. Escribe un número, por ejemplo 2 o 2.5.
# The status while the app merges.
omnibus-merging = Combinando los libros
omnibus-merged = Combinado en “{ $title }”: { $books }.

### The split sheet.

# The status while the app reads the contents.
omnibus-reading-contents = Leyendo el contenido
omnibus-no-entry-to-split = Este libro no tiene ninguna entrada de contenido por la que dividirlo.
omnibus-split-title = Dividir en libros
# "Check" means: tick the box of an entry in the contents.
omnibus-split-help = Marca cada entrada que empieza un libro nuevo. Un libro llega hasta la siguiente entrada marcada. Cada nuevo libro recibe los autores de este libro y no tiene portada.
# The placeholder of the title of a new book.
omnibus-part-title = Título del nuevo libro
# The count of a checked entry: "Book 2 · ~120 pages".
omnibus-split-count = Libro { $number } · ~{ $pages }
omnibus-before-entry = { $entry } va antes de la primera entrada marcada: no está en ningún libro nuevo.
omnibus-before-text = El texto anterior a la primera entrada marcada no está en ningún libro nuevo.
omnibus-before-entries = Las entradas anteriores a la primera entrada marcada no están en ningún libro nuevo.
omnibus-remove-source = Quitar el libro de origen
# The line under the switch. "goes" means that the book leaves the library. A read is one
# reading of a book, with its start and its finish (a noun, not the verb).
omnibus-remove-source-on = Activado: { $title } sale de la biblioteca, con sus resaltados, su progreso y sus lecturas.
omnibus-remove-source-off = Desactivado: { $title } se queda, con sus resaltados, su progreso y sus lecturas.
omnibus-new-books = { $count ->
    [one] 1 libro nuevo.
    [many] { $shown } de libros nuevos.
   *[other] { $shown } libros nuevos.
}
omnibus-note-source-goes = El libro de origen sale de la biblioteca.
omnibus-note-source-stays = El libro de origen no cambia.
# The button: "Split into 3 books".
omnibus-split = Dividir en { $books }
# The error if no entry is ticked. "Check" means: tick the box of an entry.
omnibus-check-an-entry = Marca una entrada para empezar un libro nuevo.
omnibus-part-title-needed = Ponle un título al libro de “{ $entry }”.
# The status while the app splits.
omnibus-splitting = Dividiendo el libro
omnibus-made = Creado a partir de “{ $title }”: { $books }.
