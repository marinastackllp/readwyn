## The messages of the core of the app: crates/ryn-core. A toast, a sheet, a report, or the
## state of a download shows each message.

### The downloads of the dictionaries, the voices, the 3D materials, and the accent icons.

# The state of a download that failed: "The download stopped: the connection was lost." The
# row of the download shows "Try again" beside it. $reason is one of the clauses
# core-download-* below, or core-icon-stopped.
core-download-stopped = La descarga se detuvo: { $reason }.
core-download-unreachable = { $system ->
    [mac] esta Mac no pudo contactar con el servidor
   *[other] este equipo no pudo contactar con el servidor
}
core-download-busy = el servidor está ocupado. Vuelve a intentarlo en un minuto
core-download-server-answered = el servidor no entregó el archivo. Vuelve a intentarlo más tarde
core-download-not-written = no se puede escribir el archivo en este equipo
core-download-not-read = no se puede leer un archivo descargado
core-download-not-kept = no se puede conservar un archivo descargado
core-download-lost = se perdió la conexión
core-download-too-large = { $what ->
    [icon] el servidor envió más datos de los esperados para el icono
    [materials] el servidor envió más datos de los esperados para los materiales
    [font] el servidor envió más datos de los esperados para el tipo de letra
    [voice] el servidor envió más datos de los esperados para la voz
   *[dictionary] el servidor envió más datos de los esperados para el diccionario
}
core-download-not-expected = Un archivo descargado no es el esperado. Vuelve a descargarlo.
core-download-cannot-start = No se pudo iniciar la descarga. Sal de otras apps y vuelve a intentarlo.
core-icon-gone = El servidor ya no tiene este icono. Actualiza { -brand-name } y vuelve a intentarlo.
core-materials-gone = El servidor ya no tiene estos materiales. Actualiza { -brand-name } y vuelve a intentarlo.
core-script-font-gone = El servidor ya no tiene este tipo de letra. Actualiza { -brand-name } y vuelve a intentarlo.
core-voice-gone = El servidor ya no tiene esta voz. Actualiza { -brand-name } y vuelve a intentarlo.
core-dictionary-gone = El servidor ya no tiene este diccionario. Actualiza { -brand-name } y vuelve a intentarlo.

### The accent icons of the Dock.

# The icon helper is the small app that gives the Dock the icon of an accent.
core-icon-helper-not-made = No se pudo configurar el icono de este color de énfasis. Vuelve a intentarlo.
core-icon-no-program = Falta una parte de { -brand-name }, así que no se puede configurar el icono de este color de énfasis. Vuelve a instalar { -brand-name }.
# The detail of core-download-stopped when the user stopped the download.
core-icon-stopped = la detuviste
core-icon-of-the-app = { $accent } no tiene icono para descargar: es el icono de la app.

### The dictionaries.

core-dictionary-not-found = { $system ->
    [mac] No hay ningún diccionario “{ $name }” en esta Mac. Elige otro diccionario.
   *[other] No hay ningún diccionario “{ $name }” en este equipo. Elige otro diccionario.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } está en esta Mac y no necesita descarga.
   *[other] { $name } está en este equipo y no necesita descarga.
}
core-dictionary-not-removed = No se quitó { $name }. Vuelve a intentarlo.

### The 3D materials.

# A "tier" is a size of the 3D library (library3d-tier-*). $id is the id of the size, for
# example "nook".
core-materials-no-tier = No existe la categoría “{ $id }”.
core-materials-not-removed = No se quitaron los materiales. Vuelve a intentarlo.
core-script-font-not-removed = No se quitó el tipo de letra. Vuelve a intentarlo.

### The voices and Listen.

core-voice-not-found = No existe la voz “{ $voice }”. Elige otra voz.
core-voice-language-needed = Se necesita un idioma.
core-voice-other-language = { $voice } no habla este idioma.
core-voices-not-removed = No se quitaron las voces. Vuelve a intentarlo.
core-voice-did-not-load = No se pudo cargar la voz. Elige otra voz.
core-voice-no-sample = { $voice } aún no tiene muestra.
core-voice-none-for-book = No hay en este equipo ninguna voz en el idioma del libro.
core-audiobook-cannot-start = No se pudo iniciar Crear audiolibro. Sal de otras apps y vuelve a intentarlo.
core-audiobook-not-removed = No se quitó el audiolibro. Vuelve a intentarlo.

### The books and their files.

# The reason of a file that "Add books" skipped.
core-not-a-book-file = no es un archivo EPUB, MOBI, PDF, OEB ni de cómic
core-file-does-not-read = el archivo está dañado o no es un libro completo
# The reason of a book file that "Add books" refused, after its name.
core-file-protected = el archivo tiene protección contra copia, y { -brand-name } no lo abre
core-file-changed-while-added = el archivo cambió mientras se agregaba; vuelve a agregarlo
# "The reader" is the part of the app that reads the file, not the reader view of a book.
core-reader-failed = no se puede leer el archivo: falló la lectura de este archivo
# The book has a file of this format: "The book has a PDF file already."
core-format-already = El libro ya tiene un archivo { $format }.
core-no-book-file = { $title } no tiene archivo de libro
# The toast after "Count words" on a scanned PDF or a book of pictures only.
core-no-text-to-count = El libro no tiene texto que contar. Su número de palabras y su número de páginas quedan como estaban.
# A book that another window or another copy of the app removed while this one showed it.
core-book-gone = El libro ya no está en la biblioteca. Elige otro libro.
core-page-too-large = La página es demasiado grande para mostrarla: { $width } x { $height } píxeles. Pasa la página para seguir leyendo.
# The placeholder of a comic page whose bytes are no picture that the reader shows.
core-page-damaged = La página está dañada o no es una imagen. Pasa la página para seguir leyendo.
# The placeholder of a comic page in SVG whose drawing takes too much work or memory.
core-page-too-complex = La página es demasiado compleja para mostrarla. Pasa la página para seguir leyendo.
# The placeholder of a comic page in SVG that names a picture or another file outside the
# page: the reader does not read files that a page names.
core-page-names-files = La página usa archivos de fuera del cómic, así que no se muestra. Pasa la página para seguir leyendo.
core-book-needs-title = Un libro necesita un título.
core-cover-not-image = La portada no es una imagen JPEG, PNG ni GIF. Elige otra imagen.
core-file-has-no-cover = El archivo del libro no tiene portada.
core-bookmark-too-long = El texto del marcador es demasiado largo. Usa un texto más corto.

### Find better covers and Fetch missing details.

core-covers-select-books = Selecciona los libros para los que quieres buscar portadas.
core-covers-wait = Espera hasta que se encuentren las portadas.
core-no-metadata-source = No hay ninguna fuente de metadatos.
core-details-wait = Espera hasta que se encuentren los detalles.

### The access of the app to a folder.

core-no-access = macOS no dio a { -brand-name } acceso a { $folder }. Vuelve a elegir la carpeta.
# The command-line program in the App Sandbox: the folder of a file of a command is not a folder
# that the user allowed (SettingsLibrariesCommandLineFolders.dc.html). $folder is the path of the folder.
core-command-line-no-access = { -brand-name } no tiene acceso a { $folder }. Permite el acceso a la carpeta en Ajustes › Bibliotecas › Línea de comandos y vuelve a intentarlo.

### The devices and the sync with a Kobo or a Kindle.

# The file .readwyn/device-id on the e-reader holds no ID that this version reads: a newer
# version wrote it, or it is damaged. The app does not write over it, so no sync or send writes
# to the e-reader.
core-device-id-unreadable = { -brand-name } no puede leer el identificador de este lector electrónico en el archivo .readwyn/device-id. Puede que lo haya escrito una versión más reciente de { -brand-name }, o el archivo está dañado. { -brand-name } conserva el archivo y no escribe en el lector electrónico. Actualiza { -brand-name }, o elimina el archivo para que el lector electrónico sea un dispositivo nuevo.
# The state of a book on the device in the preview of a sync, for example "Unread → Reading".
core-sync-state-unread = Sin leer
core-sync-state-reading = Leyendo
core-sync-state-finished = Terminado
# A time of reading in the preview of a sync: "45 min", "2 h", "2 h 5 min".
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } h
core-sync-hours-minutes = { $hours } h { $minutes } min
# A time read with its seconds, when two times of a change are in the same minute:
# "35 h 26 min 40 s".
core-sync-time-and-seconds = { $time } { $seconds } s
# Progress with its last-read date, when two values of a change have the same percent:
# "100% · read 9 Oct 2026".
core-sync-progress-read-on = { $progress } · leído el { $date }
# The name of a Kobo that the app does not know: "Kobo (product 387)".
core-sync-kobo-product = Kobo (producto { $product })
# Why the sync leaves out a highlight: the highlight has no position in the copy of the book
# on the device. "place" is the position of the highlight, not the reading position.
core-sync-no-place = No tiene posición en la copia del dispositivo ({ $reason }).
core-sync-progress-stays = El progreso se queda en { -brand-name }. { $reason }
core-sync-no-epub = el libro no tiene EPUB en la biblioteca
core-sync-no-highlights-kindle = los resaltados no se envían a un Kindle
# A note of the sync: "Middlemarch: highlights cannot go to the device: …".
core-sync-highlights-cannot-go = { $title }: no se pueden enviar los resaltados al dispositivo: { $reason }
core-sync-out-of-date = Esta vista previa no está actualizada. Vuelve a abrir la sincronización.
core-sync-other-device = Ahora hay otro dispositivo conectado. Vuelve a abrir la sincronización.
# $files names the first book files that the Kobo has not added yet, and $count counts them
# all (kobo-still-adding-files).
core-sync-kobo-adding-files = { $count ->
    [one] El Kobo aún está agregando el libro { $files }. Expúlsalo, deja que termine y vuelve a conectarlo.
    [many] El Kobo aún está agregando { $count } de libros ({ $files }). Expúlsalo, deja que termine y vuelve a conectarlo.
   *[other] El Kobo aún está agregando { $count } libros ({ $files }). Expúlsalo, deja que termine y vuelve a conectarlo.
}
# Why the sync leaves out a book of the library: the book is not on the device. "It" is the
# book, and the row of the preview shows its title.
core-sync-send-first = No está en el dispositivo. Envíalo primero desde la ficha del libro.
core-sync-not-in-library = No está en esta biblioteca.
# A note of the review of a sync: the file of My Words on the device does not read.
core-sync-words-left-out = No se pueden leer las palabras de Mis palabras del dispositivo, así que esta sincronización las excluye. El resto de la sincronización continúa.
# A note of the review of a sync: a table of the device database does not read (a view, a
# table that computes its values or lacks columns).
core-sync-highlights-left-out = No se pueden leer los resaltados del dispositivo, así que esta sincronización los excluye. El resto de la sincronización continúa.
core-sync-ratings-left-out = No se pueden leer las valoraciones del dispositivo, así que esta sincronización las excluye. El resto de la sincronización continúa.
core-sync-collections-left-out = No se pueden leer las colecciones del dispositivo, así que esta sincronización las excluye. El resto de la sincronización continúa.
# A note of the review of a sync to the device: a table of the device database reads, but
# a write into it is not safe (it runs code of the database, or it lacks columns).
core-sync-highlights-not-written = No se pueden cambiar de forma segura los resaltados del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-ratings-not-written = No se pueden cambiar de forma segura las valoraciones del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-reading-not-written = No se puede cambiar de forma segura el progreso de lectura del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-collections-not-written = No se pueden cambiar de forma segura las colecciones del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-words-not-written = No se pueden cambiar de forma segura las palabras de Mis palabras del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
# A note of the review of a sync: a highlight of the device is over the length that a sync takes.
core-sync-highlight-too-long = Un resaltado o una nota del dispositivo es demasiado largo para sincronizarlo, así que esta sincronización lo excluye. El resto de la sincronización continúa.
core-device-not-ejected = No se pudo expulsar el dispositivo. Espera un momento y vuelve a intentarlo.
core-device-in-use = No se pudo expulsar el dispositivo: otro programa lo está usando. Cierra ese programa y vuelve a intentarlo.
# An eject of the system did not end in time, and the app stopped it.
core-device-eject-timed-out = No se pudo expulsar el dispositivo a tiempo. Vuelve a intentarlo.
core-device-unknown = Ninguna biblioteca conoce este dispositivo.
# The name of a device that has no name.
core-device-name = Dispositivo
core-device-book-not-there = Este libro no está en el dispositivo. Vuelve a sincronizar para ver los libros del dispositivo.
core-device-not-connected = El dispositivo no está conectado. Conéctalo y vuelve a intentarlo.
core-device-still-writing = { -brand-name } aún está escribiendo en el dispositivo. Vuelve a intentarlo cuando termine la sincronización.
# The restore of a backup of an e-reader (`readwyn-cli device restore`).
core-backup-not-found = No hay ninguna copia de seguridad con este nombre. Elige otra copia de seguridad.
core-backup-other-kind = Esta copia de seguridad es de otro tipo de lector electrónico. Elige una copia de seguridad de este lector electrónico.
core-backup-other-device = Esta copia de seguridad es de otro lector electrónico. Elige una copia de seguridad de este lector electrónico.
core-kindle-converter-failed = el conversor falló con este libro
core-kindle-no-comics = un Kindle no lee cómics
core-book-no-epub = el libro no tiene archivo EPUB
core-kindle-link-out = la carpeta del libro en el dispositivo es un enlace que sale del dispositivo
# The reasons of a send to an Android Tolino that skips a book.
core-tolino-no-comics = un Tolino no lee cómics
core-tolino-no-file = un Tolino lee EPUB, PDF y TXT, y el libro no tiene ningún archivo EPUB ni PDF
# Notes of the review of a sync from an Android Tolino.
core-sync-tolino-no-place = { $count ->
    [one] El texto marcado de 1 resaltado no aparece exactamente una vez en el libro, así que el resaltado llega sin una posición en el libro.
    [many] El texto marcado de { $count } de resaltados no aparece exactamente una vez en el libro, así que los resaltados llegan sin una posición en el libro.
   *[other] El texto marcado de { $count } resaltados no aparece exactamente una vez en el libro, así que los resaltados llegan sin una posición en el libro.
}
core-sync-tolino-unknown-entries = { $count ->
    [one] 1 entrada de notes.txt tiene una forma que { -brand-name } no conoce, así que esta sincronización la omite.
    [many] { $count } de entradas de notes.txt tienen una forma que { -brand-name } no conoce, así que esta sincronización las omite.
   *[other] { $count } entradas de notes.txt tienen una forma que { -brand-name } no conoce, así que esta sincronización las omite.
}

### What an Android Tolino lacks: the reasons of "Not available on this Tolino"
### (SyncAndroidTolino.dc.html).

core-tolino-lacks-model = El almacenamiento de un Tolino no indica su modelo.
core-tolino-lacks-firmware = Este Tolino no escribe la versión de su firmware en su almacenamiento.
core-tolino-lacks-progress = Un Tolino guarda su progreso en una base de datos dentro del dispositivo, donde un equipo no puede acceder.
core-tolino-lacks-status = Un Tolino guarda su estado de lectura dentro del dispositivo, donde un equipo no puede acceder.
core-tolino-lacks-rating = Un Tolino no guarda ninguna valoración a la que pueda acceder un equipo.
core-tolino-lacks-time = Un Tolino no guarda ningún tiempo de lectura al que pueda acceder un equipo.
core-tolino-lacks-colours = El archivo notes.txt de un Tolino no tiene colores. Los resaltados llegan en amarillo y se conserva el color que se establezca en { -brand-name }.
core-tolino-lacks-deletions = El archivo notes.txt solo crece: un resaltado que eliminas en el Tolino se queda en el archivo, así que también se queda en { -brand-name }.
core-tolino-lacks-highlights-to-device = Un Tolino guarda sus resaltados dentro del dispositivo. Un equipo solo puede leer su copia en notes.txt.
core-tolino-lacks-words = Un Tolino no guarda ninguna lista de palabras guardadas a la que pueda acceder un equipo.
core-tolino-lacks-collections = Un Tolino guarda sus colecciones dentro del dispositivo. Cuando envías un libro de un estante, va a una carpeta del estante, y el Tolino hace una colección con esa carpeta.
core-tolino-lacks-collections-old = Un Tolino guarda sus colecciones dentro del dispositivo, y este firmware no hace colecciones con las carpetas. Un libro que envías va a la carpeta Books.
core-tolino-lacks-collections-unknown = Un Tolino guarda sus colecciones dentro del dispositivo. Este Tolino no indica la versión de su firmware, así que un libro que envías va a la carpeta Books, donde cualquier firmware lo encuentra.

### My Words on a device.

core-word-not-in-library = Su libro, “{ $title }”, no está en esta biblioteca.
core-word-book-not-on-device = Su libro no está en el dispositivo.
core-word-other-library = Su libro está en otra biblioteca.
core-word-title-not-on-device = Su libro, “{ $title }”, no está en el dispositivo.
core-word-no-book = No tiene libro en { -brand-name }.

### Clean up: the findings of the checks. The panel of a check shows them (the boards
### Health*.dc.html of design/quire/).

# The missing details of a book: "No cover, ISBN".
core-health-missing = Falta: { $fields }
core-health-small-cover = La portada mide { $height } píxeles de alto
core-health-isbn = { $why ->
    [digit] El ISBN { $isbn } tiene un dígito de control incorrecto
   *[length] El ISBN { $isbn } tiene una longitud incorrecta
}
core-health-series-in-title = “{ $part }” en el título
core-health-title-case = { $case ->
    [upper] Título en mayúsculas
   *[lower] Título en minúsculas
}
core-health-author-case = { $case ->
    [upper] Autor en mayúsculas: { $author }
   *[lower] Autor en minúsculas: { $author }
}
# The first problem of a broken EPUB and the count of the others.
core-health-more-problems = { $more ->
    [one] { $first } Y 1 problema más.
    [many] { $first } Y { $more } de problemas más.
   *[other] { $first } Y { $more } problemas más.
}
core-health-drm = El EPUB tiene un archivo cifrado que no es un tipo de letra
# The toast after "Fetch missing details…" of the selection bar if no selected book misses a
# field that "Fields that count" of Missing details names: nothing starts.
core-selection-nothing-missing = Los libros seleccionados tienen todos los detalles que tiene en cuenta Limpieza.
core-health-series-gap-one = { $series }: falta el libro { $number }
core-health-series-gap = { $series }: faltan los libros { $first }–{ $last }
# Another book has the same number in the series: "Book 3 of The Expanse, as “Caliban’s War”"
# means that “Caliban’s War” is book 3 too.
core-health-series-same = Libro { $number } de { $series }, igual que “{ $title }”
core-health-series-order = El libro { $number } se publicó en { $year }, antes que el libro { $before } ({ $before_year })
core-health-spelling = “{ $name }”, también escrito “{ $main }”
core-health-epub-not-open = No se puede abrir el EPUB: el archivo está dañado.
# A file of the library folder that is a link, a pipe, or a device under the name of a
# book file, for example from a folder that another device synced.
core-blob-not-a-file = El archivo del libro es un enlace, una canalización o un dispositivo, no un archivo. { -brand-name } no lo lee. Vuelve a agregar el libro desde su archivo.
# The reason of a pair of duplicates.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Edición { $id } de Open Library
core-health-same-text = El texto de los libros coincide
# The reason of a pair of duplicate comics: the same series, the same issue number, and the
# same volume (the fields Series, Number, and Volume of ComicInfo).
core-health-same-volume = Misma serie, número y volumen
core-health-same-work = Obra { $id } de Open Library
core-health-same-title = Mismo título y autor
core-health-same-file = Mismo archivo
# The series of a book in the preview of a fix: "The Expanse, book 3".
core-health-series-book = { $series }, libro { $number }
core-health-changed-since-preview = “{ $title }” cambió desde la vista previa. Vuelve a abrir la comprobación.
core-health-title-needed = un libro necesita un título

### The libraries and the jobs.

# The name of the first library of the app.
core-first-library = Mi biblioteca
core-library-exists = Ya existe una biblioteca llamada “{ $name }”.
# A library whose library.json has a higher format than this version knows: a newer
# version of the app made it. The library does not open.
core-library-newer = Una versión más reciente de { -brand-name } creó esta biblioteca. Actualiza { -brand-name } para abrirla.
# A file of the app that does not parse: a newer version wrote it, or it is damaged. The app
# does not write over the file. $what says what the file holds (`app_file` of
# crates/ryn-host/src/config.rs): the message names no path of the app folder.
core-file-unreadable = { -brand-name } no puede leer { $what ->
    [server] los ajustes del servidor de { -brand-name }
    [access] la lista de las carpetas que readwyn-cli puede usar
    [tasks] la lista de las tareas que { -brand-name } continúa
    [connection] el archivo de la conexión con el otro dispositivo
   *[other] un archivo de sus ajustes
}. Puede que una versión más reciente de { -brand-name } haya escrito este archivo, o que el archivo esté dañado. { -brand-name } deja el archivo como está.
# The error of "Reset" of a file that the app can read again (another process changed it, or
# it is not there): the reset changes nothing. $what is the key of core-file-unreadable.
core-reset-file-reads = { -brand-name } ya puede leer { $what ->
    [server] los ajustes del servidor de { -brand-name }
    [access] la lista de las carpetas que readwyn-cli puede usar
    [tasks] la lista de las tareas que { -brand-name } continúa
    [connection] el archivo de la conexión con el otro dispositivo
   *[other] este archivo
}, así que no hay nada que restablecer.
# The error of "Delete library" for the only library of the server. Settings › Libraries
# dims "Delete…" for it, so the user sees the error only after a change on another device.
core-library-last = No se puede eliminar la única biblioteca. Primero crea otra biblioteca.
# The error of "Delete library" when a folder of the deleted library could not be
# deleted: $folder is its path. The reason of the system goes to the log.
core-library-folder-stays = La biblioteca se eliminó, pero su carpeta se conserva: { $folder }. Elimina la carpeta manualmente.
core-jobs-busy = La biblioteca está ejecutando una importación, una liberación de espacio o una búsqueda de portadas o detalles. Espera hasta que termine.
# The reason of a step of the background that stopped on a fault of the app (library-job-failed).
core-job-stopped-unexpectedly = { -brand-name } encontró un problema inesperado. Vuelve a intentarlo.
# A warning of an import: "book 12: the original stays without a converted EPUB 3: …".
# $book is the id number of the book in the library, not its place in the import.
core-job-no-converted-epub = libro { $book }: el original se queda sin EPUB 3 convertido: { $reason }
# The last warning of a job with more warnings than the report shows.
core-job-more-warnings = { $count ->
    [one] No se muestra 1 advertencia más
    [many] No se muestran { $count } de advertencias más
   *[other] No se muestran { $count } advertencias más
}
core-calibre-choose-folder = Elige la carpeta de la biblioteca de calibre.
core-calibre-not-a-library = { $folder } no es una biblioteca de calibre: no tiene el archivo metadata.db. Elige la carpeta de tu biblioteca de calibre.
# The name of a new library of an import from calibre: the name field of the import sheet
# starts with it, and the import gives it if the folder has no name.
core-calibre-library-name = Biblioteca de calibre
core-import-stopped = La importación se detuvo antes de terminar. Vuelve a iniciarla.
# A call that a process refused before it ran, because it gives the libraries to another
# process.
core-call-not-run = Las bibliotecas pasaron a otro proceso antes de que se ejecutara la llamada. Vuelve a intentarlo en un momento.
# A call that reaches the libraries while the switch "Readwyn server" moves them between
# the app and the background server.
core-libraries-moving = Las bibliotecas se están moviendo hacia o desde el servidor de { -brand-name }. Vuelve a intentarlo en un momento.
# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-image-not-image = { $what ->
    [spine] El lomo no es una imagen JPEG, PNG ni GIF. Elige otra imagen.
   *[cover] La portada no es una imagen JPEG, PNG ni GIF. Elige otra imagen.
}
core-image-too-large = { $what ->
    [spine] La imagen del lomo ocupa más de { $size } MB. Elige una imagen más pequeña.
   *[cover] La imagen de la portada ocupa más de { $size } MB. Elige una imagen más pequeña.
}
core-no-device = No hay ningún dispositivo conectado.
core-no-source-cover = Ninguna fuente tiene una portada para este libro.
core-source-no-cover = { $source } no tiene una portada para este libro.
# A fetch of the metadata sources that failed (Fetch details, Fetch a cover, Fetch missing
# details, Find better covers): one sentence for each source, by its name.
# The source answered that it gets too many requests (HTTP 429).
core-source-busy = { $source } no puede atender más solicitudes ahora. Vuelve a intentarlo en unos minutos.
# The request did not reach the source.
core-source-unreachable = { -brand-name } no pudo contactar con { $source }. Comprueba la conexión a internet.
# The source answered with an error of its own.
core-source-failed = { $source } no pudo responder ahora. Vuelve a intentarlo más tarde.
# The source answered with a text that is not what it gives.
core-source-unreadable = { $source } dio una respuesta que { -brand-name } no pudo leer. Vuelve a intentarlo más tarde.
# The source gave a cover that is not an image, or a placeholder.
core-source-cover-unreadable = La portada de { $source } no es una imagen que { -brand-name } pueda usar. Elige una portada de otra fuente.
# No source had the book, and this source answered that it does not know it.
core-source-not-found = { $source } no conoce este libro. Comprueba el título y el autor, o prueba otra fuente.
core-connect-account-first = Primero conecta tu cuenta de { $service }.
# The request did not reach the service.
core-service-unreachable = { -brand-name } no pudo contactar con { $service }. Comprueba la conexión a internet.
# The service answered that it gets too many requests (HTTP 429).
core-service-busy = { $service } no puede atender más solicitudes ahora. Vuelve a intentarlo en unos minutos.
# The service answered with an error of its own.
core-service-failed = { $service } no pudo responder ahora. Vuelve a intentarlo más tarde.
# The service answered with a text that is not what it gives.
core-service-unreadable = { $service } dio una respuesta que { -brand-name } no pudo leer. Vuelve a intentarlo más tarde.
core-service-another-book = Otro libro de esta biblioteca ya se sincroniza con este libro en { $service }.
# A reading service refused the access (an answer 401 or 403). The message takes no text of
# the answer: `$service` is the name that the app gives the service, for example "Goodreads".
core-service-access-refused = { $service } rechazó el acceso. Vuelve a conectar tu cuenta de { $service }.
# The service needs a developer key, and the app has none: Connect asks for one
# (`SettingsLibrariesServiceKey.dc.html`).
core-service-needs-key = Primero agrega una clave de desarrollador para { $service } en Ajustes › Servicios de lectura.
# The sheet "Goodreads developer key": the key or the secret is empty.
core-service-key-blank = Escribe la clave y el secreto.
# The sheet "Goodreads developer key": a key or a secret longer than the app takes.
core-service-key-too-long = Esta clave o este secreto es demasiado largo para { $service }. Comprueba ambos y vuelve a guardar.
# The sheet "Goodreads developer key": the service refused the key (an answer 401 or 403)
# (`SettingsServiceKeyRefused.dc.html`).
core-service-key-refused = { $service } no aceptó esta clave y este secreto. Comprueba los dos y vuelve a guardar.
# The sheet "Import from Goodreads": the chosen file has no column that a library export of
# Goodreads has (`ImportGoodreadsNotExport.dc.html`). $column is the name of the column.
core-goodreads-export-no-column = Este archivo no es una exportación de la biblioteca de Goodreads: no tiene la columna “{ $column }”. Elige el archivo que genera Export Library.
# The sheet "Import from Goodreads": the chosen file is not a CSV file (a quote that does not
# close, text after a quote).
core-goodreads-export-not-csv = Este archivo no es una exportación de la biblioteca de Goodreads: no es un archivo CSV. Elige el archivo que genera Export Library.
# The sheet "Import from Goodreads": the file is larger than the app reads, or has more books.
# $size is the limit in MB.
core-goodreads-export-too-large = Este archivo es demasiado grande para una importación: { -brand-name } lee hasta { $size } MB y 100.000 libros. No se importó nada. Divide el archivo e importa cada parte.
# "Send progress to Goodreads": the book was not on currently-reading on the service at the
# last sync, or has no id there.
core-service-progress-not-reading = En la última sincronización, este libro no estaba en el estante “currently-reading” de { $service }. Primero sincroniza su estado con { $service }.
# A key or a sign-in of a reading service: the secret store of the system did not read or
# save it (a locked Keychain of macOS, no Secret Service on Linux).
core-secret-store-failed = { $system ->
    [mac] { -brand-name } no pudo usar el llavero de esta Mac. Desbloquea el llavero y vuelve a intentarlo.
   *[other] { -brand-name } no pudo usar el almacén de secretos de este equipo. Desbloquéalo y vuelve a intentarlo.
}
# The name of this device in the switcher of the libraries.
core-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}

### A file that the app opens from the desktop, the reader, and the narration.

core-open-unreadable = { -brand-name } no puede abrir “{ $name }”. El archivo está dañado o no es un libro. Abre otra copia del libro.
core-open-gone = “{ $name }” ya no está ahí. Busca el archivo y vuelve a abrirlo.
core-open-no-access = { -brand-name } no tiene acceso a “{ $name }”. Vuelve a elegir el archivo para dar acceso a { -brand-name }.
core-open-cannot-read = { -brand-name } no puede leer “{ $name }”. Vuelve a copiar el archivo y abre la copia.
core-open-folder = “{ $name }” es una carpeta, no un archivo de libro. Elige un archivo de libro.
core-open-not-a-book = “{ $name }” no es un archivo de libro. Elige un archivo de libro.
core-open-too-large = No se puede abrir “{ $name }” porque es demasiado grande: el límite es { $size } GB.
core-reader-no-epub = { $title } no tiene archivo EPUB
core-narration-no-part = Esta parte de la narración no está en el libro. Escucha desde otro lugar.
# The narration of the book (EPUB media overlays) does not read.
core-narration-audio = El audio de este libro está dañado, así que no se reproduce.

### Merge and split of books.

core-omnibus-comic = “{ $title }” es un cómic. Los cómics no se combinan ni se dividen.
core-omnibus-no-epub = “{ $title }” no tiene EPUB.
core-omnibus-two-books = Para combinar se necesitan dos o más libros.
core-omnibus-check-entry = Marca una entrada para empezar un libro nuevo.

### The fonts of the reader.

core-font-unreadable = { -brand-name } no pudo leer este archivo. Vuelve a elegir el archivo del tipo de letra.
core-font-damaged = Este archivo de tipo de letra está dañado. Elige otro archivo de tipo de letra.
core-font-exists = { -brand-name } ya tiene un tipo de letra llamado “{ $family }”.
core-font-too-many = { -brand-name } no puede conservar más tipos de letra. Primero quita un tipo de letra.
core-font-not-kept = { -brand-name } no pudo conservar el tipo de letra. Vuelve a intentarlo.
core-font-not-removed = { -brand-name } no pudo quitar el tipo de letra. Vuelve a intentarlo.

### Smart shelves.

core-smart-shelf-exists = Ya hay un estante con este nombre.
core-smart-needs-name = Un estante inteligente necesita un nombre.
core-smart-name-too-long = El nombre del estante es demasiado largo. Usa un nombre más corto.
core-smart-rules-too-long = Estas reglas son demasiado largas. Quita algunas reglas.
core-smart-needs-rule = Un estante inteligente necesita al menos una regla y cada regla debe estar completa.
core-smart-gone = Este estante inteligente ya no existe. Crea un estante inteligente nuevo.
core-smart-too-many = Esta biblioteca tiene demasiados estantes inteligentes. Primero quita un estante inteligente.
core-smart-name-taken = Ya hay un estante inteligente con este nombre.

### Spines, My Words, the notebook, and the sync with reading services.

# The spine is the picture of the back of a book in the 3D library, not the spine (the
# reading order) of an EPUB file.
core-spine-none = El archivo del libro no tiene imagen del lomo.
core-spine-not-image = El lomo no es una imagen JPEG, PNG, GIF, TIFF, WebP ni BMP. Elige otra imagen.
core-word-none = No hay ninguna palabra para guardar.
core-notebook-search-too-long = La búsqueda es demasiado larga: puede tener como máximo { $max } caracteres.
# An error of the sync of a book with a reading service: "book 12: …". $book is the id
# number of the book in the library.
# A book that a sync with a reading service left out, in the summary of the sync. $reason is
# the message of the error of the service, for example core-service-failed.
core-service-book-error = { $title }: { $reason }

### The accents of the voices of Listen.

core-accent-american = Estadounidense
core-accent-brazilian = Brasileño
core-accent-british = Británico
core-accent-british-scottish = Británico · Escocés
core-accent-chinese = Chino
core-accent-czech = Checo
core-accent-dutch = Neerlandés
core-accent-finnish = Finlandés
core-accent-flemish = Flamenco
core-accent-french = Francés
core-accent-german = Alemán
core-accent-italian = Italiano
core-accent-polish = Polaco
core-accent-russian = Ruso
core-accent-spanish = Español

# Settings › Libraries › Command line. "Install…" did not
# make the link /usr/local/bin/readwyn-cli: macOS refused it, or the program ran into an error.
core-command-line-install-failed = { -brand-name } no pudo instalar readwyn-cli. Vuelve a intentarlo, o copia el comando y ejecútalo en Terminal.
# "Install…" of a copy of the app that is not an app bundle, for example a build for developers.
core-command-line-not-in-app = readwyn-cli forma parte de { -brand-name }.app. Instálalo desde la app.
# "Install…" in the Mac App Store build: the App Sandbox does not let the app ask for the password.
core-command-line-sandboxed = { -brand-name } no puede instalar readwyn-cli por su cuenta. Copia el comando y ejecútalo en Terminal.
