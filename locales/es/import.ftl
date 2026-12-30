import-add-prompt = Agregar
import-adding-books = Agregando libros
import-adding-progress = Agregando el libro { $current } de { $total }
import-converting-progress = Convirtiendo el libro { $current } de { $total } a EPUB 3
import-uploading-progress = Subiendo el libro { $current } de { $total }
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
import-no-pages = Se omitió “{ $name }”: no tiene imágenes de páginas.
import-failed = No se pudo agregar { $name }: { $reason }
import-more-failed = Otros errores: { $count }.
import-not-reviewed = { $count ->
    [one] 1 archivo parece un libro que tienes, por lo que no se agregó.
    [many] { $count } de archivos parecen libros que tienes, por lo que no se agregaron.
   *[other] { $count } archivos parecen libros que tienes, por lo que no se agregaron.
}
import-the-library = la biblioteca

import-drop-accepted = { -brand-name } agrega archivos EPUB, MOBI, AZW3, PDF y OEB, y cómics CBZ, CB7 y CBT, y convierte MOBI, AZW3, PDF y OEB a EPUB 3.
import-drop-unsaved = Primero guarda o cancela los cambios
import-drop-no-library = Abre una biblioteca para agregar libros
import-drop-no-library-note = Primero crea una biblioteca o importa una de calibre.
import-drop-cant-add = { -brand-name } no puede agregar estos archivos
import-drop-cant-add-books = { $system ->
    [mac] Esta Mac no puede agregar libros
   *[other] Este equipo no puede agregar libros
}
import-drop-needs-admin = Para agregar libros se necesita el nivel Administrador en { $name }.
import-drop-add = Suelta para agregar { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
} a { $library }
import-drop-skipped = { $count ->
    [one] Se omite 1 archivo.
    [many] Se omiten { $count } de archivos.
   *[other] Se omiten { $count } archivos.
}
import-drop-details = { $files ->
    [one] { -brand-name } lee sus detalles.
    [many] { -brand-name } lee sus detalles.
   *[other] { -brand-name } lee sus detalles.
}
import-drop-details-converts = { $files ->
    [one] { -brand-name } lee sus detalles y convierte { $formats } a EPUB 3.
    [many] { -brand-name } lee sus detalles y convierte { $formats } a EPUB 3.
   *[other] { -brand-name } lee sus detalles y convierte { $formats } a EPUB 3.
}
import-drop-list-and = { $rest } y { $last }
import-drop-row-skipped = Omitido
import-drop-folder = Carpeta
import-drop-file = Archivo
import-drop-more = y { $count } más

import-title = Importar de calibre
import-subtitle = { -brand-name } copia tu biblioteca de calibre una sola vez. calibre queda exactamente como está.
import-field-source = Biblioteca de calibre
import-field-into = Importar en
import-field-keeps = Qué se importa
import-keeps-spoken = Qué se importa: { $items }
import-keeps-and = { $all }, { $item }
import-sheet-spoken = { $keeps }. { $time } { $using }
import-keep-details = Títulos, autores, series y etiquetas
import-keep-files = Archivos de libros y portadas
import-keep-ids = ID de libros e identificadores
import-keep-ratings = Valoraciones y reseñas
import-keep-kobo = Datos de lectura de Kobo
import-keep-goodreads = Estantes y fechas de Goodreads
import-keep-converted = MOBI, AZW3 y PDF convertidos a EPUB 3
import-choose = Elegir…
import-choose-name = Elegir otra biblioteca de calibre…
import-choose-spoken = Biblioteca de calibre actual: { $folder }
import-scan-spoken = { $line } en { $folder }
import-scan-renamed-spoken = { $found }. La biblioteca nueva ahora se llama { $name }.
import-choose-prompt = Elegir
import-reading = Leyendo la biblioteca…
import-new-library = Una biblioteca nueva
import-into-new-spoken = Importar en una biblioteca nueva
import-name-placeholder = Nombre de la biblioteca
import-empty = Vacía
import-into-empty-spoken = { $name }, vacía
import-into-library-spoken = { $name }, { $books }
import-into-place-spoken = { $index } de { $count }
import-keep-identifiers = Identificadores
import-field-books = Libros
import-books-comparing = Buscando los libros que tiene { $library }…
import-books-new = { $new ->
    [0] { $library } tiene todos los libros de esta biblioteca de calibre.
    [one] 1 libro aún no está en { $library }.
    [many] { $new } de libros aún no están en { $library }.
   *[other] { $new } libros aún no están en { $library }.
}
import-books-have-note = Marca un libro del final para importar otra copia.
import-books-have = Ya en { $library } · { $count }
import-time-after-choose = La duración aparece cuando elijas la biblioteca.
import-keep-using = Puedes seguir usando { -brand-name } durante la importación. Los libros aparecen a medida que llegan.
import-cancel = Cancelar
import-starting = Iniciando la importación
import-window-shows-library = La ventana ahora muestra la biblioteca a la que van los libros.
import-sandbox-choose = Elige la carpeta de tu biblioteca de calibre.
import-sandbox-note = { $system ->
    [mac] { -brand-name } solo puede abrir una carpeta que elijas. Finder se abre en { $default }.
   *[other] { -brand-name } solo puede abrir una carpeta que elijas. La ventana para elegir la carpeta se abre en { $default }.
}
import-sandbox-button = Elegir biblioteca de calibre…

import-device-title = Importar de { $device }
import-device-menu = Importar de { $device }…
import-device-welcome-line = Copia sus libros en esta biblioteca. El lector electrónico queda como está.
import-device-subtitle = { -brand-name } copia los libros. El lector electrónico queda como está.
import-device-books = Libros
import-device-reading = Leyendo el lector electrónico…
import-device-new = { $count ->
    [one] 1 libro del lector electrónico no está en { $library }.
    [many] { $count } de libros del lector electrónico no están en { $library }.
   *[other] { $count } libros del lector electrónico no están en { $library }.
}
import-device-have = { $count ->
    [one] 1 más ya está en ella.
    [many] { $count } más ya están en ella.
   *[other] { $count } más ya están en ella.
}
import-device-all = Todos los libros
import-device-chosen = { $chosen } de { $total } elegidos
import-device-cannot = Estos libros no se pueden importar · { $count }
import-device-protected = Tiene protección contra copia
import-device-needs-password = Necesita una contraseña
import-device-cloud = Solo en la nube, no en el lector electrónico
import-device-format = { -brand-name } no lee archivos { $format }
import-device-gone = Su archivo ya no está en el lector electrónico
import-device-damaged = Su archivo está dañado
import-device-read = { $percent } leído
import-device-finished = terminado
import-device-not-opened = sin abrir
import-device-row-spoken = de { $author }. { $facts }
import-device-sync = Tu progreso, tus resaltados y tus notas llegan con una sincronización.
import-device-sync-offer = Cuando los libros estén aquí, { -brand-name } te la ofrece.
import-device-none = Todos los libros de { $device } ya están en { $library }.
import-device-no-books = No hay libros en { $device }.
import-device-cancel = Cancelar
import-device-done = Listo
import-device-running = Importando de { $device }
import-device-note = Mantén { $device } conectado. Puedes leer mientras se importa.
import-device-imported = Importado de { $device } en { $library }: { $books }.
import-device-imported-none = No llegó ningún libro nuevo de { $device }.
import-device-left-out = { $count ->
    [one] 1 libro no se importó.
    [many] { $count } de libros no se importaron.
   *[other] { $count } libros no se importaron.
}
import-device-why-protected = { $title }: tiene protección contra copia
import-device-why-needs-password = { $title }: necesita una contraseña
import-device-why-cloud = { $title }: solo en la nube, no en el lector electrónico
import-device-why-format = { $title }: { -brand-name } no lee archivos { $format }
import-device-why-gone = { $title }: su archivo ya no está en el lector electrónico
import-device-why-damaged = { $title }: el archivo está dañado
import-device-more = { $count ->
    [one] 1 libro más no se importó.
    [many] { $count } de libros más no se importaron.
   *[other] { $count } libros más no se importaron.
}
import-device-show = Mostrar los libros nuevos
import-device-bring = Traer progreso y resaltados…
import-device-unplugged = La importación se detuvo: se desconectó el lector electrónico.
import-device-stopped = La importación se detuvo.
import-device-connect-again = En { $library }: { $done } de { $books }. Conecta el lector electrónico e importa de nuevo para traer el resto.
import-device-again = En { $library }: { $done } de { $books }. Importa de nuevo para traer el resto.

import-goodreads-title = Importar de Goodreads
import-goodreads-subtitle = Tus estantes, valoraciones, reseñas y fechas de lectura, desde una exportación de Goodreads.
import-goodreads-step-open = En goodreads.com, abre { $books } y luego { $export }.
import-goodreads-my-books = My Books
import-goodreads-import-and-export = Import and export
import-goodreads-step-export = Haz clic en { $button }. Cuando la exportación esté lista, descárgala.
import-goodreads-export-library = Export Library
import-goodreads-step-choose = Elige el archivo aquí. Se llama { $file }.
import-goodreads-notice = Solo cambian los libros que { $library } ya tiene.
import-goodreads-notice-note = Primero verás cada cambio. Las reseñas llegan completas, incluso las largas.
import-goodreads-choose = Elegir archivo…
import-goodreads-prompt = Elegir
import-goodreads-not-read = { -brand-name } no pudo leer este archivo. Elige el archivo que da Export Library.
import-goodreads-too-large = Este archivo es demasiado grande para una importación: { -brand-name } lee hasta { $size } MB. No se importó nada. Divide el archivo e importa cada parte.
import-goodreads-not-text = Este archivo no es una exportación de la biblioteca de Goodreads: no es un archivo de texto. Elige el archivo que genera Export Library.
import-goodreads-reading = Leyendo la exportación…
import-goodreads-reading-note = { -brand-name } busca cada libro de la exportación en { $library }.
import-goodreads-review-subtitle = { $file } · marca los cambios que quieres importar. No cambia nada hasta que importes.
import-goodreads-found-by-id = encontrado por ID de Goodreads
import-goodreads-found-by-isbn = encontrado por ISBN
import-goodreads-found-by-title = encontrado por título y autor
import-goodreads-whole-review = La reseña completa, { $length } caracteres. { $library } tiene los primeros { $start }: una sincronización con Goodreads no da más.
import-goodreads-linked = Estos cambios llegan juntos.
import-goodreads-import-changes = { $count ->
    [one] Importar 1 cambio
    [many] Importar { $count } de cambios
   *[other] Importar { $count } cambios
}
import-goodreads-import = Importar
import-goodreads-importing = Importando…
import-goodreads-not-imported = No importados
import-goodreads-not-imported-tail = { " " }· { $count ->
    [one] 1 libro de la exportación
    [many] { $count } de libros de la exportación
   *[other] { $count } libros de la exportación
}
import-goodreads-not-in-library = No está en { $library }
import-goodreads-several-books = Coincide con { $count } libros de { $library }
import-goodreads-another-edition = Otra edición de la exportación coincide con este libro
import-goodreads-same = { $count ->
    [one] Otro libro de la exportación es igual en { $library }.
    [many] Otros { $count } de libros de la exportación son iguales en { $library }.
   *[other] Otros { $count } libros de la exportación son iguales en { $library }.
}
import-goodreads-nothing = Nada que importar
import-goodreads-nothing-other-same = { $count ->
    [one] El otro libro de la exportación es igual en { $library }.
    [many] Los otros { $count } de libros de la exportación son iguales en { $library }.
   *[other] Los otros { $count } libros de la exportación son iguales en { $library }.
}
import-goodreads-nothing-all-same = { $count ->
    [one] El libro de la exportación es igual en { $library }.
    [many] Los { $count } de libros de la exportación son iguales en { $library }.
   *[other] Los { $count } libros de la exportación son iguales en { $library }.
}
import-goodreads-nothing-none = Ningún libro de la exportación está en { $library }.
import-goodreads-nothing-reasons = Ningún libro de la exportación se puede importar a { $library }. La lista indica los motivos.
import-goodreads-done-title = Importado de Goodreads
import-goodreads-done-changed = { $count ->
    [one] 1 libro cambiado en { $library }
    [many] { $count } de libros cambiados en { $library }
   *[other] { $count } libros cambiados en { $library }
}
import-goodreads-done-nothing = No cambió nada en { $library }.
import-goodreads-done-didnt-come = { " " }· estos no se importaron
import-goodreads-left-unticked = Sin marcar.
import-goodreads-state-imported = { $count ->
    [one] Se importaron los cambios de 1 libro desde Goodreads.
    [many] Se importaron los cambios de { $count } de libros desde Goodreads.
   *[other] Se importaron los cambios de { $count } libros desde Goodreads.
}
import-device-not-loaded = No se pudieron cargar los libros del dispositivo. { $reason }
import-goodreads-not-complete = No se completó la importación de Goodreads. { $reason }
import-library-not-read = No se leyó la biblioteca de calibre. { $reason }
import-not-compared = No se compararon los libros con la biblioteca. { $reason }
import-not-started = No se inició la importación. { $reason }
import-not-stopped = No se detuvo la importación. { $reason }
