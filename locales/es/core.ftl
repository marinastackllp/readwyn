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

core-icon-helper-not-made = No se pudo configurar el icono de este color de énfasis. Vuelve a intentarlo.
core-icon-no-program = Falta una parte de { -brand-name }, así que no se puede configurar el icono de este color de énfasis. Vuelve a instalar { -brand-name }.
core-icon-stopped = la detuviste
core-icon-of-the-app = { $accent } no tiene icono para descargar: es el icono de la app.

core-dictionary-not-found = { $system ->
    [mac] No hay ningún diccionario “{ $name }” en esta Mac. Elige otro diccionario.
   *[other] No hay ningún diccionario “{ $name }” en este equipo. Elige otro diccionario.
}
core-dictionary-no-download = { $system ->
    [mac] { $name } está en esta Mac y no necesita descarga.
   *[other] { $name } está en este equipo y no necesita descarga.
}
core-dictionary-not-removed = No se quitó { $name }. Vuelve a intentarlo.

core-materials-no-tier = No existe la categoría “{ $id }”.
core-materials-not-removed = No se quitaron los materiales. Vuelve a intentarlo.
core-script-font-not-removed = No se quitó el tipo de letra. Vuelve a intentarlo.

core-voice-not-found = No existe la voz “{ $voice }”. Elige otra voz.
core-voice-language-needed = Se necesita un idioma.
core-voice-other-language = { $voice } no habla este idioma.
core-voices-not-removed = No se quitaron las voces. Vuelve a intentarlo.
core-voice-did-not-load = No se pudo cargar la voz. Elige otra voz.
core-voice-no-sample = { $voice } aún no tiene muestra.
core-voice-none-for-book = No hay en este equipo ninguna voz en el idioma del libro.
core-audiobook-cannot-start = No se pudo iniciar Crear audiolibro. Sal de otras apps y vuelve a intentarlo.
core-audiobook-not-removed = No se quitó el audiolibro. Vuelve a intentarlo.

core-not-a-book-file = no es un archivo EPUB, MOBI, PDF, OEB ni de cómic
core-file-does-not-read = el archivo está dañado o no es un libro completo
core-file-protected = el archivo tiene protección contra copia, y { -brand-name } no lo abre
core-file-needs-password = el archivo necesita una contraseña, y { -brand-name } no lo abre
core-file-changed-while-added = el archivo cambió mientras se agregaba; vuelve a agregarlo
core-reader-failed = no se puede leer el archivo: falló la lectura de este archivo
core-format-already = El libro ya tiene un archivo { $format }.
core-no-book-file = { $title } no tiene archivo de libro
core-no-text-to-count = El libro no tiene texto que contar. Su número de palabras y su número de páginas quedan como estaban.
core-book-gone = El libro ya no está en la biblioteca. Elige otro libro.
core-highlight-gone = El resaltado ya no está en el libro. Elige otro resaltado.
core-page-too-large = La página es demasiado grande para mostrarla: { $width } x { $height } píxeles. Pasa la página para seguir leyendo.
core-page-damaged = La página está dañada o no es una imagen. Pasa la página para seguir leyendo.
core-page-too-complex = La página es demasiado compleja para mostrarla. Pasa la página para seguir leyendo.
core-page-names-files = La página usa archivos de fuera del cómic, así que no se muestra. Pasa la página para seguir leyendo.
core-book-needs-title = Un libro necesita un título.
core-cover-not-image = La portada no es una imagen JPEG, PNG ni GIF. Elige otra imagen.
core-cover-no-font = { -brand-name } no encontró ningún tipo de letra para el texto de la portada. Elige otra imagen.
core-file-has-no-cover = El archivo del libro no tiene portada.
core-bookmark-too-long = El texto del marcador es demasiado largo. Usa un texto más corto.

core-covers-select-books = Selecciona los libros para los que quieres buscar portadas.
core-covers-wait = Espera hasta que se encuentren las portadas.
core-no-metadata-source = No hay ninguna fuente de metadatos.
core-details-wait = Espera hasta que se encuentren los detalles.

core-no-access = macOS no dio a { -brand-name } acceso a { $folder }. Vuelve a elegir la carpeta.
core-command-line-no-access = { -brand-name } no tiene acceso a { $folder }. Permite el acceso a la carpeta en Ajustes › Bibliotecas › Línea de comandos y vuelve a intentarlo.

core-device-id-unreadable = { -brand-name } no puede leer el identificador de este lector electrónico en el archivo .readwyn/device-id. Puede que lo haya escrito una versión más reciente de { -brand-name }, o el archivo está dañado. { -brand-name } conserva el archivo y no escribe en el lector electrónico. Actualiza { -brand-name }, o elimina el archivo para que el lector electrónico sea un dispositivo nuevo.
core-sync-state-unread = Sin leer
core-sync-state-reading = Leyendo
core-sync-state-finished = Terminado
core-sync-minutes = { $minutes } min
core-sync-hours = { $hours } h
core-sync-hours-minutes = { $hours } h { $minutes } min
core-sync-time-and-seconds = { $time } { $seconds } s
core-sync-progress-read-on = { $progress } · leído el { $date }
core-sync-kobo-product = Kobo (producto { $product })
core-sync-no-place = No tiene posición en la copia del dispositivo ({ $reason }).
core-sync-progress-stays = El progreso se queda en { -brand-name }. { $reason }
core-sync-no-epub = el libro no tiene EPUB en la biblioteca
core-sync-highlight-in-another-copy = el resaltado está en otra copia del dispositivo
core-sync-no-highlights-kindle = los resaltados no se envían a un Kindle
core-sync-out-of-date = Esta vista previa no está actualizada. Vuelve a abrir la sincronización.
core-sync-other-device = Ahora hay otro dispositivo conectado. Vuelve a abrir la sincronización.
core-sync-kobo-adding-files = { $count ->
    [one] El { $maker } aún está agregando el libro { $files }. Expúlsalo, deja que termine y vuelve a conectarlo.
    [many] El { $maker } aún está agregando { $count } de libros ({ $files }). Expúlsalo, deja que termine y vuelve a conectarlo.
   *[other] El { $maker } aún está agregando { $count } libros ({ $files }). Expúlsalo, deja que termine y vuelve a conectarlo.
}
core-sync-send-first = No está en el dispositivo. Envíalo primero desde la ficha del libro.
core-sync-not-in-library = No está en esta biblioteca.
core-sync-words-left-out = No se pueden leer las palabras de Mis palabras del dispositivo, así que esta sincronización las excluye. El resto de la sincronización continúa.
core-sync-highlights-left-out = No se pueden leer los resaltados del dispositivo, así que esta sincronización los excluye. El resto de la sincronización continúa.
core-sync-ratings-left-out = No se pueden leer las valoraciones del dispositivo, así que esta sincronización las excluye. El resto de la sincronización continúa.
core-sync-collections-left-out = No se pueden leer las colecciones del dispositivo, así que esta sincronización las excluye. El resto de la sincronización continúa.
core-sync-highlights-of-another-book = Algunos resaltados del dispositivo pueden ser de este libro o de otro, así que esta sincronización los excluye. El resto de la sincronización continúa.
core-sync-highlights-not-written = No se pueden cambiar de forma segura los resaltados del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-ratings-not-written = No se pueden cambiar de forma segura las valoraciones del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-reading-not-written = No se puede cambiar de forma segura el progreso de lectura del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-collections-not-written = No se pueden cambiar de forma segura las colecciones del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-words-not-written = No se pueden cambiar de forma segura las palabras de Mis palabras del dispositivo, así que esta sincronización excluye sus cambios. El resto de la sincronización continúa.
core-sync-highlight-too-long = Un resaltado o una nota del dispositivo es demasiado largo para sincronizarlo, así que esta sincronización lo excluye. El resto de la sincronización continúa.
core-device-not-ejected = No se pudo expulsar el dispositivo. Espera un momento y vuelve a intentarlo.
core-device-in-use = No se pudo expulsar el dispositivo: otro programa lo está usando. Cierra ese programa y vuelve a intentarlo.
core-device-eject-timed-out = No se pudo expulsar el dispositivo a tiempo. Vuelve a intentarlo.
core-device-unknown = Ninguna biblioteca conoce este dispositivo.
core-device-not-renamed = No se cambió el nombre del lector electrónico, porque la biblioteca “{ $library }” no puede guardar el cambio. { $reason }
core-device-not-forgotten = No se olvidó el lector electrónico, porque la biblioteca “{ $library }” no puede guardar el cambio. { $reason }
core-device-name = Dispositivo
core-device-book-not-there = Este libro no está en el dispositivo. Vuelve a sincronizar para ver los libros del dispositivo.
core-device-not-connected = El dispositivo no está conectado. Conéctalo y vuelve a intentarlo.
core-backup-not-found = No hay ninguna copia de seguridad con este nombre. Elige otra copia de seguridad.
core-backup-other-kind = Esta copia de seguridad es de otro tipo de lector electrónico. Elige una copia de seguridad de este lector electrónico.
core-backup-other-device = Esta copia de seguridad es de otro lector electrónico. Elige una copia de seguridad de este lector electrónico.
core-kindle-converter-failed = el conversor falló con este libro
core-kindle-no-comics = un Kindle no lee cómics
core-book-no-epub = el libro no tiene archivo EPUB
core-kindle-link-out = la carpeta del libro en el dispositivo es un enlace que sale del dispositivo
core-tolino-no-comics = un Tolino no lee cómics
core-tolino-no-file = un Tolino lee EPUB, PDF y TXT, y el libro no tiene ningún archivo EPUB ni PDF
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
core-sync-tolino-no-book = { $count ->
    [one] 1 resaltado de notes.txt es de un libro que { -brand-name } no encuentra en el Tolino, así que esta sincronización lo omite.
    [many] { $count } de resaltados de notes.txt son de libros que { -brand-name } no encuentra en el Tolino, así que esta sincronización los omite.
   *[other] { $count } resaltados de notes.txt son de libros que { -brand-name } no encuentra en el Tolino, así que esta sincronización los omite.
}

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

core-word-not-in-library = Su libro, “{ $title }”, no está en esta biblioteca.
core-word-book-not-on-device = Su libro no está en el dispositivo.
core-word-book-no-readable-file = Su libro, “{ $title }”, no tiene en el dispositivo ningún archivo que { -brand-name } pueda leer.
core-word-other-library = Su libro está en otra biblioteca.
core-word-title-not-on-device = Su libro, “{ $title }”, no está en el dispositivo.
core-word-no-book = No tiene libro en { -brand-name }.

core-health-missing = Falta: { $fields }
core-health-small-cover = La portada mide { $height } píxeles de alto
core-health-isbn = { $why ->
    [digit] El ISBN { $isbn } tiene un dígito de control incorrecto
    [number] Ningún libro tiene el ISBN { $isbn }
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
core-health-more-problems = { $more ->
    [one] { $first } Y 1 problema más.
    [many] { $first } Y { $more } de problemas más.
   *[other] { $first } Y { $more } problemas más.
}
core-health-drm = El EPUB tiene un archivo cifrado que no es un tipo de letra
core-selection-nothing-missing = Los libros seleccionados tienen todos los detalles que tiene en cuenta Limpieza.
core-health-series-gap-one = { $series }: falta el libro { $number }
core-health-series-gap = { $series }: faltan los libros { $first }–{ $last }
core-health-series-same = Libro { $number } de { $series }, igual que “{ $title }”
core-health-series-order = El libro { $number } se publicó en { $year }, antes que el libro { $before } ({ $before_year })
core-health-spelling = “{ $name }”, también escrito “{ $main }”
core-health-epub-not-open = No se puede abrir el EPUB: el archivo está dañado.
core-blob-not-a-file = El archivo del libro es un enlace, una canalización o un dispositivo, no un archivo. { -brand-name } no lo lee. Vuelve a agregar el libro desde su archivo.
core-health-same-isbn = ISBN { $isbn }
core-health-same-edition = Edición { $id } de Open Library
core-health-same-text = El texto de los libros coincide
core-health-same-volume = Misma serie, número y volumen
core-health-same-work = Obra { $id } de Open Library
core-health-same-title = Mismo título y autor
core-health-same-file = Mismo archivo
core-health-merge-progress-changed = El progreso de una copia cambió desde la vista previa. Vuelve a abrir “Combinar copias…”.
core-health-merge-comic-and-text = Un cómic y un libro con texto no se pueden combinar: cada uno sigue siendo un libro aparte. Combina solo cómics o solo libros con texto.
core-health-series-book = { $series }, libro { $number }
core-health-changed-since-preview = “{ $title }” cambió desde la vista previa. Vuelve a abrir la comprobación.
core-health-title-needed = un libro necesita un título

core-first-library = Mi biblioteca
core-library-exists = Ya existe una biblioteca llamada “{ $name }”.
core-library-newer = Una versión más reciente de { -brand-name } creó esta biblioteca. Actualiza { -brand-name } para abrirla.
core-library-damaged = Esta biblioteca está dañada y { -brand-name } no puede leerla. Restaura su carpeta desde una copia de seguridad o abre otra biblioteca.
core-library-unread = { -brand-name } no puede leer la biblioteca “{ $name }” de su lista de bibliotecas. Puede que una versión más reciente de { -brand-name } haya escrito la entrada, o que la lista esté dañada. { -brand-name } deja la entrada como está y abre las demás bibliotecas.
core-library-unread-nameless = { -brand-name } no puede leer una biblioteca de su lista de bibliotecas. Puede que una versión más reciente de { -brand-name } haya escrito la entrada, o que la lista esté dañada. { -brand-name } deja la entrada como está y abre las demás bibliotecas.
core-file-unreadable = { -brand-name } no puede leer { $what ->
    [server] los ajustes del servidor de { -brand-name }
    [access] la lista de las carpetas que readwyn-cli puede usar
    [tasks] la lista de las tareas que { -brand-name } continúa
    [connection] el archivo de la conexión con el otro dispositivo
    [devices] la lista de los dispositivos vinculados
    [apps] la lista de las apps de lectura
   *[other] un archivo de sus ajustes
}. Puede que una versión más reciente de { -brand-name } haya escrito este archivo, o que el archivo esté dañado. { -brand-name } deja el archivo como está.
core-reset-file-reads = { -brand-name } ya puede leer { $what ->
    [server] los ajustes del servidor de { -brand-name }
    [access] la lista de las carpetas que readwyn-cli puede usar
    [tasks] la lista de las tareas que { -brand-name } continúa
    [connection] el archivo de la conexión con el otro dispositivo
    [devices] la lista de los dispositivos vinculados
    [apps] la lista de las apps de lectura
   *[other] este archivo
}, así que no hay nada que restablecer.
core-library-last = No se puede eliminar la única biblioteca. Primero crea otra biblioteca.
core-library-folder-stays = La biblioteca se eliminó, pero su carpeta se conserva: { $folder }. Elimina la carpeta manualmente.
core-jobs-busy = La biblioteca está ejecutando una importación, una liberación de espacio o una búsqueda de portadas o detalles. Espera hasta que termine.
core-job-stopped-unexpectedly = { -brand-name } encontró un problema inesperado. Vuelve a intentarlo.
core-job-no-converted-epub = libro { $book }: el original se queda sin EPUB 3 convertido: { $reason }
core-job-more-warnings = { $count ->
    [one] No se muestra 1 advertencia más
    [many] No se muestran { $count } de advertencias más
   *[other] No se muestran { $count } advertencias más
}
core-calibre-choose-folder = Elige la carpeta de la biblioteca de calibre.
core-calibre-not-a-library = { $folder } no es una biblioteca de calibre: no tiene el archivo metadata.db. Elige la carpeta de tu biblioteca de calibre.
core-calibre-not-read = No se puede leer { $folder }: su archivo metadata.db está dañado o no es una base de datos de calibre. Abre la biblioteca en calibre para comprobarla o elige otra carpeta.
core-calibre-too-large = No se puede importar { $folder }: su archivo metadata.db contiene más datos de los que { -brand-name } puede leer. Abre la biblioteca en calibre para comprobarla o elige otra carpeta.
core-calibre-library-name = Biblioteca de calibre
core-import-stopped = La importación se detuvo antes de terminar. Vuelve a iniciarla.
core-call-not-run = Las bibliotecas estuvieron ocupadas un momento. Vuelve a intentarlo.
core-libraries-moving = Las bibliotecas se están moviendo hacia o desde el servidor de { -brand-name }. Vuelve a intentarlo en un momento.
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
core-source-busy = { $source } no puede atender más solicitudes ahora. Vuelve a intentarlo en unos minutos.
core-source-unreachable = { -brand-name } no pudo contactar con { $source }. Comprueba la conexión a internet.
core-source-failed = { $source } no pudo responder ahora. Vuelve a intentarlo más tarde.
core-source-unreadable = { $source } dio una respuesta que { -brand-name } no pudo leer. Vuelve a intentarlo más tarde.
core-source-cover-unreadable = La portada de { $source } no es una imagen que { -brand-name } pueda usar. Elige una portada de otra fuente.
core-source-not-found = { $source } no conoce este libro. Comprueba el título y el autor, o prueba otra fuente.
core-connect-account-first = Primero conecta tu cuenta de { $service }.
core-service-unreachable = { -brand-name } no pudo contactar con { $service }. Comprueba la conexión a internet.
core-service-busy = { $service } no puede atender más solicitudes ahora. Vuelve a intentarlo en unos minutos.
core-service-failed = { $service } no pudo responder ahora. Vuelve a intentarlo más tarde.
core-service-unreadable = { $service } dio una respuesta que { -brand-name } no pudo leer. Vuelve a intentarlo más tarde.
core-service-another-book = Otro libro de esta biblioteca ya se sincroniza con este libro en { $service }.
core-service-access-refused = { $service } rechazó el acceso. Vuelve a conectar tu cuenta de { $service }.
core-service-needs-key = Primero agrega una clave de desarrollador para { $service } en Ajustes › Servicios de lectura.
core-service-key-blank = Escribe la clave y el secreto.
core-service-key-too-long = Esta clave o este secreto es demasiado largo para { $service }. Comprueba ambos y vuelve a guardar.
core-service-key-refused = { $service } no aceptó esta clave y este secreto. Comprueba los dos y vuelve a guardar.
core-goodreads-export-no-column = Este archivo no es una exportación de la biblioteca de Goodreads: no tiene la columna “{ $column }”. Elige el archivo que genera Export Library.
core-goodreads-export-not-csv = Este archivo no es una exportación de la biblioteca de Goodreads: no es un archivo CSV. Elige el archivo que genera Export Library.
core-goodreads-export-too-large = Este archivo es demasiado grande para una importación: { -brand-name } lee hasta { $size } MB y 100.000 libros. No se importó nada. Divide el archivo e importa cada parte.
core-service-progress-not-reading = En la última sincronización, este libro no estaba en el estante “currently-reading” de { $service }. Primero sincroniza su estado con { $service }.
core-secret-store-failed = { $system ->
    [mac] { -brand-name } no pudo usar el llavero de esta Mac. Desbloquea el llavero o permite el acceso y vuelve a intentarlo.
   *[other] { -brand-name } no pudo usar el almacén de secretos de este equipo. Desbloquéalo y vuelve a intentarlo.
}
core-secret-refused = macOS no permitió que { -brand-name } leyera una clave o un inicio de sesión del llavero. Permite el acceso y vuelve a intentarlo.
core-secret-not-decrypted = { -brand-name } no pudo descifrar una clave o un inicio de sesión que guardó en este equipo. { -brand-name } deja los datos guardados como están.
core-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}

core-open-unreadable = { -brand-name } no puede abrir “{ $name }”. El archivo está dañado o no es un libro. Abre otra copia del libro.
core-open-protected = { -brand-name } no puede abrir “{ $name }”. El archivo tiene protección contra copia. Ábrelo en una app compatible con esa protección, por ejemplo, la app de la tienda que lo vendió.
core-open-needs-password = { -brand-name } no puede abrir “{ $name }”. El archivo necesita una contraseña. Ábrelo en una app que pida la contraseña, por ejemplo, un visor de PDF.
core-open-gone = “{ $name }” ya no está ahí. Busca el archivo y vuelve a abrirlo.
core-open-no-access = { -brand-name } no tiene acceso a “{ $name }”. Vuelve a elegir el archivo para dar acceso a { -brand-name }.
core-open-cannot-read = { -brand-name } no puede leer “{ $name }”. Vuelve a copiar el archivo y abre la copia.
core-open-folder = “{ $name }” es una carpeta, no un archivo de libro. Elige un archivo de libro.
core-open-not-a-book = “{ $name }” no es un archivo de libro. Elige un archivo de libro.
core-open-too-large = No se puede abrir “{ $name }” porque es demasiado grande: el límite es { $size } GB.
core-reader-no-epub = { $title } no tiene archivo EPUB
core-narration-no-part = Esta parte de la narración no está en el libro. Escucha desde otro lugar.
core-narration-audio = El audio de este libro está dañado, así que no se reproduce.

core-omnibus-comic = “{ $title }” es un cómic. Los cómics no se combinan ni se dividen.
core-omnibus-no-epub = “{ $title }” no tiene EPUB.
core-omnibus-two-books = Para combinar se necesitan dos o más libros.
core-omnibus-check-entry = Marca una entrada para empezar un libro nuevo.

core-font-unreadable = { -brand-name } no pudo leer este archivo. Vuelve a elegir el archivo del tipo de letra.
core-font-damaged = Este archivo de tipo de letra está dañado. Elige otro archivo de tipo de letra.
core-font-exists = { -brand-name } ya tiene un tipo de letra llamado “{ $family }”.
core-font-too-many = { -brand-name } no puede conservar más tipos de letra. Primero quita un tipo de letra.
core-font-not-kept = { -brand-name } no pudo conservar el tipo de letra. Vuelve a intentarlo.
core-font-not-removed = { -brand-name } no pudo quitar el tipo de letra. Vuelve a intentarlo.

core-smart-shelf-exists = Ya hay un estante con este nombre.
core-smart-needs-name = Un estante inteligente necesita un nombre.
core-smart-name-too-long = El nombre del estante es demasiado largo. Usa un nombre más corto.
core-smart-rules-too-long = Estas reglas son demasiado largas. Quita algunas reglas.
core-smart-needs-rule = Un estante inteligente necesita al menos una regla y cada regla debe estar completa.
core-smart-gone = Este estante inteligente ya no existe. Crea un estante inteligente nuevo.
core-smart-too-many = Esta biblioteca tiene demasiados estantes inteligentes. Primero quita un estante inteligente.
core-smart-name-taken = Ya hay un estante inteligente con este nombre.

core-spine-none = El archivo del libro no tiene imagen del lomo.
core-spine-not-image = El lomo no es una imagen JPEG, PNG, GIF, TIFF, WebP ni BMP. Elige otra imagen.
core-word-none = No hay ninguna palabra para guardar.
core-notebook-search-too-long = La búsqueda es demasiado larga: puede tener como máximo { $max } caracteres.
core-service-book-error = { $title }: { $reason }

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

core-command-line-install-failed = { -brand-name } no pudo instalar readwyn-cli. Vuelve a intentarlo, o copia el comando y ejecútalo en Terminal.
core-command-line-not-in-app = readwyn-cli forma parte de { -brand-name }.app. Instálalo desde la app.
core-command-line-sandboxed = { -brand-name } no puede instalar readwyn-cli por su cuenta. Copia el comando y ejecútalo en Terminal.
