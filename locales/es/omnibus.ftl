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

omnibus-merge-menu = Combinar en un libro…
omnibus-merge-line = Un libro nuevo a partir de los { $books }
omnibus-merge-needs-epub = Cada libro necesita un EPUB
omnibus-merge-needs-two = Selecciona dos o más libros
omnibus-reading-books = Leyendo los libros
omnibus-merge-title = Combinar en un libro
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
omnibus-series-none = Ninguna
omnibus-number = Número en la serie
omnibus-change-cover = Cambiar portada
omnibus-no-cover = Sin portada
omnibus-cover-of = La portada de { $title }
omnibus-cover-pages = Empezar cada libro con su portada
omnibus-cover-pages-line = Cada libro se abre en su propia página de portada.
omnibus-remove-books = Quitar los libros combinados
omnibus-remove-books-on = Activado: los { $count } libros salen de la biblioteca, con sus resaltados, su progreso y sus lecturas.
omnibus-remove-books-off = Desactivado: los { $count } libros se quedan, con sus resaltados, su progreso y sus lecturas.
omnibus-summary = El nuevo libro tiene un solo EPUB con una entrada de contenido para cada libro.
omnibus-summary-pages = El nuevo libro tiene un solo EPUB con una entrada de contenido para cada libro. Aprox. { $pages }.
omnibus-merge = Combinar { $books }
omnibus-title-needed = Ponle un título al nuevo libro.
omnibus-number-invalid = El número en la serie no es un número. Escribe un número, por ejemplo 2 o 2.5.
omnibus-merging = Combinando los libros
omnibus-merged = Combinado en “{ $title }”: { $books }.

omnibus-reading-contents = Leyendo el contenido
omnibus-no-entry-to-split = Este libro no tiene ninguna entrada de contenido por la que dividirlo.
omnibus-split-title = Dividir en libros
omnibus-split-help = Marca cada entrada que empieza un libro nuevo. Un libro llega hasta la siguiente entrada marcada. Cada nuevo libro recibe los autores de este libro y no tiene portada.
omnibus-part-title = Título del nuevo libro
omnibus-part-checked-spoken = Marcada. Tab va al título del nuevo libro.
omnibus-split-count = Libro { $number } · ~{ $pages }
omnibus-before-entry = { $entry } va antes de la primera entrada marcada: no está en ningún libro nuevo.
omnibus-before-text = El texto anterior a la primera entrada marcada no está en ningún libro nuevo.
omnibus-before-entries = Las entradas anteriores a la primera entrada marcada no están en ningún libro nuevo.
omnibus-remove-source = Quitar el libro de origen
omnibus-remove-source-on = Activado: { $title } sale de la biblioteca, con sus resaltados, su progreso y sus lecturas.
omnibus-remove-source-off = Desactivado: { $title } se queda, con sus resaltados, su progreso y sus lecturas.
omnibus-new-books = { $count ->
    [one] 1 libro nuevo.
    [many] { $shown } de libros nuevos.
   *[other] { $shown } libros nuevos.
}
omnibus-note-source-goes = El libro de origen sale de la biblioteca.
omnibus-note-source-stays = El libro de origen no cambia.
omnibus-split = Dividir en { $books }
omnibus-check-an-entry = Marca una entrada para empezar un libro nuevo.
omnibus-part-title-needed = Ponle un título al libro de “{ $entry }”.
omnibus-splitting = Dividiendo el libro
omnibus-made = Creado a partir de “{ $title }”: { $books }.
omnibus-contents-not-loaded = No se pudo cargar el contenido del libro. { $reason }
omnibus-not-merged = No se combinaron los libros. { $reason }
omnibus-not-split = No se dividió el libro. { $reason }
