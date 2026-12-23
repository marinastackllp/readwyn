## The import of books: "Add books", a drop of files on the window, and Import from
## calibre. crates/ryn-view/src/import/, crates/ryn-ui/src/import/, and the boards
## Import*.dc.html, LibraryDrop*.dc.html, and LibraryAdded.dc.html of design/quire/.

### "Add books".

# The button of the file dialog of "Add books".
import-add-prompt = Agregar
# The status while the app adds the books.
import-adding-books = Agregando libros
# The line of the busy toast while "Add books" reads a file (`LibraryAddProgress.dc.html`):
# $current is the number of the file in work, and $total is the number of files.
import-adding-progress = Agregando el libro { $current } de { $total }
# The line of the busy toast while "Add books" converts a file to EPUB 3.
import-converting-progress = Convirtiendo el libro { $current } de { $total } a EPUB 3
# The line of the busy toast while "Add books" sends a file to the server of another Mac.
import-uploading-progress = Subiendo el libro { $current } de { $total }
# The toast after "Add books" or a drop. Other sentences follow it: "Added 2 books to
# Home. 1 file skipped."
import-added = { $count ->
    [0] Ningún libro agregado.
    [one] 1 libro agregado.
    [many] { $count } de libros agregados.
   *[other] { $count } libros agregados.
}
import-added-to = { $count ->
    [0] Ningún libro agregado.
    [one] 1 libro agregado a { $library }.
    [many] { $count } de libros agregados a { $library }.
   *[other] { $count } libros agregados a { $library }.
}
import-files-skipped = { $count ->
    [one] 1 archivo omitido.
    [many] { $count } de archivos omitidos.
   *[other] { $count } archivos omitidos.
}
import-already = Ya en la biblioteca: { $count }.
# A comic archive without a page image.
import-no-pages = Se omitió “{ $name }”: no tiene imágenes de páginas.
# The reason is a sentence of the importer.
import-failed = No se pudo agregar { $name }: { $reason }
import-more-failed = Otros errores: { $count }.
# A library without a name, in the message of a finished import: the $library of
# library-imported, library-import-stopped, and library-compacted. It takes the place of the
# name of the library in these sentences.
import-the-library = la biblioteca

### The overlay of a drop.

import-drop-accepted = { -brand-name } agrega archivos EPUB, MOBI, AZW3, PDF y OEB, y cómics CBZ, CB7 y CBT, y convierte MOBI, AZW3, PDF y OEB a EPUB 3.
import-drop-unsaved = Primero guarda o cancela los cambios
import-drop-no-library = Abre una biblioteca para agregar libros
import-drop-no-library-note = Primero crea una biblioteca o importa una de calibre.
import-drop-cant-add = { -brand-name } no puede agregar estos archivos
import-drop-cant-add-books = { $system ->
    [mac] Esta Mac no puede agregar libros
   *[other] Este equipo no puede agregar libros
}
# The name is the name of the other device.
import-drop-needs-admin = Para agregar libros se necesita el nivel Administrador en { $name }.
# The title of a drop that adds books: "Drop to add 3 books to Home".
import-drop-add = Suelta para agregar { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
} a { $library }
# Before import-drop-accepted.
import-drop-skipped = { $count ->
    [one] Se omite 1 archivo.
    [many] Se omiten { $count } de archivos.
   *[other] Se omiten { $count } archivos.
}
# The note of a drop that adds books. "files" is the count of the dropped files.
import-drop-details = { $files ->
    [one] { -brand-name } lee sus detalles.
    [many] { -brand-name } lee sus detalles.
   *[other] { -brand-name } lee sus detalles.
}
# "formats" names the formats that the app converts: "MOBI", "MOBI and AZW3".
import-drop-details-converts = { $files ->
    [one] { -brand-name } lee sus detalles y convierte { $formats } a EPUB 3.
    [many] { -brand-name } lee sus detalles y convierte { $formats } a EPUB 3.
   *[other] { -brand-name } lee sus detalles y convierte { $formats } a EPUB 3.
}
# The last two formats of a list: "MOBI, AZW3 and PDF".
import-drop-list-and = { $rest } y { $last }
# The kind of a file of the list that the app skips.
import-drop-row-skipped = Omitido
import-drop-folder = Carpeta
import-drop-file = Archivo
# The files after the first rows of the list: "and 7 more".
import-drop-more = y { $count } más

### Import from calibre.

import-title = Importar de calibre
import-subtitle = { -brand-name } copia tu biblioteca de calibre una sola vez. calibre queda exactamente como está.
# The labels of the fields.
import-field-source = Biblioteca de calibre
import-field-into = Importar en
import-field-keeps = Qué se importa
# What comes over, for a screen reader, as one line with its items apart: "What comes
# over: Book files and covers, Book IDs and identifiers".
import-keeps-spoken = Qué se importa: { $items }
import-keeps-and = { $all }, { $item }
# What comes over and the notice under it, for a screen reader, in sentences: "What comes
# over: Book files and covers, Ratings and reviews. The time shows after you choose the
# library. You can keep using Readwyn while it runs." "keeps" is a text of
# import-keeps-spoken, "time" a text of import-time-after-choose or of the time of the
# import, and "using" a text of import-keep-using.
import-sheet-spoken = { $keeps }. { $time } { $using }
# What comes over from calibre.
import-keep-details = Títulos, autores, series y etiquetas
import-keep-files = Archivos de libros y portadas
import-keep-ids = ID de libros e identificadores
import-keep-ratings = Valoraciones y reseñas
import-keep-kobo = Datos de lectura de Kobo
import-keep-goodreads = Estantes y fechas de Goodreads
import-keep-converted = MOBI, AZW3 y PDF convertidos a EPUB 3
import-choose = Elegir…
# The name of "Choose…" for a screen reader: "Choose…" alone did not say what it chose.
import-choose-name = Elegir otra biblioteca de calibre…
# The description of "Choose…" for a screen reader: the folder of the calibre library now.
import-choose-spoken = Biblioteca de calibre actual: { $folder }
# The end of the scan for a screen reader: "Found 8 books, 43 KB in /home/ann/Calibre Library".
import-scan-spoken = { $line } en { $folder }
# The end of a scan that gave the new library another name, for a screen reader: "Found 8
# books, 43 KB in /home/ann/Old Calibre. The new library is now named Old Calibre."
import-scan-renamed-spoken = { $found }. La biblioteca nueva ahora se llama { $name }.
# The button of the folder dialog.
import-choose-prompt = Elegir
# The line under the field of the calibre library while the app scans the chosen folder.
# "Reading" means that the app reads the folder, not that the user reads a book.
import-reading = Leyendo la biblioteca…
import-new-library = Una biblioteca nueva
# The row of a new library for a screen reader while no other library can take the import:
# the only target, around the field of its name, and no choice.
import-into-new-spoken = Importar en una biblioteca nueva
import-name-placeholder = Nombre de la biblioteca
# A library without books, in the list of the libraries.
import-empty = Vacía
# The choice of an empty library, for a screen reader: "My library, empty".
import-into-empty-spoken = { $name }, vacía
# The choice of a library with books, for a screen reader: its name and its count of books
# (format-books of format.ftl). "Home, 412 books".
import-into-library-spoken = { $name }, { $books }
# The place of a choice of "Import into", for a screen reader: "1 of 2". Orca 46 says the
# place of a radio button only on Where Am I.
import-into-place-spoken = { $index } de { $count }
# What comes over into a library that has books, in place of import-keep-ids: the books
# get new IDs there (ImportIntoLibrary.dc.html).
import-keep-identifiers = Identificadores
# The label of the list of the books of the calibre library, for a library that has books.
import-field-books = Libros
# While the app compares the books of the calibre library with the books of the library.
import-books-comparing = Buscando los libros que tiene { $library }…
# Under the label "Books". "new" counts the books of the calibre library that the library
# does not have: they are first in the list, ticked.
import-books-new = { $new ->
    [0] { $library } tiene todos los libros de esta biblioteca de calibre.
    [one] 1 libro aún no está en { $library }.
    [many] { $new } de libros aún no están en { $library }.
   *[other] { $new } libros aún no están en { $library }.
}
# After import-books-new, if the library has some of the books: they are at the end of the
# list, not ticked.
import-books-have-note = Marca un libro del final para importar otra copia.
# The heading of the books that the library has, at the end of the list: "Already in Home
# library · 2".
import-books-have = Ya en { $library } · { $count }
# The notice under the fields, before the user chooses the library. "The time" is the time
# that the import will take. After the choice, the notice says "About 15 minutes for this
# library."
import-time-after-choose = La duración aparece cuando elijas la biblioteca.
import-keep-using = Puedes seguir usando { -brand-name } durante la importación. Los libros aparecen a medida que llegan.
import-cancel = Cancelar
# The status while the app starts the import.
import-starting = Iniciando la importación
# A live status for a screen reader when the import started and the window shows the
# library that the books go into, another library than before. The switch was silent.
import-window-shows-library = La ventana ahora muestra la biblioteca a la que van los libros.
# In the App Sandbox, before the user picks the folder. "default" is the folder where
# the file dialog opens.
import-sandbox-choose = Elige la carpeta de tu biblioteca de calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } solo puede abrir una carpeta que elijas. Finder se abre en { $default }.
   *[other] { -brand-name } solo puede abrir una carpeta que elijas. La ventana para elegir la carpeta se abre en { $default }.
}
import-sandbox-button = Elegir biblioteca de calibre…

### Import from an e-reader: crates/ryn-view/src/import/device.rs, and the boards
### ImportDevice*.dc.html and WelcomeDevice.dc.html. "device" is the name of the e-reader:
### "Kobo Clara 2E".

# The title of the sheet, and the way on the welcome page.
import-device-title = Importar de { $device }
# The item of the menu of "Add books".
import-device-menu = Importar de { $device }…
# The line under import-device-title on the welcome page.
import-device-welcome-line = Copia sus libros en esta biblioteca. El lector electrónico queda como está.
import-device-subtitle = { -brand-name } copia los libros. El lector electrónico queda como está.
# The label of the list.
import-device-books = Libros
# While the app reads the list of the books from the e-reader.
import-device-reading = Leyendo el lector electrónico…
# Under the label "Books": the count of the books that the library does not have.
import-device-new = { $count ->
    [one] 1 libro del lector electrónico no está en { $library }.
    [many] { $count } de libros del lector electrónico no están en { $library }.
   *[other] { $count } libros del lector electrónico no están en { $library }.
}
# After import-device-new, if the library has some of the books.
import-device-have = { $count ->
    [one] 1 más ya está en ella.
    [many] { $count } más ya están en ella.
   *[other] { $count } más ya están en ella.
}
# The check box that ticks every book, or none.
import-device-all = Todos los libros
# At the right of import-device-all: "3 of 4 chosen".
import-device-chosen = { $chosen } de { $total } elegidos
# The heading over the books that cannot come in, with their count.
import-device-cannot = Estos libros no se pueden importar · { $count }
# Why a book cannot come in, at the right of its row.
import-device-protected = Tiene protección contra copia
import-device-cloud = Solo en la nube, no en el lector electrónico
# "format" is the extension of the file: "TXT".
import-device-format = { -brand-name } no lee archivos { $format }
import-device-gone = Su archivo ya no está en el lector electrónico
import-device-damaged = Su archivo está dañado
# How far the user read a book on the e-reader, after its size: "1.1 MB · 62% read".
import-device-read = { $percent } leído
import-device-finished = terminado
import-device-not-opened = sin abrir
# A row for a screen reader, after its title: "by Jane Austen. 1.1 MB, 62% read". "facts"
# also holds a reason: "by Andy Weir. Has copy protection".
import-device-row-spoken = de { $author }. { $facts }
# The notice under the list, and under it, when the sheet offers books.
import-device-sync = Tu progreso, tus resaltados y tus notas llegan con una sincronización.
import-device-sync-offer = Cuando los libros estén aquí, { -brand-name } te la ofrece.
# The sheet when the library has every book of the e-reader.
import-device-none = Todos los libros de { $device } ya están en { $library }.
# The sheet when the e-reader has no book.
import-device-no-books = No hay libros en { $device }.
import-device-cancel = Cancelar
import-device-done = Listo
# The title of the import in the sidebar while it runs.
import-device-running = Importando de { $device }
# The notice in the library while the import runs, under its bar.
import-device-note = Mantén { $device } conectado. Puedes leer mientras se importa.
# The notice after the import. "books" is a count: "10 books".
import-device-imported = Importado de { $device } en { $library }: { $books }.
import-device-imported-none = No llegó ningún libro nuevo de { $device }.
import-device-left-out = { $count ->
    [one] 1 libro no se importó.
    [many] { $count } de libros no se importaron.
   *[other] { $count } libros no se importaron.
}
# A book that did not come in, and why, under import-device-left-out.
import-device-why-protected = { $title }: tiene protección contra copia
import-device-why-cloud = { $title }: solo en la nube, no en el lector electrónico
import-device-why-format = { $title }: { -brand-name } no lee archivos { $format }
import-device-why-gone = { $title }: su archivo ya no está en el lector electrónico
import-device-why-damaged = { $title }: el archivo está dañado
import-device-more = { $count ->
    [one] 1 libro más no se importó.
    [many] { $count } de libros más no se importaron.
   *[other] { $count } libros más no se importaron.
}
# The buttons of the notice.
import-device-show = Mostrar los libros nuevos
import-device-bring = Traer progreso y resaltados…
# The notice after a fault. The message of the fault follows import-device-stopped, for
# example "The disk is full. Make space on the disk, then try again."
import-device-unplugged = La importación se detuvo: se desconectó el lector electrónico.
import-device-stopped = La importación se detuvo.
import-device-connect-again = En { $library }: { $done } de { $books }. Conecta el lector electrónico e importa de nuevo para traer el resto.
import-device-again = En { $library }: { $done } de { $books }. Importa de nuevo para traer el resto.

### "Import from Goodreads": crates/ryn-view/src/sync/service_review.rs,
### crates/ryn-ui/src/sync/goodreads_import.rs, and the boards ImportGoodreads*.dc.html.

# The title of the sheet before the import and in its review.
import-goodreads-title = Importar de Goodreads
# The line under the title before a file (`ImportGoodreads.dc.html`).
import-goodreads-subtitle = Tus estantes, valoraciones, reseñas y fechas de lectura, desde una exportación de Goodreads.
# The steps of the sheet. $books and $export are import-goodreads-my-books and
# import-goodreads-import-and-export: the names of the pages of goodreads.com, in bold.
import-goodreads-step-open = En goodreads.com, abre { $books } y luego { $export }.
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-my-books = My Books
# The name of a page of goodreads.com. Goodreads shows it in English.
import-goodreads-import-and-export = Import and export
# $button is import-goodreads-export-library, in bold.
import-goodreads-step-export = Haz clic en { $button }. Cuando la exportación esté lista, descárgala.
# The name of a button of goodreads.com. Goodreads shows it in English.
import-goodreads-export-library = Export Library
# $file is the name of the file of the export, goodreads_library_export.csv.
import-goodreads-step-choose = Elige el archivo aquí. Se llama { $file }.
# The notice under the steps: the import adds no book.
import-goodreads-notice = Solo cambian los libros que { $library } ya tiene.
import-goodreads-notice-note = Primero verás cada cambio. Las reseñas llegan completas, incluso las largas.
# The button of the sheet, and the button of the file dialog.
import-goodreads-choose = Elegir archivo…
import-goodreads-prompt = Elegir
# The chosen file did not read, and no fault of the computer tells why.
import-goodreads-not-read = { -brand-name } no pudo leer este archivo. Elige el archivo que da Export Library.
# The chosen file is larger than the app reads. $size is the limit in MB.
import-goodreads-too-large = Este archivo es demasiado grande para una importación: { -brand-name } lee hasta { $size } MB. No se importó nada. Divide el archivo e importa cada parte.
# The chosen file is not text.
import-goodreads-not-text = Este archivo no es una exportación de la biblioteca de Goodreads: no es un archivo de texto. Elige el archivo que genera Export Library.
# The body of the sheet while the app reads the file and finds its books.
import-goodreads-reading = Leyendo la exportación…
import-goodreads-reading-note = { -brand-name } busca cada libro de la exportación en { $library }.
# The line under the title of the review (`ImportGoodreadsReview.dc.html`). $file is the
# name of the file.
import-goodreads-review-subtitle = { $file } · marca los cambios que quieres importar. No cambia nada hasta que importes.
# The words after the changes of a book: how the export found the book in the library.
import-goodreads-found-by-id = encontrado por ID de Goodreads
import-goodreads-found-by-isbn = encontrado por ISBN
import-goodreads-found-by-title = encontrado por título y autor
# The note under the whole text of a review of which the library has only the start: a
# sync with Goodreads gives only the first 300 characters of a review.
import-goodreads-whole-review = La reseña completa, { $length } caracteres. { $library } tiene los primeros { $start }: una sincronización con Goodreads no da más.
# The note under the changes that tick together: the status and its date read, a review
# and its spoiler flag.
import-goodreads-linked = Estos cambios llegan juntos.
# The button of the review.
import-goodreads-import-changes = { $count ->
    [one] Importar 1 cambio
    [many] Importar { $count } de cambios
   *[other] Importar { $count } cambios
}
# The button of the review while the app reads the export.
import-goodreads-import = Importar
# The button of the review while the import runs.
import-goodreads-importing = Importando…
# The group of the books of the export that the import does not change, with the words
# after its heading: "Not imported · 3 books of the export".
import-goodreads-not-imported = No importados
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 libro de la exportación
    [many] { $count } de libros de la exportación
   *[other] { $count } libros de la exportación
}
# Why a book of the export is not imported.
import-goodreads-not-in-library = No está en { $library }
import-goodreads-several-books = Coincide con { $count } libros de { $library }
import-goodreads-another-edition = Otra edición de la exportación coincide con este libro
# The line under the changes: the books of the export that the library has with each value.
import-goodreads-same = { $count ->
    [one] Otro libro de la exportación es igual en { $library }.
    [many] Otros { $count } de libros de la exportación son iguales en { $library }.
   *[other] Otros { $count } libros de la exportación son iguales en { $library }.
}
# The review has no change (`ImportGoodreadsNothing.dc.html`).
import-goodreads-nothing = Nada que importar
# The note under import-goodreads-nothing, if some books are not imported.
import-goodreads-nothing-other-same = { $count ->
    [one] El otro libro de la exportación es igual en { $library }.
    [many] Los otros { $count } de libros de la exportación son iguales en { $library }.
   *[other] Los otros { $count } libros de la exportación son iguales en { $library }.
}
# The note under import-goodreads-nothing, if each book of the export is the same.
import-goodreads-nothing-all-same = { $count ->
    [one] El libro de la exportación es igual en { $library }.
    [many] Los { $count } de libros de la exportación son iguales en { $library }.
   *[other] Los { $count } libros de la exportación son iguales en { $library }.
}
# The note under import-goodreads-nothing, if no book of the export is in the library.
import-goodreads-nothing-none = Ningún libro de la exportación está en { $library }.
# The summary of the import (`ImportGoodreadsDone.dc.html`).
import-goodreads-done-title = Importado de Goodreads
import-goodreads-done-changed = { $count ->
    [one] 1 libro cambiado en { $library }
    [many] { $count } de libros cambiados en { $library }
   *[other] { $count } libros cambiados en { $library }
}
import-goodreads-done-nothing = No cambió nada en { $library }.
# The words after the heading "Left out" of the summary.
import-goodreads-done-didnt-come = { " " }· estos no se importaron
# A change of the summary that the user did not tick.
import-goodreads-left-unticked = Sin marcar.
# A notice after an import whose sheet closed (a switch of the library).
import-goodreads-state-imported = { $count ->
    [one] Se importaron los cambios de 1 libro desde Goodreads.
    [many] Se importaron los cambios de { $count } de libros desde Goodreads.
   *[other] Se importaron los cambios de { $count } libros desde Goodreads.
}
