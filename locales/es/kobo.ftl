## The messages of a Kobo: crates/ryn-kobo. The sheet of a sync shows them, or the note of
## a highlight that stays in Readwyn: "Middlemarch: highlights cannot go to the device: …".

# The Kobo has book files that it has not added to its database yet. $files names the first
# files (device paths, "Books/Dune.epub, Books/Emma.kepub.epub"), and ends with "…" if there
# are more. $count is the number of all such files.
kobo-still-adding-files = { $count ->
    [one] el Kobo aún está agregando el libro { $files }; expúlsalo, deja que termine y vuelve a conectarlo
    [many] el Kobo aún está agregando { $count } de libros ({ $files }); expúlsalo, deja que termine y vuelve a conectarlo
   *[other] el Kobo aún está agregando { $count } libros ({ $files }); expúlsalo, deja que termine y vuelve a conectarlo
}
kobo-still-adding-highlights-files = { $count ->
    [one] el Kobo aún está agregando el libro { $files }; los resaltados se escriben en la próxima sincronización
    [many] el Kobo aún está agregando { $count } de libros ({ $files }); los resaltados se escriben en la próxima sincronización
   *[other] el Kobo aún está agregando { $count } libros ({ $files }); los resaltados se escriben en la próxima sincronización
}
kobo-card-not-mounted = la tarjeta no está montada
kobo-book-not-on-device = el archivo del libro no está en el dispositivo
kobo-not-opened = el Kobo aún no abrió el libro, así que sus capítulos no están en su base de datos
# A file of the device that Readwyn refuses: "/Volumes/KOBOeReader/.kobo is not a folder; …".
kobo-not-a-folder-open = { $path } no es una carpeta; { -brand-name } no abre esta base de datos del dispositivo
kobo-not-a-file-open = { $path } no es un archivo; { -brand-name } no abre esta base de datos del dispositivo
kobo-not-a-file-write = { $path } no es un archivo; { -brand-name } no escribe en este dispositivo
kobo-too-large-write = { $path } ocupa más de { $size } MB; { -brand-name } no escribe en este dispositivo
# The device database does not read: it is damaged, it is not SQLite, or a read ran past
# its time limit.
kobo-database-unreadable = { -brand-name } no puede leer la base de datos del dispositivo
# The table of the books of the device database is a view, computes its values, or lacks
# columns.
kobo-database-unusable = la base de datos del dispositivo no tiene una tabla de libros que { -brand-name } pueda leer; { -brand-name } no la abre
kobo-linked-file-open = { $path } tiene otro nombre en el dispositivo; { -brand-name } no abre esta base de datos del dispositivo
# The check of the pages of the device database fails before a write.
kobo-damaged-write = la base de datos del dispositivo está dañada; { -brand-name } no escribe en este dispositivo
# The restore of a Kobo backup (`readwyn-cli device restore`) whose database is damaged or
# is not the database of a Kobo.
kobo-damaged-backup = la base de datos de esta copia de seguridad está dañada; { -brand-name } no la restaura en el Kobo
# The check of the layout of the device database before a write (docs/devices/kobo.md, "Supported
# database versions"). The error of the write and the list "Not available on this Kobo" of
# the Sync screen show them. $version is the number of DbVersion; $table a table name.
kobo-layout-no-version = La base de datos de este Kobo no tiene versión de base de datos, así que { -brand-name } no escribe nada en ella.
kobo-layout-too-old = El firmware de este Kobo es anterior a 3.19 (versión de base de datos { $version }), así que { -brand-name } no escribe nada en su base de datos. Actualiza el Kobo.
kobo-layout-too-new = { -brand-name } no conoce la base de datos de este Kobo (versión de base de datos { $version }), así que no escribe nada en ella. Actualiza { -brand-name }.
kobo-layout-table = { -brand-name } no conoce la tabla { $table } de la base de datos de este Kobo (versión de base de datos { $version }), así que no escribe nada en ella. Actualiza { -brand-name }.
# The parts that an older Kobo firmware lacks, in the list "Not available on this Kobo".
kobo-lacks-time = Este Kobo no guarda el tiempo de lectura: su base de datos viene del firmware 3.19, que no tenía esa columna.
kobo-lacks-colours = El firmware de este Kobo no guarda el color de los resaltados. Los resaltados llegan en amarillo, y un color establecido en { -brand-name } se conserva.
kobo-lacks-words = El firmware de Kobo anterior a 4.3 no tiene Mis palabras.
kobo-lacks-collections = La base de datos de este Kobo no tiene colecciones.
# A library shelf whose name the Kobo keeps for a collection of its own.
kobo-system-collection = El Kobo reserva la colección “{ $name }” para sí mismo, así que { -brand-name } no la escribe.
