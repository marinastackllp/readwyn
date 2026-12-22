## Settings: crates/ryn-ui/src/settings/, and the boards Settings*.dc.html of
## design/quire/.

### Settings › Accessibility: crates/ryn-ui/src/settings/accessibility.rs, and the boards
### SettingsAccessibility.dc.html and SettingsLarger*.dc.html.

# The names of the groups at the left of the tab.
settings-accessibility-text = Texto
settings-accessibility-seeing = Visión
settings-accessibility-motion = Movimiento
settings-accessibility-sound = Sonido
settings-larger-text = Texto más grande
# The explanation of Larger text. macOS names the View menu. The other systems have no
# menu bar of the app: they name the keys of one size larger and one size smaller,
# "Ctrl+Alt+=" and "Ctrl+Alt+−".
settings-larger-text-explanation = { $system ->
    [mac] Texto más grande en la app y en los libros. También en el menú Visualización.
   *[other] Texto más grande en la app y en los libros. { $larger } y { $smaller } también lo cambian.
}
# The first choice of Larger text: the normal size.
settings-larger-text-off = Desactivado
# A size of Larger text: "150 %". The space before "%" does not break.
settings-larger-text-size = { $percent } %
# The description of a size of Larger text for a screen reader: its place in the choice,
# "1 of 5". Orca says the place of a radio button only for Where Am I.
settings-larger-text-place-spoken = { $index } de { $count }
settings-easy-books = Libros fáciles de leer
settings-easy-books-explanation = Los libros se abren en el estilo de lectura Legible: un tipo de letra claro con más espacio. Otro tipo de letra, otro espaciado u otro margen lo desactiva.
settings-stronger-contrast = Contraste más intenso
settings-stronger-contrast-explanation = Bordes y líneas más marcados, y la página Alto contraste en el lector.
settings-shapes = Formas, no solo colores
settings-shapes-explanation = El estado de lectura y los errores muestran una forma o una palabra.
settings-less-motion = Menos movimiento
settings-less-motion-explanation = Sin doblez de página ni deslizamientos. La biblioteca 3D usa un fundido en lugar de un recorrido.
settings-sound-cues = Señales sonoras en la biblioteca 3D
# The note under the switch. "a run" is a row of bookcases in a room of the 3D
# library, not running. "a shelf" is a shelf of a bookcase.
settings-sound-cues-explanation = Escucha el borde de un anaquel, el final de una hilera y una puerta, desde donde están.
# The note under a choice that starts at a setting of the system.
settings-contrast-system = { $system ->
    [mac] Al principio, sigue el ajuste “Aumentar contraste” de esta Mac.
    [windows] Al principio, sigue el ajuste “Temas de contraste” de este equipo.
   *[other] Al principio, sigue el ajuste “Alto contraste” de este equipo.
}
settings-motion-system = { $system ->
    [mac] Al principio, sigue el ajuste “Reducir movimiento” de esta Mac.
    [windows] Al principio, sigue el ajuste “Efectos de animación” de este equipo.
   *[other] Al principio, sigue el ajuste de las animaciones del escritorio.
}
# macOS only: the other systems have no such setting.
settings-shapes-system = Al principio, sigue el ajuste “Diferenciar sin color” de esta Mac.
# The line at the foot of the tab.
settings-accessibility-foot = Los cambios se aplican al instante.

### Settings › Reading › Listen: crates/ryn-ui/src/settings/speak.rs, and the boards SettingsSpeak*.dc.html.

# The kinds of voice (crates/ryn-api/src/listen.rs).
settings-voice-natural = Natural
settings-voice-standard = Estándar

### The window and its tabs: crates/ryn-ui/src/settings/mod.rs.

settings-mod-name = Nombre
settings-mod-save = Guardar
settings-mod-cancel = Cancelar
settings-mod-settings = Ajustes
# The description of a button that opens a menu of choices (Font, Animation, the access
# of a device), for a screen reader.
settings-menu-button = Abre un menú de opciones.
# What a screen reader says once, at the first change in the Settings window: Settings has
# no Save button.
settings-mod-changes-apply-spoken = Guardado. Un cambio en Ajustes se aplica al instante.

### Settings › General, the appearance (Settings.dc.html): crates/ryn-ui/src/settings/appearance.rs.

settings-appearance-theme = Tema
# The description of the choice of the theme, for a screen reader: the pictures of the
# themes show it on the screen.
# The page colour of a book is in the panel Text of the top bar of an open book.
settings-appearance-theme-spoken = Los colores de las ventanas. Un libro también los usa, salvo que lo abras y elijas otro color de la página en Texto.
settings-appearance-accent-colour = Color de énfasis
settings-appearance-show-progress-under-covers = Mostrar el progreso bajo las portadas
settings-appearance-bar-under-each-book-you = Una barra bajo cada libro que estás leyendo.
settings-appearance-show-counts-sidebar = Mostrar los recuentos en la barra lateral
settings-appearance-show-covers-larger = Mostrar portadas más grandes
settings-appearance-fewer-books-row-more-each = Menos libros por fila, más de cada portada.
settings-appearance-library = Biblioteca
settings-appearance-changes-apply-right-away = Los cambios se aplican al instante.
settings-appearance-about-app = Acerca de { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the window "Keyboard shortcuts".
settings-appearance-shortcuts = Atajos de teclado
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it opens
# the user manual on readwyn.com in the browser, as Help › Readwyn Help does on macOS.
settings-appearance-help = Ayuda de { -brand-name }
# The button beside "About Readwyn" on Linux and Windows (LinuxSettings.dc.html): it shows
# the slides of the introduction again, as Help › Readwyn Introduction does on macOS. The
# same words as the name of the slides (intro-dialog of intro.ftl).
settings-appearance-introduction = Introducción a { -brand-name }
# After the name of a library in the list and the separator dot that the code draws after
# the name ("Home library · open now"): this library is the one that is open now.
settings-libraries-now-open = abierta ahora

### Settings › Libraries (SettingsLibraries.dc.html): crates/ryn-ui/src/settings/libraries.rs.

# After the name of a library in the list: this library is the one that is open now.
# The first action of the row of each library that is not open now: the library window
# shows that library and comes to the front.
settings-libraries-open = Abrir
settings-libraries-rename = Cambiar nombre…
settings-libraries-stop = Detener
settings-libraries-compact = Liberar espacio
# The button of a library that asks to delete it (SettingsLibrariesDelete.dc.html).
settings-libraries-delete = Eliminar…
# The tooltip of the button of a library. It shows the folder of the library in the file
# manager of the system, as `book-show-in-finder`.
settings-libraries-show-in-finder = { $system ->
    [mac] Mostrar en Finder
    [windows] Mostrar en el Explorador de archivos
   *[other] Mostrar en la carpeta
}
settings-libraries-create = Crear
# The name of the field of a new library for a screen reader, and its hint: Create stays
# unavailable while the field is empty, so Tab does not reach it.
settings-libraries-new-name-spoken = Nombre de la nueva biblioteca
settings-libraries-new-name-hint-spoken = Escribe el nombre y luego presiona Retorno para crear la biblioteca.
settings-libraries-cancel = Cancelar
settings-libraries-create-library = Crear biblioteca…
settings-libraries-import-from-calibre = Importar de calibre…
settings-libraries-libraries = Bibliotecas
settings-libraries-storage = Almacenamiento
settings-libraries-app-keeps-every-change-log = { -brand-name } guarda cada cambio en un registro, para que los otros dispositivos se puedan poner al día. Un libro quitado se queda en el registro, con sus archivos, hasta que liberes el espacio de su biblioteca.
settings-libraries-compact-deletes-removed-books = Haz clic en Liberar espacio en la fila de una biblioteca de arriba. Elimina definitivamente los libros quitados. Los demás libros, los resaltados y las notas se conservan.

### Settings › Reading services (SettingsReadingServices.dc.html):
### crates/ryn-ui/src/settings/reading_services.rs. The ids keep the prefix of Libraries, the
### tab that held the reading services before.

# The label of the group of the reading services, for example Goodreads.
settings-libraries-reading-services = Servicios de lectura
# The note under the list of the reading services (SettingsReadingServices.dc.html).
settings-libraries-services-sync-screen = La sincronización con un servicio de lectura se hace desde la pantalla Sincronización, en Servicios de lectura.
# The group "Command line" of Settings › Libraries on a Mac (SettingsLibrariesCommandLine.dc.html,
# SettingsLibrariesCommandLineStore.dc.html). readwyn-cli is the name of the program: it stays as it is.
settings-libraries-command-line = Línea de comandos
settings-command-line-intro = Usa tus bibliotecas desde Terminal, o deja que un agente de IA las use, con readwyn-cli.
# The button that makes the link of the program with the password dialog of macOS.
settings-command-line-install = Instalar…
# The spoken name of the button "Install…".
settings-command-line-install-spoken = Instalar readwyn-cli…
# The button while the password dialog of macOS is open.
settings-command-line-installing = Instalando…
# The note under "Install…". $folder is the folder of the link, /usr/local/bin.
settings-command-line-install-note = Instalar coloca readwyn-cli en { $folder } para que Terminal lo encuentre por su nombre. macOS te pide la contraseña.
# The note under "Install…" when another file is at the link. $link is /usr/local/bin/readwyn-cli.
settings-command-line-replace-note = { $link } es otro programa. Instalar lo reemplaza.
# The line of the group when the link leads to this app.
settings-command-line-installed = Instalado. Escribe readwyn-cli help en Terminal para ver los comandos.
# The App Store build: the button that copies the command for Terminal, and its label after the copy.
settings-command-line-copy = Copiar comando
settings-command-line-copied = Copiado
settings-command-line-copy-note = Ejecuta este comando en Terminal para que Terminal encuentre readwyn-cli por su nombre.
# The App Sandbox: the folders that readwyn-cli can use, the second part of the group
# (SettingsLibrariesCommandLineFolders.dc.html).
settings-command-line-folders-intro = readwyn-cli lee los libros de tu carpeta Descargas. Agrega una carpeta para que pueda leer y escribir los archivos que contiene.
# The button that opens the folder dialog of macOS, and the button of the dialog.
settings-command-line-add-folder = Agregar carpeta…
settings-command-line-allow-folder = Permitir
# The button of a folder of the list, and its spoken name. $folder is the name of the folder.
settings-command-line-remove-folder = Quitar
settings-command-line-remove-folder-spoken = Quitar { $folder }
settings-libraries-disconnect = Desconectar…
settings-libraries-allow-access-browser-then-click = Permite el acceso en el navegador y luego haz clic en Terminar de conectar.
settings-libraries-finish-connecting = Terminar de conectar
settings-libraries-not-connected = No conectado
settings-libraries-connect = Conectar…
# A reading service that needs a developer key and has none (`SettingsLibrariesServiceKey.dc.html`).
settings-libraries-needs-developer-key = Necesita una clave de desarrollador
# The button that opens the sheet of the developer key of a service without a key.
settings-libraries-add-key = Agregar clave…
# The button that opens the sheet of the developer key of a service that has a key.
settings-libraries-developer-key = Clave de desarrollador…

## The sheet of the developer key of a reading service: SettingsServiceKey.dc.html and
## SettingsServiceKeyRefused.dc.html. `$service` is the name of the service, for example
## "Goodreads".

settings-service-key-title = Clave de desarrollador de { $service }
settings-service-key-intro = { $service } ya no da claves de desarrollador nuevas. Si tienes una clave y su secreto, { -brand-name } sincroniza tu cuenta de { $service } con ellos.
# The label of the field of the key.
settings-service-key-key = Clave
# The label of the field of the secret of the key.
settings-service-key-secret = Secreto
# The line under the fields: the libraries are on this computer.
settings-service-key-kept = { $system ->
    [mac] { -brand-name } comprueba la clave con { $service } y la guarda en el llavero de esta Mac.
   *[other] { -brand-name } comprueba la clave con { $service } y la guarda en el almacén de secretos de este equipo.
}
# The line under the fields: the libraries are on another device, named `$name`, and the
# key goes there.
settings-service-key-kept-there = { -brand-name } comprueba la clave con { $service } y la guarda en { $name }.
# The note of a connected account.
settings-service-key-disconnects = Tu cuenta de { $service } está conectada con la clave en uso. Otra clave la desconecta: vuelve a conectarla después de guardar.
settings-service-key-remove = Quitar clave
settings-service-key-cancel = Cancelar
settings-service-key-save = Guardar
# The button Save while the app checks the key with the service.
settings-service-key-checking = Comprobando…

### Settings › 3D library (Settings3d*.dc.html): crates/ryn-ui/src/settings/library3d.rs.

# The label of the first group of Settings › 3D library: the space of the 3D library of
# each library (Reading nook, Home library, Gallery library, Grand hall), not storage.
settings-library3d-space = Espacio
# The note under "Space" in Settings › 3D library. "space" is the size of the 3D library of
# each library, not storage.
settings-libraries-space-each-library = El espacio de cada biblioteca
settings-library3d-look-speed = Velocidad de giro
settings-library3d-slower = Más lento
settings-library3d-faster = Más rápido
# The label of the keys that move you around in the 3D library: walk, jump, crouch. It is
# not about moving a library.
settings-library3d-moving = Moverse
settings-library3d-materials = Materiales
settings-library3d-changes-apply-right-away = Los cambios se aplican al instante.
settings-library3d-remove = Quitar…
settings-library3d-stop = Detener
settings-library3d-automatic-chooses-space-from-number = Automático elige el espacio según el número de libros. Puedes elegir un espacio más grande, no uno más pequeño: cada libro siempre tiene su lugar.

### Settings › Reading (SettingsReading.dc.html): crates/ryn-ui/src/settings/reading.rs.

# The sample of the text of a book (Middlemarch).
settings-reading-sample = …porque el creciente bien del mundo depende en parte de actos que no pasan a la historia; y que las cosas no nos vayan tan mal a ti y a mí como podrían haber ido se debe en parte a los muchos que vivieron fielmente una vida oculta y descansan en tumbas que nadie visita.
settings-reading-text = Texto
settings-reading-two-pages-when-window-wide = Dos páginas cuando la ventana es ancha
settings-reading-side-by-side-from-1000 = Una junto a otra desde 1000 px, como un libro abierto.
settings-reading-always-one-page = Siempre una página
# The label of the choice between two pages side by side and always one page. It is not
# the number of pages of a book.
settings-reading-pages = Páginas
settings-reading-turning-pages = Paso de página
settings-reading-animation = Paso de página
settings-reading-slide-cover-fade-curl-flip = Deslizamiento, Superposición, Fundido, Doblez, Volteo o Ninguno
# The note under Page turn while Less motion is on (Settings › Accessibility): the reader
# turns each page with a fade.
settings-reading-less-motion-fades = Menos movimiento está activado: las páginas pasan con un fundido.
settings-reading-turn-page-click-its-left = Pasar la página con un clic en su lado izquierdo o derecho
settings-reading-look-up = Consultar
# The note under "Look up": the app uses the first dictionary of the list that has the
# word.
settings-reading-first-one-that-has-word = El primero que tenga la palabra
settings-reading-speak = Escuchar
settings-reading-one-voice-each-language = Una voz para cada idioma
settings-reading-font = Tipo de letra
settings-reading-size = Tamaño
settings-reading-line-spacing = Interlineado
settings-reading-margins = Márgenes
# The name of the slider of the text size for a screen reader: the slider gives its value
# in points.
settings-reading-text-size-points = Tamaño del texto en puntos
# The value of the slider of the line spacing or the margins for a screen reader: the word
# of the stop, its place, and the count of stops. "Normal, 2 of 3".
settings-reading-slider-stop-spoken = { $word }, { $stop } de { $count }
# The row of the page colour under Text, and the name of its radio group.
settings-reading-page-colour = Color de la página
settings-reading-look-speed = Velocidad de giro
# The value of the slider Look speed for a screen reader: its step, the count of steps, and
# the way of the scale, which the words Slower and Faster beside the slider show. "Step 11
# of 21, from slower to faster".
settings-reading-look-speed-value-spoken = Paso { $stop } de { $count }, de más lento a más rápido
# The description of a dictionary of the list that is ready, for a screen reader: its
# line ("English · 120 MB here"), then "Ready".
settings-reading-dictionary-ready-spoken = { $line }. Listo
# The hint of the handle of a dictionary in the list, for a screen reader. "it" is the
# dictionary.
settings-reading-up-down-arrow-keys-move = Las teclas de flecha arriba y abajo lo mueven en la lista
# The state of a dictionary in the list of dictionaries: the dictionary is downloaded
# and ready.
settings-reading-ready = Listo
settings-reading-remove = Quitar…
settings-reading-stop = Detener

### Settings › Reading › Listen (SettingsSpeak*.dc.html): crates/ryn-ui/src/settings/speak.rs.

settings-speak-change = Cambiar…
# The button of a language without a ready voice, before Download: it opens the list of
# the voices of the language.
settings-speak-voices = Voces…
settings-speak-another-language = Otro idioma…
settings-speak-open-spoken-content-settings = Abrir la configuración de Contenido leído
settings-speak-stop = Detener
settings-speak-remove = Quitar…
# The name of the Natural voices in the middle of the title of an alert:
# “Remove the Natural voices?” (settings-state-remove-title).
settings-speak-the-natural-voices = las voces naturales

### Settings › E-readers (SettingsDevices.dc.html): crates/ryn-ui/src/settings/ereaders.rs.

settings-ereaders-no-e-reader-has-synced = Aún no hay ningún lector electrónico sincronizado. Conecta un Kobo o un Kindle con un cable USB para sincronizarlo.
# The line of "Your e-readers" while a device is connected that has not synced yet.
settings-ereaders-connected-not-synced = El lector electrónico { $name } está conectado. Aparece aquí después de su primera sincronización o de su primer envío.
settings-ereaders-connected = ● Conectado
settings-ereaders-rename = Cambiar nombre…
settings-ereaders-forget = Olvidar…
settings-ereaders-your-e-readers = Tus lectores electrónicos
# A choice of "When an e-reader connects": the app shows the screen Sync, with the number
# of changes counted.
settings-ereaders-show-sync-changes-counted = Mostrar Sincronización con los cambios contados
settings-ereaders-stay-where-i-am = Quedarme donde estoy
settings-ereaders-sidebar-still-shows-device-its = La barra lateral sigue mostrando el dispositivo y sus cambios.
settings-ereaders-when-e-reader-connects = Cuando se conecta un lector electrónico
settings-ereaders-sending-books = Envío de libros
settings-ereaders-convert-epub-kepub-kobo-e = Convertir EPUB a KEPUB al enviar
settings-ereaders-same-text-kobos-page-numbers = El mismo texto, con los números de página y las estadísticas de lectura de Kobo.
# The row of the content type of a book that the app sends to a Kindle: a choice of one,
# "Books" or "Personal documents".
settings-ereaders-send-kindle-books-as = Enviar los libros de Kindle como
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Books", its
# list of the books of the Kindle store.
settings-ereaders-kindle-as-books = Libros
# The first sentence under the choice "Books". "Books" is the name of a list of the Kindle.
settings-ereaders-kindle-books-listed = El Kindle los muestra en Libros.
# The second sentence under the choice "Books": the cover that the Kindle shows for a sent
# book. Readwyn writes no ASIN (the number of a book in the Kindle store), so the Kindle takes
# the cover in the book file.
settings-ereaders-kindle-books-cover = El Kindle muestra la portada del archivo del libro.
# A choice of "Send Kindle books as": the Kindle lists the sent books under "Documents", its
# list of the personal documents.
settings-ereaders-kindle-as-personal-documents = Documentos personales
# The first sentence under the choice "Personal documents". "Documents" is the name of a
# list of the Kindle.
settings-ereaders-kindle-documents-listed = El Kindle los muestra en Documentos.
# The second sentence under the choice "Personal documents": the cover that the Kindle shows
# for a sent book.
settings-ereaders-kindle-documents-cover = El Kindle muestra la portada del archivo del libro.
settings-ereaders-syncing = Sincronización
settings-ereaders-defaults-each-review-can-change = Valores predeterminados; cada revisión puede cambiarlos
settings-ereaders-merge-highlights-notes-words-instead = Combinar resaltados, notas y palabras
# The note under "Merge highlights, notes and words". "Off" is the state of that option, and
# "them" are the highlights, notes and words. The Sync screen says the same with the same
# words (sync-rules-off-replaces-them-so-each).
settings-ereaders-off-replaces-them-so-each = Si está desactivado, los reemplaza, y cada libro del destino queda exactamente igual que en el origen.
settings-ereaders-keep-finished-books = Conservar los libros terminados
# The note under "Keep finished books": in the sync Device → Readwyn, a book that this
# library shows as 100% read keeps its status, progress, and time read. The Sync screen
# says the same with the same words (sync-rules-device-app-leaves-out-status).
settings-ereaders-device-app-leaves-books-that = Dispositivo → { -brand-name } no cambia el estado, el progreso ni el tiempo de lectura de un libro leído al 100 % en { -brand-name }.
# What the check box "Merge…" of "Syncing" does, for a screen reader: the same words as the
# hint of the same option under "Options for this device" on the Sync page of an e-reader.
# "them" are the highlights, notes and words. "Keep finished books" says
# sync-keep-finished-spoken, as on the Sync page.
settings-ereaders-merge-spoken = Si está desactivado, los reemplaza, y cada libro del destino queda exactamente igual que en el origen.
settings-ereaders-backups = Copias de seguridad
# The note under Backups. A sync makes a backup, and so does a send of a book that the Kobo
# already added: the send writes the details of the book into the database of the Kobo. A
# send of a new book, a send to a Kindle, and a removal make none. The file of a Kobo is its
# database; the files of a Kindle are the files that the sync writes.
settings-ereaders-before-every-write-app-saves = { $system ->
    [mac] Antes de que una sincronización escriba en un lector electrónico, o de que un envío cambie la base de datos de un Kobo, { -brand-name } guarda en esta Mac una copia de cada archivo que la escritura va a cambiar.
   *[other] Antes de que una sincronización escriba en un lector electrónico, o de que un envío cambie la base de datos de un Kobo, { -brand-name } guarda en este equipo una copia de cada archivo que la escritura va a cambiar.
}
# A button. It opens the folder of the backups in the file manager of the system, as
# `book-show-in-finder`.
settings-ereaders-show-backups-in-finder = { $system ->
    [mac] Mostrar las copias de seguridad en Finder
    [windows] Mostrar las copias de seguridad en el Explorador de archivos
   *[other] Mostrar la carpeta de copias de seguridad
}

### The backups of each e-reader under Backups, and their restore (SettingsDevicesBackups.dc.html,
### SettingsDevicesRestore.dc.html, SettingsDevicesRestoreNoLibrary.dc.html,
### SettingsDevicesRestored.dc.html): crates/ryn-view/src/settings/backups.rs.

# The head of the list of the backups of an e-reader that Readwyn knows, after its name, if
# the e-reader is not connected.
settings-ereaders-backups-not-connected = No conectado. Conéctalo para restaurar una copia de seguridad.
# The head of the list of the backups of a kind of e-reader whose e-reader Readwyn does not
# know: an e-reader that it forgot, or an e-reader without an ID, whose backups name no
# e-reader. "maker" is Kobo, Kindle, or Tolino.
settings-ereaders-backups-other = Otras copias de seguridad de { $maker }
# What a backup of a Kobo holds.
settings-ereaders-backup-kobo-database = La base de datos del Kobo
# What a backup of a Kindle or a Tolino holds: the names of its files, at most three.
settings-ereaders-backup-files = { $count ->
    [one] 1 archivo: { $names }
    [many] { $count } de archivos: { $names }
   *[other] { $count } archivos: { $names }
}
# The names of the files of a backup of more than three files: the first three names, and
# the count of the others.
settings-ereaders-backup-names-more = { $names } y { $more } más
# A button under the newest backups of an e-reader: it shows all of them.
settings-ereaders-backups-show-all = Mostrar las { $count } copias de seguridad
# The button of a backup. It opens the alert of the restore.
settings-ereaders-restore = Restaurar…
# The name of the button for a screen reader: "time" is the time of the backup in a line
# ("today, 14:02", "3 Dec, 20:19"), "device" the name of the e-reader.
settings-ereaders-restore-spoken = Restaurar la copia de seguridad ({ $time }) en { $device }…
# The button while its restore runs.
settings-ereaders-restoring = Restaurando…
# Why the button of a backup is dimmed: its e-reader is not connected.
settings-ereaders-restore-connect = Conecta { $device } para restaurar esta copia de seguridad.
# Why the button of a backup in "Other … backups" is dimmed: no e-reader of the backup is
# connected.
settings-ereaders-restore-connect-other = Conecta el { $maker } de esta copia de seguridad para restaurarla.
# Why the button of a backup that names no e-reader is dimmed: two e-readers of its kind are
# connected, and Readwyn does not know which one the backup is of.
settings-ereaders-restore-connect-one = Conecta solo un { $maker } para restaurar esta copia de seguridad.
# Why the button of a backup is dimmed: the e-reader is connected, but Readwyn cannot read it
# (it needs access, or another program holds it). The Sync screen tells why.
settings-ereaders-restore-unreadable = { $device } está conectado, pero { -brand-name } no puede leerlo ahora. Abre Sincronización para ver por qué.
# The title of the alert of a restore. "time" as in settings-ereaders-restore-spoken.
settings-ereaders-restore-title = ¿Restaurar la copia de seguridad ({ $time }) en { $device }?
# The text of the alert of a restore of a Kobo backup: the backup holds the whole database.
settings-ereaders-restore-kobo-text = La base de datos de la copia de seguridad reemplaza la base de datos de { $device }: el Kobo pierde el progreso, los resaltados y las notas que recibió después de la copia de seguridad. { -brand-name } guarda primero la base de datos del Kobo en una nueva copia de seguridad, al principio de esta lista. Para deshacer la restauración, restaura esa copia de seguridad.
# The text of the alert of a restore of a backup of a Kindle or a Tolino. "files" are the names
# of the files (settings-ereaders-backup-names-more), "maker" is Kindle or Tolino.
settings-ereaders-restore-files-text = La copia de seguridad devuelve sus archivos a { $device }: { $files }. El { $maker } pierde el progreso, los resaltados y las notas de estos archivos que recibió después de la copia de seguridad. { -brand-name } guarda primero los archivos que la restauración reemplaza en una nueva copia de seguridad, al principio de esta lista. Para deshacer la restauración, restaura esa copia de seguridad.
# The last sentence of the alert of a restore, if the alert offers the sync first.
settings-ereaders-restore-sync-text = Para conservar tu lectura en { -brand-name }, sincroniza primero Dispositivo → { -brand-name }.
# The default button of the alert: the sync Device → Readwyn of the e-reader with the open
# library runs, then the restore.
settings-ereaders-restore-sync-first = Sincronizar primero y luego restaurar
settings-ereaders-restore-now = Restaurar sin sincronizar
# The button of the alert without an open library: no sync can run first.
settings-ereaders-restore-go = Restaurar
# The note after a restore. "time" is the time of the restored backup, "new" the time of the
# new backup of the files that the restore replaced, both as in settings-ereaders-restore-spoken.
settings-ereaders-restored = Se restauró la copia de seguridad ({ $time }) en { $device }. La copia de seguridad ({ $new }) guarda lo que la restauración reemplazó: restáurala para deshacer la restauración.
# The note after a restore that replaced no file: the e-reader had the files of the backup.
settings-ereaders-restored-nothing = { $device } ya tenía los archivos de la copia de seguridad ({ $time }). No cambió nada.

### Settings › Other devices (SettingsMacs*.dc.html, SettingsRemote*.dc.html): crates/ryn-ui/src/settings/devices.rs.

settings-devices-app-server = Servidor de { -brand-name }
settings-devices-show-libraries-from = Mostrar bibliotecas de
settings-devices-your-access = Tu acceso
settings-devices-offline-books = Libros sin conexión
settings-devices-off-while-mac-shows-another = { $system ->
    [mac] Desactivado mientras esta Mac muestra las bibliotecas de otro dispositivo.
   *[other] Desactivado mientras este equipo muestra las bibliotecas de otro dispositivo.
}
settings-devices-server-shares-libraries-mac-choose = { $system ->
    [mac] El servidor comparte las bibliotecas de esta Mac. Elige Esta Mac arriba para activarlo y vincular dispositivos.
   *[other] El servidor comparte las bibliotecas de este equipo. Elige Este equipo arriba para activarlo y vincular dispositivos.
}
# The row "Readwyn server" while this computer shows another device’s libraries and its own
# server stays on: other devices still open its libraries.
settings-devices-on-while-mac-shows-another = { $system ->
    [mac] Activado. Otros dispositivos aún pueden abrir las bibliotecas de esta Mac.
   *[other] Activado. Otros dispositivos aún pueden abrir las bibliotecas de este equipo.
}
# The note under settings-devices-on-while-mac-shows-another.
settings-devices-server-shares-libraries-mac-turn-off = { $system ->
    [mac] El servidor comparte las bibliotecas de esta Mac. Elige Esta Mac arriba para desactivarlo o para vincular dispositivos.
   *[other] El servidor comparte las bibliotecas de este equipo. Elige Este equipo arriba para desactivarlo o para vincular dispositivos.
}
# The label of the choice of the network where the server waits for other devices: This
# Mac only, All networks, or one network. It is not about sound. A small label before the
# menu, in the group "Readwyn server".
settings-devices-listen-on = Red
settings-devices-paired-devices = Dispositivos vinculados
settings-devices-reader-apps = Apps de lectura
settings-devices-while-server-shows-who-connected = Mientras el servidor está activado. Muestra quién está conectado y te permite vincular un dispositivo.
settings-devices-loading = Cargando…
settings-devices-on = Activado
settings-devices-off = Desactivado
settings-devices-no-other-device-can-open = { $system ->
    [mac] Ningún otro dispositivo puede abrir las bibliotecas de esta Mac. Actívalo para compartirlas con los dispositivos que vincules.
   *[other] Ningún otro dispositivo puede abrir las bibliotecas de este equipo. Actívalo para compartirlas con los dispositivos que vincules.
}
settings-devices-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}
settings-devices-another-device = Otro dispositivo
settings-devices-address = Dirección
settings-devices-connect = Conectar
settings-devices-pair = Vincular
settings-devices-choose-allow-there-notification-settings = Elige Permitir allí, en la notificación o en Ajustes › Otros dispositivos.
settings-devices-pairing-number = Número de vinculación
settings-devices-cancel = Cancelar
settings-devices-try-again = Reintentar
settings-devices-disconnect = Desconectar…
# The button in the row of the offline books. It deletes the copies of the books that this
# computer keeps.
settings-devices-remove-all = Quitar todo…
# The label of the port of Readwyn server, after the menu "Network".
settings-devices-port = Puerto para dispositivos
settings-devices-turn-app-server-let-other = Activa el servidor de { -brand-name } para que otros dispositivos se puedan conectar.
settings-devices-devices-below-connect-again-when = Los dispositivos de abajo se vuelven a conectar cuando está activado.
settings-devices-turn-on = Activar
settings-devices-deny = Denegar
settings-devices-allow = Permitir
settings-devices-no-device-paired-yet = Aún no hay ningún dispositivo vinculado.
settings-devices-pair-a-device = Vincular un dispositivo…
settings-devices-remove = Quitar…
settings-devices-copy = Copiar
settings-devices-mac-listens-itself-only-choose = { $system ->
    [mac] Esta Mac solo acepta conexiones de sí misma. Primero elige una red en “Red”.
   *[other] Este equipo solo acepta conexiones de sí mismo. Primero elige una red en “Red”.
}
# The line under the pairing code. Done closes the sheet, and the code stays open.
settings-devices-code-works-also-after-done = Funciona una vez, durante los próximos 10 minutos, también después de hacer clic en Listo.
settings-devices-new-code = Nuevo código
settings-devices-pair-a-device-2 = Vincular un dispositivo
settings-devices-other-device-connect-then-code = En el otro dispositivo, abre { -brand-name } › Ajustes › Otros dispositivos, elige Otro dispositivo, escribe la dirección y haz clic en Conectar. Después, escribe el código.
settings-devices-code = Código
# The label before the menu of the access level (Guest, Read, Admin) that the device gets
# when it pairs.
settings-devices-it-can = Acceso
settings-devices-done = Listo

### Settings › Reader apps (SettingsReaderApps*.dc.html): crates/ryn-ui/src/settings/reader_apps.rs.

# The sample in the empty name field of a new reader app: the name of a device and the name
# of a reader app.
settings-reader-apps-kindle-scribe-koreader = Kindle Scribe KOReader
settings-reader-apps-loading = Cargando…
settings-reader-apps-share-reader-apps-opds = Compartir con apps de lectura (OPDS)
settings-reader-apps-address = Dirección
settings-reader-apps-copy = Copiar
# The label of the port of the catalogue for reader apps, after its address.
settings-reader-apps-port = Puerto del catálogo
settings-reader-apps-other-names = Otros nombres
settings-reader-apps-other-names-example = Por ejemplo: nas.lan
settings-reader-apps-other-names-note = { $system ->
    [mac] Para una app de lectura que contacta con esta Mac con otro nombre, por ejemplo, uno de tu router. Separa los nombres con comas. La dirección y el nombre .local de esta Mac siempre funcionan.
   *[other] Para una app de lectura que contacta con este equipo con otro nombre, por ejemplo, uno de tu router. Separa los nombres con comas. La dirección y el nombre .local de este equipo siempre funcionan.
}
settings-reader-apps-no-reader-apps-yet-add = Aún no hay apps de lectura. Agrega una para obtener su nombre de usuario y su contraseña.
settings-reader-apps-add-a-reader-app = Agregar una app de lectura…
settings-reader-apps-currently-reading = Leyendo ahora
settings-reader-apps-remove = Quitar…
settings-reader-apps-name = Nombre
settings-reader-apps-name-helps-you-tell-reader = El nombre te ayuda a distinguir las apps de lectura.
settings-reader-apps-show-currently-reading = Mostrar Leyendo ahora
settings-reader-apps-reader-app-also-lists-books = La app de lectura también muestra los libros que estás leyendo ahora. Nunca recibe tu progreso, tus valoraciones ni tus reseñas.
settings-reader-apps-add = Agregar
settings-reader-apps-cancel = Cancelar
settings-reader-apps-add-a-reader-app-2 = Agregar una app de lectura
settings-reader-apps-app-makes-user-name-password = { -brand-name } crea un nombre de usuario y una contraseña para una app de lectura. Quita la app aquí para detenerla al instante.
settings-reader-apps-catalogue-off-turn-share-reader = El catálogo está desactivado. Primero activa Compartir con apps de lectura.
settings-reader-apps-user-name = Nombre de usuario
settings-reader-apps-password = Contraseña
settings-reader-apps-shows-only-now-if-you = Solo se muestra ahora. Si la pierdes, quita la app de lectura y vuelve a agregarla.
settings-reader-apps-done = Listo
settings-reader-apps-reader-app-add-opds-catalogue = En la app de lectura, agrega un catálogo OPDS y escribe:

### The rules of Settings: crates/ryn-view/src/settings/state.rs.

settings-state-appearance = Apariencia
# What the tab Language holds, for a screen reader. The name of the tab is a message of
# languages.ftl.
settings-state-language-spoken = El idioma de la app y los tipos de letra para los idiomas de tus libros.
# What the tab Appearance holds, for a screen reader: its rows, and the choices of the
# library under "Library".
settings-state-appearance-spoken = El tema, el color de énfasis y la biblioteca: el progreso bajo las portadas, los recuentos en la barra lateral y las portadas más grandes.
settings-state-reading = Lectura
# What the tab Reading holds, for a screen reader: Listen, at its end, holds the voices that
# read books aloud. The page colour of a book is in the panel Text of the top bar of an
# open book, not in Settings.
settings-state-reading-spoken = Texto, Páginas, Paso de página, Consultar y Escuchar, con las voces que leen los libros en voz alta. Para otro color de la página, abre un libro y elígelo en Texto.
settings-state-accessibility = Accesibilidad
# What the tab Accessibility holds, for a screen reader.
settings-state-accessibility-spoken = Texto más grande, libros fáciles de leer, contraste más intenso, formas, menos movimiento y las señales sonoras de la biblioteca 3D.
settings-state-libraries = Bibliotecas
# What the tab Libraries holds, for a screen reader: the readers walked every tab to find
# Rename and "Create library…". "free their space" is the disk space of Free space.
settings-state-libraries-spoken = Cambiar el nombre de las bibliotecas y abrirlas, liberar su espacio en el disco, crear bibliotecas y eliminarlas, mostrar sus carpetas e importar de calibre.
settings-state-3d-library = Biblioteca 3D
# What the tab 3D library holds, for a screen reader, and where its sound cues are. "space"
# is the size of the 3D library of each library, not storage.
settings-state-3d-library-spoken = El espacio de cada biblioteca, la velocidad de giro, el movimiento y los materiales. Las señales sonoras están en Accesibilidad.
settings-state-e-readers = Lectores electrónicos
# What the tab E-readers holds, for a screen reader.
settings-state-e-readers-spoken = Cambiar el nombre de un lector electrónico u olvidarlo, qué pasa cuando se conecta un lector electrónico, el envío de libros, los valores predeterminados de la sincronización y las copias de seguridad.
# The tab of the reading services, for example Goodreads (SettingsReadingServices.dc.html).
settings-state-reading-services = Servicios de lectura
# What the tab Reading services holds, for a screen reader.
settings-state-reading-services-spoken = Conectar o desconectar Goodreads, y su clave de desarrollador. La sincronización se hace desde la pantalla Sincronización.
settings-state-other-devices = Otros dispositivos
# What the tab Other devices holds, for a screen reader: the readers walked every tab to
# find the pairing and the server.
settings-state-other-devices-spoken = Las bibliotecas de otro equipo, la vinculación, el servidor de { -brand-name } de este equipo y las apps de lectura.
# The section of the Readwyn icon in Other devices: the menu bar of macOS, the
# notification area of Windows, the system tray of Linux.
settings-state-tray-section = { $system ->
    [mac] Barra de menús
    [windows] Área de notificación
   *[other] Bandeja del sistema
}
settings-state-tray-option = { $system ->
    [mac] Mostrar el icono de { -brand-name } en la barra de menús
    [windows] Mostrar el icono de { -brand-name } en el área de notificación
   *[other] Mostrar el icono de { -brand-name } en la bandeja del sistema
}
# The message after the user hid the icon. It quotes the option settings-state-tray-option.
settings-state-tray-hidden = { $system ->
    [mac] El icono de la barra de menús está oculto. Para volver a mostrarlo, activa “Mostrar el icono de { -brand-name } en la barra de menús”.
    [windows] El icono del área de notificación está oculto. Para volver a mostrarlo, activa “Mostrar el icono de { -brand-name } en el área de notificación”.
   *[other] El icono de la bandeja del sistema está oculto. Para volver a mostrarlo, activa “Mostrar el icono de { -brand-name } en la bandeja del sistema”.
}
settings-state-colours-main-button-current-place = Colorea el botón principal, el lugar actual y el progreso.
settings-state-colours-main-button-current-place-progress-app-icon-dock = Colorea el botón principal, el lugar actual, el progreso y el icono de la app en el Dock.
settings-state-how-far-view-turns-when = Cuánto gira la vista cuando mueves el mouse, o un dedo en el panel táctil, mientras el puntero está bloqueado.
settings-state-how-far-view-turns-when-you-move-mouse-one-finger = Cuánto gira la vista cuando mueves el mouse, o un dedo en el trackpad, mientras el puntero está bloqueado.
# The note of "Moving" in Settings › 3D library: the setting of the system that makes a
# glide a fade.
settings-state-moving-note = { $system ->
    [mac] Con Reducir movimiento activado en Configuración del Sistema › Accesibilidad › Pantalla, el recorrido hasta un libro es un fundido breve.
    [windows] Con Efectos de animación desactivados en Configuración, el recorrido hasta un libro es un fundido breve.
   *[other] Con las animaciones desactivadas en los ajustes del escritorio, el recorrido hasta un libro es un fundido breve.
}
settings-state-nothing-to-free = Nada que liberar
settings-state-never-compacted = última liberación: nunca
settings-state-on-this-mac-2 = { $system ->
    [mac] En esta Mac
   *[other] En este equipo
}
settings-state-not-on-this-mac = { $system ->
    [mac] No está en esta Mac
   *[other] No está en este equipo
}
settings-state-off = Desactivado
settings-state-other-devices-can-open-libraries = { $system ->
    [mac] Otros dispositivos pueden abrir las bibliotecas de esta Mac. Sigue en marcha cuando sales de { -brand-name } y se inicia al iniciar sesión.
   *[other] Otros dispositivos pueden abrir las bibliotecas de este equipo. Sigue en marcha cuando sales de { -brand-name } y se inicia al iniciar sesión.
}
settings-state-other-devices-can-open-libraries-mac-while-app-open-turn = { $system ->
    [mac] Otros dispositivos pueden abrir las bibliotecas de esta Mac mientras { -brand-name } está en marcha. Desactiva y vuelve a activar el servidor de { -brand-name } para que siga en marcha cuando salgas.
   *[other] Otros dispositivos pueden abrir las bibliotecas de este equipo mientras { -brand-name } está en marcha. Desactiva y vuelve a activar el servidor de { -brand-name } para que siga en marcha cuando salgas.
}
# The line under the note of the switch "Readwyn server" while "Network" is this computer
# only.
settings-state-listens-itself-only = { $system ->
    [mac] Ahora solo esta Mac puede contactar con el servidor. Para compartir las bibliotecas con otro dispositivo, elige la red de esta Mac en “Red”.
   *[other] Ahora solo este equipo puede contactar con el servidor. Para compartir las bibliotecas con otro dispositivo, elige la red de este equipo en “Red”.
}
# The note under the line "Network" while sharing pauses (SettingsMacsPaused.dc.html): this
# computer is on a network that the user did not share on, and the server does not listen
# there. The button settings-devices-share-here is at the end of the note.
settings-state-sharing-paused = { $system ->
    [mac] El uso compartido está en pausa: esta Mac está en una red en la que no compartiste. Los otros dispositivos de esta red no pueden contactar con ella.
   *[other] El uso compartido está en pausa: este equipo está en una red en la que no compartiste. Los otros dispositivos de esta red no pueden contactar con él.
}
# The button of the note settings-state-sharing-paused: the server shares on the networks of
# now.
settings-devices-share-here = Compartir en esta red
settings-state-connected = Conectado
settings-state-never-connected = Nunca conectado
settings-state-1-week-ago = hace 1 semana
settings-state-just-now = Ahora mismo
settings-state-no-code-is-open = No hay ningún código abierto.
settings-state-waiting-other-device = Esperando al otro dispositivo…
settings-state-no-libraries-yet = Aún no hay bibliotecas
settings-state-shelves-ratings-reviews-progress-dates = estantes, valoraciones, reseñas y fechas de lectura
# The text of the alert that removes a paired device. "It" is that device.
settings-state-cant-open-these-libraries-until = No puede abrir estas bibliotecas hasta que se vuelva a vincular. Lo que guardó se queda aquí.
settings-state-remove-device = Quitar dispositivo
# The text of the alert that removes a reader app. "It" is that reader app.
settings-state-cant-open-catalogue-any-more = Ya no puede abrir el catálogo. Los libros que descargó se quedan en el dispositivo.
settings-state-remove-reader-app = Quitar app de lectura
# The text of the alert that forgets an e-reader. "It" is that e-reader.
settings-state-its-syncs-its-options-go = Se eliminan sus sincronizaciones y sus opciones. Sus libros, resaltados y datos de lectura se quedan en tus bibliotecas. Su próxima sincronización lo vuelve a agregar.
settings-state-forget-e-reader = Olvidar lector electrónico
# The text of the alert that removes a dictionary, if its size is not known. "It" is the
# dictionary.
settings-state-leaves-mac-you-can-download = { $system ->
    [mac] Se quita de esta Mac. Puedes volver a descargarlo.
   *[other] Se quita de este equipo. Puedes volver a descargarlo.
}
# The button of the alerts that delete downloaded data from this computer: a dictionary,
# voices, or the materials of the 3D library.
settings-state-remove = Quitar
settings-state-disconnect = Desconectar
settings-state-mac-shows-its-own-libraries = { $system ->
    [mac] Esta Mac vuelve a mostrar sus propias bibliotecas. Para volver a conectarte, escribe la dirección del dispositivo.
   *[other] Este equipo vuelve a mostrar sus propias bibliotecas. Para volver a conectarte, escribe la dirección del dispositivo.
}
settings-state-forget = Olvidar
settings-state-remove-all-offline-books = ¿Quitar todos los libros sin conexión?
# The button of the alert "Remove all offline books?". It deletes the copies of the books
# that this computer keeps.
settings-state-remove-all = Quitar todo
settings-state-remove-materials-3d-library = ¿Quitar los materiales de la biblioteca 3D?
# The button of the alert "Delete “Kids”?" (SettingsLibrariesDelete.dc.html). It deletes
# the library for good.
settings-state-delete-library = Eliminar biblioteca
# The text of the alert "Delete “Kids”?" for a library without books.
settings-state-delete-empty-library = No tiene libros. Esta acción no se puede deshacer.
# The tooltip of the dimmed "Delete…" of the only library in Settings › Libraries.
settings-state-delete-only-library = No se puede eliminar la única biblioteca. Primero crea otra biblioteca.
# The tooltip of the dimmed "Delete…" of a library that runs an import, a compaction, or a
# search for covers or details.
settings-state-delete-wait-for-job = Espera hasta que termine la tarea de esta biblioteca.
settings-state-this-mac = { $system ->
    [mac] Esta Mac
   *[other] Este equipo
}
settings-state-wood-plaster-furniture-3d-libraries = La madera, el yeso y los muebles de tus bibliotecas 3D. Una biblioteca más grande solo descarga lo que agrega.
settings-state-not-downloaded-3d-library-asks = No descargados. La biblioteca 3D pregunta cuando la abres.

### The rules of Settings › Other devices: crates/ryn-view/src/settings/devices.rs.

# The app does not show this text. It looks for these words, in lower case, in the name of
# a Mac to choose the icon of a Mac mini. Keep the words as the name of the Mac has them.
settings-devices-mac-mini = mac mini
settings-devices-this-mac-only = { $system ->
    [mac] Solo esta Mac
   *[other] Solo este equipo
}
settings-devices-all-networks = Todas las redes
settings-devices-port-number-from-1-65535 = El puerto es un número del 1 al 65535.
settings-devices-read-from-device-that-keeps = Lee desde un dispositivo que guarda tus bibliotecas. Las bibliotecas de aquí se quedan como están.
# The line under "Another device" while Readwyn server is off.
settings-devices-works-while-server-off = Lee desde un dispositivo que guarda tus bibliotecas. El servidor de { -brand-name } no tiene que estar activado.
# The state line of the switch "Readwyn server" after a click, until the server answers.
settings-devices-starting = Iniciando…
settings-devices-stopping = Deteniendo…

### The rules of Settings › Reader apps: crates/ryn-view/src/settings/reader_apps.rs.

settings-reader-apps-reader-apps-such-as-koreader = { $system ->
    [mac] Las apps de lectura como KOReader, Thorium o Moon+ Reader pueden explorar las bibliotecas de esta Mac y descargar libros. No cambian nada.
   *[other] Las apps de lectura como KOReader, Thorium o Moon+ Reader pueden explorar las bibliotecas de este equipo y descargar libros. No cambian nada.
}
settings-reader-apps-turn-app-server-share-reader = Activa el servidor de { -brand-name } para compartir con apps de lectura.

### The rules of Settings › Reading: crates/ryn-view/src/settings/reading.rs.

settings-reading-download = Descargar
settings-reading-try-again = Reintentar

### The texts of Settings with an argument or a no-break space.

# The size of the text of books on the slider of Settings › Reading: "18 pt".
settings-reading-points = { $size } pt
# The name of the handle that moves a dictionary in the list, for a screen reader.
settings-reading-move-dictionary = Mover { $name }

# The names of controls for a screen reader. A button in the row of a list says the item
# that it acts on, because Tab does not reach the name of the item. A button that opens a
# menu says its setting and the chosen value.
settings-reading-font-spoken = Tipo de letra: { $font }
settings-reading-page-turn-spoken = Animación del paso de página: { $turn }
# The description of the row "Turning pages" for a screen reader: the row holds the
# animation and the check box of a click on the side.
settings-reading-turning-pages-spoken = La animación del paso de página y el paso de página con un clic en un lado de la página.
# The description of the row "Sending books" of Settings › E-readers for a screen reader.
# "Options for this device" is the part of the Sync page of an e-reader with the same
# option.
settings-ereaders-sending-books-spoken = El valor predeterminado para cada lector electrónico. “Opciones de este dispositivo”, en la página Sincronización de un lector electrónico, lo cambia para ese lector electrónico.
# Two sentences that a screen reader says one after the other, as the description of one
# control: the sentence of the control, then the sentence of its row. Orca does not say the
# description of a row, only of the control that gets the focus.
settings-sentences-spoken = { $first } { $second }
# The description of an item of a choice of one for a screen reader: its place in the
# choice, "1 of 3". Orca says the place of a radio button only for Where Am I.
settings-choice-place-spoken = { $index } de { $count }
# The same place, then the description of the item: "1 of 3. The colours of the windows."
settings-choice-place-more-spoken = { $index } de { $count }. { $more }
# The description of the choice Pages for a screen reader: the view Scroll is only in a
# book, in Text › Customize › Layout.
settings-reading-pages-scroll-spoken = Para una sola columna que se desplaza, abre un libro y elige Desplazamiento en Texto, Personalizar, Diseño.
# The description of the item "Two pages when the window is wide" for a screen reader, in
# place of the drawn line "Side by side from 1000 px, like an open book": a width in pixels
# means little to a reader who does not see the window.
settings-reading-side-by-side-spoken = Una junto a otra, como un libro abierto.
# The drawn line under "Listen" as a sentence, for a screen reader: it follows the note of
# Speak.
settings-reading-one-voice-each-language-spoken = Una voz para cada idioma.
# The description of the first dictionary of Look up for a screen reader, in place of the
# drawn note "First one that has the word".
settings-reading-look-up-order-spoken = { -brand-name } consulta una palabra en el primer diccionario de la lista que la tenga.
# What a screen reader hears of the row of a library in Settings › Libraries, as the
# description of its Rename button ("Rename My library…"): whether it is open now, and the
# lines of the row, in sentences. "Open now. 21 books, 13 MB. 120 MB to free, last freed
# 12 Oct." The size and the compact line are the lines of the row, with commas. The name
# of the library is not said again: Orca 46 drops a description that is too like the name.
settings-state-library-lines-spoken = { $size }. { $compact }.
settings-state-library-lines-open-spoken = Abierta ahora. { $size }. { $compact }.
# The row of a library with nothing to free that was never compacted: no compact line.
# "0 books." An empty library, with nothing to compact, says no size.
settings-state-library-lines-short-spoken = { $size }.
settings-state-library-lines-open-short-spoken = Abierta ahora. { $size }.
# What a screen reader hears of the row of an e-reader in Settings › E-readers: "Kobo Libra
# Colour. 21 books, syncing since 1 Dec 2026."
settings-state-ereader-row-spoken = { $name }. { $line }.
settings-state-ereader-row-connected-spoken = { $name }, conectado. { $line }.
settings-reading-remove-spoken = Quitar { $name }…
settings-reading-stop-spoken = Detener la descarga de { $name }
settings-reading-download-spoken = Descargar { $name }
settings-reading-try-again-spoken = Reintentar la descarga de { $name }
settings-speak-change-spoken = Cambiar la voz en { $language }…
settings-speak-play-sample = Reproducir una muestra de la voz en { $language }
settings-speak-stop-sample = Detener la muestra de la voz en { $language }
# What a screen reader hears of a language of Speak, as a sentence: the language and its
# line, for example "English: Natural, 330 MB.".
settings-speak-row-spoken = { $language }: { $line }.
# The same for a line that names its language already: "No voices for Tamil yet."
settings-speak-line-spoken = { $line }.
# What a screen reader hears of a language of Speak with its chosen voice: the language,
# the voice, its accent as the voice picker names it, and its quality. "English: George,
# British, Natural."
settings-speak-voice-spoken = { $language }: { $voice }, { $accent }, { $quality }.
# The name of "Open" for a screen reader: "Open Fiction archive".
settings-libraries-open-spoken = Abrir { $name }
settings-libraries-rename-spoken = Cambiar el nombre de { $name }…
settings-libraries-compact-spoken = Liberar espacio en { $name }
settings-libraries-delete-spoken = Eliminar { $name }…
settings-libraries-stop-spoken = Dejar de liberar espacio en { $name }
settings-libraries-show-in-finder-spoken = { $system ->
    [mac] Mostrar { $name } en Finder
   *[other] Mostrar la carpeta de { $name }
}
settings-libraries-disconnect-spoken = Desconectar { $name }…
settings-libraries-connect-spoken = Conectar { $name }…
# "3D space of Home library: Automatic".
settings-library3d-tier-spoken = Espacio 3D de { $name }: { $tier }
settings-ereaders-rename-spoken = Cambiar el nombre de { $name }…
settings-ereaders-forget-spoken = Olvidar { $name }…
settings-devices-listen-on-spoken = Red: { $address }
# "Access of Sid’s iPad: Read".
settings-devices-level-spoken = Acceso de { $name }: { $level }
# The name of the menu of the access of a device, for a screen reader: "Access of Sid’s
# iPad".
settings-devices-level-menu-spoken = Acceso de { $name }
settings-devices-deny-spoken = Denegar a { $name }
settings-devices-allow-spoken = Permitir a { $name }
settings-devices-remove-spoken = Quitar { $name }…
# "Disconnect from Sid’s iMac…": the button of the card of the other device.
settings-devices-disconnect-spoken = Desconectarse de { $name }…
# The name of the field of the code of a pairing, for a screen reader: the other device
# calls it the pairing code.
settings-devices-pairing-code-spoken = Código de vinculación
# What a screen reader says in the empty field of the pairing code: the pairing starts by
# itself after the sixth digit, with no Return.
settings-devices-pairing-code-hint-spoken = Seis dígitos. La vinculación empieza después del sexto dígito.
# What a screen reader says in the empty address field. The address is the sample address
# that the field shows.
settings-devices-address-example-spoken = Vacío. Por ejemplo, { $address }
# The description of the button Connect for a screen reader: the code field shows only
# after Connect.
settings-devices-connect-spoken = Si el otro dispositivo lo solicita, a continuación viene el código de vinculación.
# The state of the other device for a screen reader, in the description of "Disconnect…".
settings-devices-connected-spoken = Conectado
settings-devices-unreachable-spoken = No se puede contactar

# The words before the bold name of this computer in Settings › Other devices, with a
# no-break space.
settings-devices-this-mac-name = { $system ->
    [mac] Esta Mac:{ "\u00A0" }
   *[other] Este equipo:{ "\u00A0" }
}
# The words after the bold name of a device that asks to pair, with a no-break space.
settings-devices-asks-to-connect = { "\u00A0" }solicita conectarse

### The texts of crates/ryn-view/src/settings/state.rs with an argument.

# A count of libraries: $shown is the count with a thousands separator.
settings-state-library-count = { $count ->
    [one] 1 biblioteca
    [many] { $shown } de bibliotecas
   *[other] { $shown } bibliotecas
}
# The size line of a library: "1,204 books · 41.0 GB · on “Books SSD”".
settings-state-library-size = { $books } · { $size }
settings-state-library-size-on = { $books } · { $size } · en “{ $volume }”
# The compact line of a library: "120 MB to free · last freed 12 Oct".
settings-state-to-free = { $size } para liberar
# $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-compacted = última liberación: { $date }
settings-state-compacting = Liberando espacio · { $percent } %
# A day in a line, in lower case.
settings-state-today = hoy
settings-state-yesterday = ayer
settings-state-days-ago = hace { $days } días
settings-state-weeks-ago = hace { $weeks } semanas
# $when is "today", "yesterday", "3 days ago", "1 week ago", "3 weeks ago", or a short
# date ("12 Oct").
settings-state-last-connected = Última conexión: { $when }
# The line of an e-reader: "1,204 books · last synced 12 Oct 2026".
settings-state-ereader-last-synced = { $books } · última sincronización: { $date }
settings-state-ereader-since = { $books } · se sincroniza desde el { $date }
# The lines of a dictionary and of the materials of the 3D library.
settings-state-size-here = { $system ->
    [mac] { $size } en esta Mac
   *[other] { $size } en este equipo
}
# The line of a dictionary: $date is "today", "yesterday", or a short date ("12 Oct").
settings-state-updated = última actualización: { $date }
settings-state-kept = Conservado: { $size }. La descarga continúa desde ahí.
settings-state-offline-size = Aprox. { $size } para usar sin conexión
settings-state-getting-ready = Preparando · { $percent } %
# A dictionary after a press on "Try again", until a server answers: the row of Settings, and
# the title of the popover of Look up.
settings-state-trying-again = Reintentando…
# The state of a download that stopped, with "Try again" beside it. $reason is the message
# of the stop: core-download-stopped or the message of a fault.
settings-state-failed-kept = { $reason } Se conserva lo descargado hasta ahora: { $size }.
# Part of a size: "12 of 245 MB", or "900 KB of 2.1 MB".
settings-state-bytes-of = { $done } de { $total }
# The state of the server: "Running · 2 devices connected".
settings-state-running = En marcha · { $summary }
# The same state for a screen reader, in sentences: "Running. No devices connected. 1 device
# asks to connect." The summary already ends with a full stop.
settings-state-running-spoken = En marcha. { $summary }
# The second line of the label of Libraries while the app shows another device.
settings-state-on-device = En { $name }
settings-state-connected-scope = Conectado · { $scope }
# The titles and the texts of the alerts.
settings-state-remove-quoted-title = ¿Quitar “{ $name }”?
settings-state-forget-quoted-title = ¿Olvidar “{ $name }”?
settings-state-remove-title = ¿Quitar { $name }?
settings-state-dictionary-leaves = { $system ->
    [mac] Esta Mac libera { $size }. Puedes volver a descargarlo.
   *[other] Este equipo libera { $size }. Puedes volver a descargarlo.
}
settings-state-voices-leave = { $system ->
    [mac] Esta Mac libera { $size }. Puedes volver a descargarlas.
   *[other] Este equipo libera { $size }. Puedes volver a descargarlas.
}
settings-state-disconnect-service-title = ¿Desconectar { $name }?
settings-state-disconnect-service = { -brand-name } deja de sincronizarse con { $name }. Tus libros y sus datos de lectura se conservan.
settings-state-disconnect-title = ¿Desconectarse de “{ $name }”?
settings-state-forget-server = { $system ->
    [mac] Esta Mac olvida la clave de { $name }. Vuelve a vincular para usar sus bibliotecas. Haz esto solo si { $name } tiene una clave nueva, por ejemplo, después de una reinstalación.
   *[other] Este equipo olvida la clave de { $name }. Vuelve a vincular para usar sus bibliotecas. Haz esto solo si { $name } tiene una clave nueva, por ejemplo, después de una reinstalación.
}
# The text of the alert Remove all offline books: the line of the offline books, then the
# rest.
settings-state-remove-offline = { $books }. Los cambios hechos sin conexión se envían igualmente a { $name } cuando vuelva a estar disponible.
settings-state-materials-leave = { $system ->
    [mac] Esta Mac libera { $size }. La biblioteca 3D vuelve a preguntar cuando los necesita.
   *[other] Este equipo libera { $size }. La biblioteca 3D vuelve a preguntar cuando los necesita.
}
# The button beside the message of a file of the app that does not parse: the settings or
# the stored key of the server under the line "Network" (SettingsMacsDamaged.dc.html,
# SettingsMacsKeyDamaged.dc.html), or access.json in the group "Command line"
# (SettingsLibrariesCommandLineDamaged.dc.html). It opens an alert that says what goes.
settings-reset = Restablecer…
# The button of the alerts of "Reset…". The file goes aside, and the app starts again with a
# new one.
settings-state-reset = Restablecer
# The alert of "Reset…" of the settings of the server (SettingsMacsResetSettings.dc.html). The
# settings file goes aside under a new name, and the server gets the default settings.
settings-state-reset-server-settings-title = ¿Restablecer los ajustes del servidor de { -brand-name }?
settings-state-reset-server-settings = El servidor de { -brand-name } recibe los ajustes predeterminados: está desactivado, y otros dispositivos no pueden conectarse hasta que lo actives. Los dispositivos vinculados y las apps de lectura se mantienen. { -brand-name } conserva el archivo anterior con un nombre nuevo en la misma carpeta.
# The alert of "Reset…" of the stored key of the server (SettingsMacsResetKey.dc.html). The
# server gets a new key, so each paired device refuses it until it pairs again. The reader
# apps sign in with a password, not with the key.
settings-state-reset-server-key-title = ¿Restablecer la clave de este servidor?
settings-state-reset-server-key = { $system ->
    [mac] { -brand-name } crea una clave nueva para esta Mac. Después, cada dispositivo vinculado rechaza esta Mac: en cada uno, elige Olvidar y vuelve a vincularlo. Las apps de lectura se mantienen. { -brand-name } conserva la clave anterior con un nombre nuevo.
   *[other] { -brand-name } crea una clave nueva para este equipo. Después, cada dispositivo vinculado rechaza este equipo: en cada uno, elige Olvidar y vuelve a vincularlo. Las apps de lectura se mantienen. { -brand-name } conserva la clave anterior con un nombre nuevo.
}
# The alert of "Reset…" of access.json (SettingsLibrariesCommandLineReset.dc.html). The file
# keeps the access to the folders and the e-readers that the user selected in the App Sandbox.
settings-state-reset-folder-access-title = ¿Restablecer el acceso a tus carpetas?
settings-state-reset-folder-access = { -brand-name } olvida las carpetas, las bibliotecas de calibre y los lectores electrónicos a los que permitiste el acceso. Vuelve a seleccionar cada uno cuando { -brand-name } lo pida. { -brand-name } conserva el archivo anterior con un nombre nuevo en la misma carpeta.
# The title of the alert of "Delete…" of a library (SettingsLibrariesDelete.dc.html).
settings-state-delete-library-title = ¿Eliminar “{ $name }”?
# The text of the alert "Delete “Kids”?": $books is "58 books" (format-books), and
# $size is the size of the library ("1.2 GB"). "every device" is each device that shows the
# libraries of this server.
settings-state-delete-library-books = { $count ->
    [one] Se elimina definitivamente { $books }, con sus resaltados, sus notas y su progreso, en todos los dispositivos. Esto libera { $size }. Esta acción no se puede deshacer.
    [many] Se eliminan definitivamente sus { $books }, con sus resaltados, sus notas y su progreso, en todos los dispositivos. Esto libera { $size }. Esta acción no se puede deshacer.
   *[other] Se eliminan definitivamente sus { $books }, con sus resaltados, sus notas y su progreso, en todos los dispositivos. Esto libera { $size }. Esta acción no se puede deshacer.
}
# The spoken name of the grip of a library in Settings › Libraries: a drag of the grip, or
# the up and down arrow keys, moves the library in the list.
settings-state-move-library = Mover { $name }

### The texts of crates/ryn-view/src/settings/devices.rs with an argument.

# The second line of "Your access": "Set on Sid’s iMac".
settings-devices-set-on = Establecido en { $name }
# The line under the address while the other device does not know this computer.
settings-devices-found = { $system ->
    [mac] Se encontró { $name }. Primero tiene que conocer esta Mac.
   *[other] Se encontró { $name }. Primero tiene que conocer este equipo.
}
settings-devices-forget-device = Olvidar { $name }…
settings-devices-ask-to-pair = { $system ->
    [mac] Solicitar a { $name } que permita el acceso de esta Mac en su lugar
   *[other] Solicitar a { $name } que permita el acceso de este equipo en su lugar
}
settings-devices-waiting-for = Esperando a { $name }
settings-devices-unreachable-at = No se puede contactar · { $address }
settings-devices-connected-at = Conectado · { $address }
settings-devices-asked = Solicitud enviada a { $name }: { $access }. La respuesta se da en ese dispositivo.
settings-devices-offline-note = Activa “Disponible sin conexión” en el menú … de un libro. El progreso, los resaltados y las notas que hagas sin conexión se envían a { $name } cuando vuelva a estar disponible.
# The text after the bold name in the row of an access request, with a no-break space:
# "asks for Admin access".
settings-devices-asks-for = { "\u00A0" }solicita { $access }
# The second line of the row of an access request: "Read now · 5 min ago".
settings-devices-access-request = Ahora: { $level } · { $when }
settings-devices-paired = Se vinculó { $name }.
# What a screen reader hears of the row of a request to pair: "Sid’s MacBook Air asks to
# connect. Just now." The time is settings-state-just-now or a time ago.
settings-devices-request-row-spoken = { $name } solicita conectarse. { $when }.
# The description of Allow of a request to pair, for a screen reader: "Pairing number 731
# 054. Allow only if Sid’s MacBook Air shows the same number." The check is
# server-same-number.
settings-devices-allow-request-spoken = Número de vinculación { $number }. { $check }
# What a screen reader hears of the row of an access request: "Sid’s iPad asks for Admin
# access. 5 min ago. Its access now: Read." The access is server-access, the time is
# settings-state-just-now or a time ago, and the level is a name of server-level-*.
settings-devices-access-request-row-spoken = { $name } solicita { $access }. { $when }. Su acceso ahora: { $level }.
# What a screen reader hears of "Your access": "Your access: Read. Read, keep your place,
# highlight, keep books offline and sync a Kobo." The level is a name of server-level-*,
# and the rest is a text of server-your-access-*.
settings-devices-your-access-spoken = Tu acceso: { $level }. { $allows }
# What a screen reader hears after Allow or Deny of a request. The access is server-access:
# "Sid’s MacBook Air is paired, with Read access."
settings-devices-answer-paired-spoken = Se vinculó { $name }, con { $access }.
settings-devices-answer-not-paired-spoken = No se vinculó { $name }.
# After Allow of an access request: "Sid’s iPad now has Admin access."
settings-devices-answer-access-spoken = { $name } ahora tiene { $access }.
# After Deny of an access request: "Sid’s iPad keeps Read access."
settings-devices-answer-access-kept-spoken = { $name } conserva el { $access }.
