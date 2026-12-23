importer-format-skipped = { $title } ({ $id }): el formato { $format } no es compatible y se omitió
importer-file-outside = { $title } ({ $id }): el archivo { $path } está fuera de la biblioteca de calibre y se omitió
importer-file-missing = { $title } ({ $id }): falta el archivo { $path }
importer-format-same = { $title } ({ $id }): se omitió el archivo { $file }: el libro conserva un archivo de su formato, { $kept }
importer-file-repeated = { $title } ({ $id }): el archivo { $path } es el mismo archivo que otro formato del libro y se omitió
importer-file-not-a-book = { $title } ({ $id }): el archivo { $path } no es un libro { $format } y se omitió
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg no es una imagen
    [too-large] { $title } ({ $id }): cover.jpg supera los { $size } MB y se omitió
    [outside] { $title } ({ $id }): cover.jpg está fuera de la biblioteca de calibre y se omitió
    [not-a-file] { $title } ({ $id }): cover.jpg no es un archivo y se omitió
   *[missing] { $title } ({ $id }): falta cover.jpg
}
importer-exclusive-shelves = { $title } ({ $id }): varios estantes exclusivos { $shelves }; se conservó { $kept }
importer-review-skipped = { $title } ({ $id }): la reseña de Goodreads supera los { $size } MB y se omitió
importer-description-cut = { $title } ({ $id }): la descripción supera los { $size } MB y se recortó
importer-description-skipped = { $title } ({ $id }): la descripción no se puede leer y se omitió
importer-column-value-skipped = { $title } ({ $id }): el valor de la columna personalizada { $column } es demasiado grande y se omitió
importer-shelves-cut = { $title } ({ $id }): el libro está en { $count } estantes de Goodreads y conserva los primeros { $kept }
importer-book-number-changed = { $title } ({ $id }): el número en calibre está fuera de rango, así que el libro recibe el número { $number }
importer-more-warnings = { $count ->
    [one] { $title } ({ $id }): no se muestra 1 advertencia más sobre el libro
    [many] { $title } ({ $id }): no se muestran { $count } de advertencias más sobre el libro
   *[other] { $title } ({ $id }): no se muestran { $count } advertencias más sobre el libro
}
importer-table-skipped = No se puede leer la tabla { $table } de la base de datos de calibre; la importación continúa sin ella
importer-column-skipped = No se puede leer la columna personalizada { $column } de la base de datos de calibre; la importación continúa sin ella
importer-column-computed = La columna { $column } de la tabla { $table } de la base de datos de calibre calcula sus valores; la importación continúa sin ella
importer-library-unfinished = No se leyó la biblioteca de calibre porque calibre se detuvo en medio de un cambio. Abre la biblioteca en calibre y vuelve a intentarlo.
