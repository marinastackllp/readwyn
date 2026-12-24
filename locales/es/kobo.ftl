kobo-still-adding-files = { $count ->
    [one] el { $maker } aún está agregando el libro { $files }; expúlsalo, deja que termine y vuelve a conectarlo
    [many] el { $maker } aún está agregando { $count } de libros ({ $files }); expúlsalo, deja que termine y vuelve a conectarlo
   *[other] el { $maker } aún está agregando { $count } libros ({ $files }); expúlsalo, deja que termine y vuelve a conectarlo
}
kobo-still-adding-highlights-files = { $count ->
    [one] el { $maker } aún está agregando el libro { $files }; los resaltados se escriben en la próxima sincronización
    [many] el { $maker } aún está agregando { $count } de libros ({ $files }); los resaltados se escriben en la próxima sincronización
   *[other] el { $maker } aún está agregando { $count } libros ({ $files }); los resaltados se escriben en la próxima sincronización
}
kobo-card-not-mounted = la tarjeta no está montada
kobo-book-not-on-device = el archivo del libro no está en el dispositivo
kobo-not-opened = el { $maker } aún no abrió el libro, así que sus capítulos no están en su base de datos
kobo-not-a-folder-open = { $path } no es una carpeta; { -brand-name } no abre esta base de datos del dispositivo
kobo-not-a-file-open = { $path } no es un archivo; { -brand-name } no abre esta base de datos del dispositivo
kobo-not-a-file-write = { $path } no es un archivo; { -brand-name } no escribe en este dispositivo
kobo-too-large-write = { $path } ocupa más de { $size } MB; { -brand-name } no escribe en este dispositivo
kobo-database-unreadable = { -brand-name } no puede leer la base de datos del dispositivo
kobo-database-unusable = la base de datos del dispositivo no tiene una tabla de libros que { -brand-name } pueda leer; { -brand-name } no la abre
kobo-linked-file-open = { $path } tiene otro nombre en el dispositivo; { -brand-name } no abre esta base de datos del dispositivo
kobo-damaged-write = la base de datos del dispositivo está dañada; { -brand-name } no escribe en este dispositivo
kobo-damaged-backup = la base de datos de esta copia de seguridad está dañada; { -brand-name } no la restaura en el { $maker }
kobo-layout-no-version = La base de datos de este { $maker } no tiene versión de base de datos, así que { -brand-name } no escribe nada en ella.
kobo-layout-too-old = El firmware de este { $maker } es anterior a 3.19 (versión de base de datos { $version }), así que { -brand-name } no escribe nada en su base de datos. Actualiza el { $maker }.
kobo-layout-too-new = { -brand-name } no conoce la base de datos de este { $maker } (versión de base de datos { $version }), así que no escribe nada en ella. Actualiza { -brand-name }.
kobo-layout-table = { -brand-name } no conoce la tabla { $table } de la base de datos de este { $maker } (versión de base de datos { $version }), así que no escribe nada en ella. Actualiza { -brand-name }.
kobo-lacks-time = Este { $maker } no guarda el tiempo de lectura: su base de datos viene del firmware 3.19, que no tenía esa columna.
kobo-lacks-time-old-firmware = El firmware de Kobo anterior a 4.0 no guarda el tiempo de lectura.
kobo-lacks-colours = El firmware de este { $maker } no guarda el color de los resaltados. Los resaltados llegan en amarillo, y un color establecido en { -brand-name } se conserva.
kobo-lacks-words = El firmware de Kobo anterior a 4.3 no tiene Mis palabras.
kobo-lacks-collections = La base de datos de este { $maker } no tiene colecciones.
kobo-system-collection = El { $maker } reserva la colección “{ $name }” para sí mismo, así que { -brand-name } no la escribe.
