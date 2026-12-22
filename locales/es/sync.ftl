## Sync: crates/ryn-ui/src/sync/, crates/ryn-view/src/sync/, the words of the sync of
## crates/ryn-api/src/device_sync.rs and devices.rs, and the boards Sync*.dc.html of
## design/quire/.

### The fields and the changes of a sync (crates/ryn-api/src/device_sync.rs).

# The fields of a book that a sync carries.
sync-field-status = Estado
sync-field-progress = Progreso
sync-field-rating = Valoración
# "Time read" is how long the reader read the book, a duration: "7 h 40 min".
sync-field-time-read = Tiempo de lectura
# What a row of the preview does.
sync-action-add = Agregar
sync-action-update = Actualizar
sync-action-delete = Eliminar
sync-action-keep = Conservar
sync-action-set = Establecer
# The kind of a change in the review sheet: "Update · Progress".
sync-change-add = Agregar
sync-change-update = Actualizar
sync-change-delete = Eliminar
sync-change-keep = Conservar
# The thing that a change changes: "Add · Note".
sync-item-note = Nota
sync-item-highlight = Resaltado
sync-item-colour = Color
sync-item-date = Fecha
sync-item-word = Palabra
sync-item-shelf = Estante

### The devices (crates/ryn-api/src/devices.rs).

# The parts of e-reader support that a device can lack, in the list of the Sync screen.
sync-feature-model = Modelo
sync-feature-firmware = Versión del firmware
sync-feature-progress = Progreso
sync-feature-status = Estado de lectura
sync-feature-rating = Valoración
sync-feature-time-read = Tiempo de lectura
sync-feature-progress-to-device = Progreso al dispositivo
sync-feature-reading-to-device = Estado de lectura, valoración y tiempo de lectura al dispositivo
sync-feature-highlight-colours = Colores de resaltado
sync-feature-highlight-deletions = Resaltados eliminados
sync-feature-highlights-to-device = Resaltados y notas al dispositivo
sync-feature-my-words = Mis palabras
sync-feature-my-words-to-device = Mis palabras al dispositivo
sync-feature-collections = Estantes como colecciones
sync-feature-collections-to-device = Estantes al dispositivo
# The title of a sync in the history.
sync-record-from-device = Dispositivo → { -brand-name }
sync-record-to-device = { -brand-name } → Dispositivo
sync-record-service = { -brand-name } ⇄ { $name }
# The format of a file on the device that is not a known book format.
sync-file-other = Archivo
# What a direction of a sync carries, in a list: "Bring progress, highlights and notes from
# the Kobo into the library."
sync-carries-progress = el progreso
sync-carries-highlights = los resaltados
sync-carries-notes = las notas
sync-carries-status = el estado
sync-carries-rating = la valoración
# How long the reader read the book.
sync-carries-time-read = el tiempo de lectura
sync-carries-shelves = los estantes
sync-carries-my-words = Mis palabras

### The rules of the screen: crates/ryn-view/src/sync/mod.rs.

sync-rules-device-app = Dispositivo → { -brand-name }
sync-rules-app-device = { -brand-name } → Dispositivo
sync-rules-kindle = Kindle
sync-rules-tolino = Tolino
sync-rules-review-again = Volver a revisar
sync-rules-review = Revisar
sync-rules-counted-again-after-last-sync = Cambios contados de nuevo tras la última sincronización.
sync-rules-connected = Conectado
sync-rules-app-can-see-model-books = { -brand-name } puede ver el modelo y tus libros cuando le des acceso.
sync-rules-not-yet-added-by-device = el dispositivo aún no lo agregó
sync-rules-not-opened = sin abrir
sync-rules-on-the-sd-card = en la tarjeta SD
# What a reading service syncs. "dates read" are the dates when the reader read each book.
sync-rules-shelves-ratings-reviews-progress-dates = Estantes, valoraciones, reseñas y fechas de lectura
sync-rules-convert-epub-kepub-when-sending = Convertir EPUB a KEPUB al enviar
sync-rules-kobos-own-format-better-page = El formato propio de Kobo: mejores números de página y estadísticas de lectura. El texto no cambia.
# A switch of a Kindle: on, the app sends books with the content type of a personal
# document, and the Kindle lists them under "Documents".
sync-rules-send-as-personal-documents = Enviar los libros como documentos personales
# The hint of the switch sync-rules-send-as-personal-documents. "Documents" and "Books" are
# the names of two lists of the Kindle.
sync-rules-kindle-lists-them-under-documents = El Kindle los muestra en Documentos, no en Libros.
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-rules-keep-finished-books = Conservar los libros terminados
sync-rules-device-app-leaves-out-status = Dispositivo → { -brand-name } no cambia el estado, el progreso ni el tiempo de lectura de un libro leído al 100 % en { -brand-name }.
sync-rules-merge-highlights-notes-words = Combinar resaltados, notas y palabras
# The hint of the switch sync-rules-merge-highlights-notes-words. "Off" is the state of that
# switch, and "them" are the highlights, notes and words.
sync-rules-off-replaces-them-so-each = Si está desactivado, los reemplaza, y cada libro del destino queda exactamente igual que en el origen.
# The line of a row of a reading service (for example Goodreads) while the user connects its
# account, and the line if its account is not connected.
sync-rules-allow-access-browser-then-finish = Permite el acceso en el navegador y luego termina de conectar.
sync-rules-not-connected = No conectado
# A reading service that needs a developer key and has none (`SyncServiceNoKey.dc.html`).
sync-rules-needs-developer-key = Necesita una clave de desarrollador · Ajustes › Servicios de lectura
sync-rules-connected-needs-access = Conectado · necesita acceso
sync-rules-connected-up-to-date = Conectado · actualizado
# The line of the device card of an MTP device that Readwyn cannot read now
# (SyncMtpBusy.dc.html, SyncMtpHeld.dc.html).
sync-rules-connected-busy = Conectado · ocupado
sync-rules-connected-in-use = Conectado · en uso
sync-rules-connected-no-permission = Conectado · sin permiso
sync-rules-connect-kobo-kindle-usb-cable = Conecta un Kobo o un Kindle con un cable USB
sync-rules-in-app = en { -brand-name }
sync-rules-on-the-device = en el dispositivo
# The old value in a row of the review sheet if the field had no value: a status, a
# progress, a rating, or the date of a highlight.
sync-rules-none = Ninguno
sync-rules-no-note = Sin nota
sync-rules-a-shelf-in-app = un estante en { -brand-name }
sync-rules-not-device-replacing-deletes-here = No está en el dispositivo. Al reemplazar, se elimina aquí.
# The summary of a book in the review sheet if none of its changes is ticked:
# "7 changes · not ticked".
sync-rules-not-ticked = sin marcar

### The state of the screen: crates/ryn-view/src/sync/state.rs.

# The toasts of a reading service: its account is connected, the user must allow access in
# the browser (Finish connecting is the button sync-finish-connecting), and its account is
# disconnected.
sync-state-connected = Conectado.
sync-state-allow-access-browser-then-click = Permite el acceso en el navegador y luego haz clic en Terminar de conectar.
sync-state-disconnected = Desconectado.
sync-state-apply = Aplicar

### The actions: crates/ryn-view/src/sync/actions.rs.


### The screen Sync (Sync*.dc.html): crates/ryn-ui/src/sync/screen.rs.

# The title of the screen (a noun, not the verb).
sync-screen-sync = Sincronización
sync-screen-eject-device = Expulsar dispositivo
sync-screen-no-device-connected = Ningún dispositivo conectado
sync-screen-connect-kobo-kindle-sync-reads = Conecta tu Kobo o tu Kindle con un cable USB. En un Kobo, toca Conectar en su pantalla. Una sincronización solo lee el dispositivo hasta que la revises.
sync-screen-options = Opciones
sync-screen-your-devices = Tus lectores electrónicos
sync-screen-finder-window-opens-at-device = Se abre una ventana del Finder en el dispositivo. Haz clic en Permitir.
sync-screen-choose-what-to-sync = Elegir qué sincronizar
sync-screen-run-either-direction-first-only = Ejecuta primero cualquiera de los dos sentidos, o solo uno. Ves cada cambio antes de que se escriba nada.
sync-screen-where-two-differ-target-takes = Donde los dos difieren, el destino toma el valor del origen.
sync-screen-so-order-matters-after-you = Por eso el orden importa: después de aplicar un sentido, el otro vuelve a contar sus cambios.
sync-screen-up-to-date = Actualizado
# A direction card while no book of the library is on the device and there is nothing to sync
# (SyncNoneShared.dc.html).
sync-screen-none-shared = Todavía no hay ningún libro en ambos lados
# The notice under the two cards then: a sync copies no books, so the user sends one first.
# $maker is "Kobo", "Kindle", or sync-device, and $button is library-send-to or
# library-send-to-device, the button over a cover.
sync-screen-send-a-book-first = Primero envía un libro al { $maker }
sync-screen-how-to-send = Una sincronización no copia libros. En la biblioteca, pon el puntero sobre una portada y haz clic en “{ $button }”.
# The button of the notice: it shows the library.
sync-screen-open-library = Abrir la biblioteca
# A direction card of a device that takes nothing in that direction.
sync-screen-no-changes = Sin cambios
sync-screen-counting-changes = Contando los cambios…
sync-screen-hide = Ocultar
sync-screen-show = Mostrar
# Send to device and Remove from device write to the device: only a sync never adds or
# removes books there.
sync-screen-sync-never-adds-or-removes = { $count ->
    [one] La sincronización lo omite. Una sincronización nunca agrega ni quita libros del dispositivo: envía o quita un libro desde su ficha.
    [many] La sincronización los omite. Una sincronización nunca agrega ni quita libros del dispositivo: envía o quita un libro desde su ficha.
   *[other] La sincronización los omite. Una sincronización nunca agrega ni quita libros del dispositivo: envía o quita un libro desde su ficha.
}
sync-screen-keep-one-app-add-its = Para conservar uno en { -brand-name }, agrega su archivo con Agregar libros. Así, la siguiente sincronización lo incluye.
sync-screen-app-leaves-these-out-every = { -brand-name } los excluye de cada sincronización con este dispositivo.
sync-screen-options-for-this-device = Opciones de este dispositivo
# The line under sync-screen-options-for-this-device while the device has not synced yet: its
# switches then change the defaults of the tab Settings › E-readers.
sync-screen-options-before-first-sync = Hasta la primera sincronización o el primer envío de este dispositivo, estos interruptores cambian los valores predeterminados de Ajustes › Lectores electrónicos, para cada lector electrónico sin opciones propias.
sync-screen-reading-services = Servicios de lectura
# The button of a row of a reading service: an alert asks before it disconnects the account.
sync-screen-disconnect = Desconectar…
# The button of the alert of sync-screen-disconnect that keeps the account connected, and
# the button after the field of the name of the device that keeps the old name.
sync-screen-cancel = Cancelar
sync-screen-recent-syncs = Sincronizaciones recientes
sync-screen-wait = Esperar
sync-screen-stop-and-eject = Detener y expulsar
sync-screen-wait-sync-finish-before-you = Espera a que termine la sincronización antes de desenchufarlo, o el dispositivo puede perder sus resaltados.
sync-screen-ejecting-the-device = Expulsando el dispositivo
sync-screen-allow = Permitir
# The button at the right of the device box (SyncRename.dc.html): it opens the field of the
# name of the device. A screen reader hears sync-screen-rename-spoken: "Rename Kobo Clara 2E…".
sync-screen-rename = Cambiar nombre…
sync-screen-rename-spoken = Cambiar el nombre de { $device }…
# The name of the field of the name of the device, for a screen reader.
sync-screen-device-name = Nombre del dispositivo
# The buttons after the field of the name of the device: sync-screen-save, then
# sync-screen-cancel.
sync-screen-save = Guardar

### The review sheet (SyncReview*.dc.html): crates/ryn-ui/src/sync/review.rs.

sync-review-merge-highlights-notes-words-instead = Combinar resaltados, notas y palabras
# A switch: a book that the library shows as 100% read stays finished, also if the device opened
# it again. "Keep" does not mean that the book stays on the device.
sync-review-keep-finished-books = Conservar los libros terminados
sync-review-review-the-sync = Revisar la sincronización
sync-review-nothing-change-device-app-agree = Nada que cambiar: el dispositivo y { -brand-name } coinciden.
sync-review-left-out = Excluidos

### The notice of a sync: crates/ryn-ui/src/sync/notice.rs.

sync-notice-experimental = Experimental

### The actions of the screen: crates/ryn-ui/src/sync/actions.rs.

sync-ui-actions-reading-the-device = Leyendo el dispositivo
sync-ui-actions-syncing = Sincronizando
# The status while the app finishes the connection to the account of a reading service.
sync-ui-actions-connecting = Conectando

### The texts of crates/ryn-view/src/sync/ with an argument. $maker is the maker of the
### device ("Kobo", "Kindle") or sync-device.

# The maker of a device without a model name: "this device".
sync-device = dispositivo
sync-not-available = No disponible en este { $maker }
# The same text for a device without a model name: "this device" (sync-device).
sync-not-available-device = No disponible en este dispositivo
# The title of the panel of an MTP device that Readwyn cannot read now. $maker is
# "Kindle" or "Tolino". The panel shows the steps under it, and the button "Try again".
sync-blocked-busy = El { $maker } está ocupado
sync-blocked-held = Otro programa está usando el { $maker }
sync-blocked-no-permission = { -brand-name } no puede abrir el { $maker }
sync-try-again = Reintentar
sync-changes = { $count ->
    [one] 1 cambio
    [many] { $count } de cambios
   *[other] { $count } cambios
}
sync-in-books = { $count ->
    [one] en 1 libro
    [many] en { $count } de libros
   *[other] en { $count } libros
}
# The count of a direction card: $changes is sync-changes, which the card shows in bold,
# and $books is sync-in-books.
sync-direction-count = { $changes } { $books }
sync-review-changes = Revisar { $changes }
# The text of a direction card after the other direction applied: $books names the books.
sync-counted-again-one = Cambios contados de nuevo tras la última sincronización: { $books } ya no retrocede.
sync-counted-again-many = Cambios contados de nuevo tras la última sincronización: { $books } ya no retroceden.
sync-nothing-goes = No se envía nada de la biblioteca a este { $maker }. La lista de abajo indica por qué.
# The same text for a device without a model name.
sync-nothing-goes-device = No se envía nada de la biblioteca a este dispositivo. La lista de abajo indica por qué.
# The text of the card Readwyn → Device of an Android Tolino (SyncAndroidTolino.dc.html).
sync-tolino-send-books = Envía y quita libros desde su ficha: EPUB, PDF y TXT van a la carpeta Books, y un libro de un estante, a una carpeta del estante. No se envía nada más a este Tolino. La lista de abajo indica por qué.
# The last item of a list after the others: "progress, highlights and notes".
sync-list-and = { $rest } y { $last }
# $library is the name of the open library.
sync-bring = Trae { $list } del { $maker } a { $library }.
sync-send = Envía { $list } de { $library } al { $maker }.
# The text of the card Readwyn → Device while the device has not added the books that it got
# (core-sync-kobo-adding-files).
sync-device-adding = El { $maker } agrega los libros enviados cuando lo expulsas. Expúlsalo, deja que termine y vuelve a conectarlo para enviar estos cambios.
# The text of a direction card after it applied: "Applied 7 changes 2 min ago."
sync-applied-ago = Aplicado { $when }: { $changes }.
sync-applied-unticked = { $applied } Sin marcar: { $count }.
# The facts of the device box.
sync-books-on-device = { $count ->
    [one] 1 libro en el dispositivo
    [many] { $count } de libros en el dispositivo
   *[other] { $count } libros en el dispositivo
}
# The library books on the device that the device adds only after the eject.
sync-waiting-for-eject = { $count ->
    [one] 1 enviado, se agrega al expulsar
    [many] { $count } enviados, se agregan al expulsar
   *[other] { $count } enviados, se agregan al expulsar
}
# A line of the device card of the sidebar after books were sent, until the eject
# (LibraryDeviceHints.dc.html).
sync-eject-to-add = { $count ->
    [one] Expulsa para agregar 1 libro
    [many] Expulsa para agregar { $count } de libros
   *[other] Expulsa para agregar { $count } libros
}
# A line of the device card of the sidebar while more e-readers than the one of the card are
# connected (LibraryDeviceHints.dc.html).
sync-more-devices = { $count ->
    [one] Hay 1 lector electrónico más conectado
    [many] Hay { $count } de lectores electrónicos más conectados
   *[other] Hay { $count } lectores electrónicos más conectados
}
# The device card for a screen reader: its line, then sync-eject-to-add or sync-more-devices,
# "Connected. Eject to add 1 book".
sync-card-with-hint = { $line }. { $hint }
sync-free = { $size } libres
sync-firmware = firmware { $version }
sync-since = se sincroniza desde el { $date }
# The books that a known device synced with the libraries, in "Your devices" and in Settings ›
# E-readers: "31 books synced". Not the books on the device.
sync-books-synced = { $count ->
    [one] 1 libro sincronizado
    [many] { $count } de libros sincronizados
   *[other] { $count } libros sincronizados
}
# The second line of "Sync" in the menu of the device card of the sidebar
# (LibraryDeviceMenu.dc.html): $changes is sync-changes, the changes of both directions.
sync-menu-sync-changes = Elegir qué sincronizar · { $changes }
sync-menu-sync-up-to-date = Elegir qué sincronizar · actualizado
sync-connected-over = Conectado por { $connection }
# $connection of sync-connected-over for a Kindle of 2024 and later, which shows its files
# over MTP on USB: the names of the protocols. Write the brackets as the language writes
# them around a Latin word.
sync-connection-mtp = USB (MTP)
# The count of the books that only the device has: $books of sync-device-only-line.
sync-books = { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
}
# The open library in a sentence of the Sync screen when no library is open.
sync-this-library = esta biblioteca
# The line of the books that only the device has: $books is sync-books, which the
# Sync screen shows in bold.
sync-device-only-line = { $count ->
    [one] { $books } en { $device } no está en { $library }
    [many] { $books } en { $device } no están en { $library }
   *[other] { $books } en { $device } no están en { $library }
}
sync-read-on-device = { $percent } leído en el dispositivo
# A time of a sync: "Today, 14:02".
sync-today-at = Hoy, { $time }
sync-yesterday-at = Ayer, { $time }
# A time of a sync in the middle of a line: "last synced today, 14:02".
sync-today-at-in-line = hoy, { $time }
sync-yesterday-at-in-line = ayer, { $time }
# A time on a day before yesterday: "3 Dec, 20:19". "date" is the short date of the day,
# with the year if it is not this year.
sync-date-at = { $date }, { $time }
sync-today = hoy
sync-yesterday = ayer
sync-last-synced = última sincronización: { $when }
sync-service-line = { $what } · última sincronización: { $when }
# The button of a row of a reading service while the user connects its account, and before.
# $name is the service, for example Goodreads.
sync-finish-connecting = Terminar de conectar { $name }
sync-connect = Conectar { $name }
# The button of a reading service without a developer key: it opens Settings › Reading
# services (`SyncServiceNoKey.dc.html`).
sync-add-key = Agregar clave…
# The result of a sync in the list of recent syncs.
sync-applied = Aplicado: { $changes }
sync-applied-left-out = Aplicado: { $changes } · excluidos: { $left_out }
sync-books-changed = { $count ->
    [one] 1 libro cambiado
    [many] { $count } de libros cambiados
   *[other] { $count } libros cambiados
}
sync-connected-changes = Conectado · { $changes } por revisar
# The line of the device card for a screen reader, with the changes of each direction:
# "Connected · 4 changes from the Kindle, 1 change to the Kindle". $changes is
# sync-changes-from-maker, sync-changes-to-maker, or sync-changes-both-directions.
sync-connected-changes-spoken = Conectado · { $changes }
# The changes of each direction in the line of the device card for a screen reader. $maker
# is "Kobo", "Kindle", or sync-device.
sync-changes-from-maker = { $count ->
    [one] 1 cambio del { $maker }
    [many] { $count } de cambios del { $maker }
   *[other] { $count } cambios del { $maker }
}
sync-changes-to-maker = { $count ->
    [one] 1 cambio al { $maker }
    [many] { $count } de cambios al { $maker }
   *[other] { $count } cambios al { $maker }
}
# Both directions: $from is sync-changes-from-maker, and $to is sync-changes-to-maker.
sync-changes-both-directions = { $from }, { $to }
# The line of the sidebar card while the device is up to date and has books that the open
# library does not have.
sync-connected-not-in-library = { $count ->
    [one] Conectado · 1 libro que no está en esta biblioteca
    [many] Conectado · { $count } de libros que no están en esta biblioteca
   *[other] Conectado · { $count } libros que no están en esta biblioteca
}
# The line of the sidebar without a device: "Last: Kobo Clara, 2 h ago".
sync-last = Última vez: { $name }, { $when }
# The rows of the review. $place is sync-rules-in-app or sync-rules-on-the-device.
sync-word-stays = “{ $word }” sigue { $place }; al combinar no se elimina nada.
sync-on-maker = en el { $maker }
sync-shelf-stays = El libro sigue en “{ $shelf }” { $place }; al combinar no se elimina nada.
# The tail of a shelf row that the sync deletes, after the name of the shelf. Here $place
# is sync-rules-a-shelf-in-app or sync-collection-on: the book leaves that shelf or
# collection.
sync-book-leaves = el libro sale de { $place }
sync-collection-on = una colección en el { $maker }
sync-moves-back = El { $maker } va por delante. Esto lo hace retroceder hasta { $to }. Ejecuta primero Dispositivo → { -brand-name } para conservar { $keep }.
sync-here = aquí
# After the values of a row: "· changed here later, on 9 Oct".
sync-changed-later = · cambiado { $side } más tarde
sync-changed-later-on = · cambiado { $side } más tarde, el { $date }
sync-not-in-app = No está en { -brand-name }. Al reemplazar, se elimina del { $maker }.
sync-highlight-stays = Sigue { $place }; al combinar no se elimina nada.
# The summary of a book in the review sheet: "7 changes · 3 ticked · 2 kept". $on counts
# the ticked changes, and $kept counts the rows that a merge keeps (words, highlights, and
# shelves). The review of a sync with a reading service uses it too: "2 changes · 1 ticked".
sync-ticked = marcados: { $on }
sync-kept = conservados al combinar: { $kept }
sync-ticked-of = { $on } de { $all ->
    [one] 1 cambio marcado
    [many] { $all } de cambios marcados
   *[other] { $all } cambios marcados
}
sync-left-out-word = Palabra · “{ $word }”
sync-left-out-highlight = Resaltado · { $title }
sync-left-out-shelf = Estante · “{ $shelf }”
# The toast after a sync: "Applied 7 changes to Kobo Clara 2E. The device database is
# backed up."
sync-applied-from = Aplicado desde { $device }: { $changes }.
sync-applied-to = Aplicado en { $device }: { $changes }.
sync-backed-up-kobo = Se hizo una copia de seguridad de la base de datos del dispositivo.
sync-backed-up-kindle = Se hizo una copia de seguridad de los archivos del Kindle.
sync-review-subtitle = { $device } · marca lo que quieres cambiar. No se escribe nada hasta que apliques los cambios.
sync-quote-note = Nota: “{ $note }”
sync-still-writing = { -brand-name } aún está escribiendo en el { $maker }
sync-state-sent-received = Libros enviados: { $sent }; libros recibidos: { $received }.
# The end of the toast of a sync with a reading service that left books out. $first is
# core-service-book-error of the first book: "Middlemarch: Goodreads could not answer now.
# Try again later."
sync-state-errors = { $count ->
    [one] 1 libro no se sincronizó. { $first }
    [many] { $count } de libros no se sincronizaron. El primero: { $first }
   *[other] { $count } libros no se sincronizaron. El primero: { $first }
}
sync-state-ejected = Expulsado: { $name }. Ya puedes desenchufarlo.
sync-state-apply-changes = { $count ->
    [one] Aplicar 1 cambio
    [many] Aplicar { $count } de cambios
   *[other] Aplicar { $count } cambios
}
# The error if the user selects a folder of the device, not the device.
sync-actions-select-itself = Selecciona directamente { $name }.
# The words after "Left out" in the review sheet, with a no-break space.
sync-review-dont-sync = { "\u00A0" }· no se sincronizan
# The access to a device in the App Sandbox (the board ImportSandbox.dc.html).
sync-screen-give-access = Dar a { -brand-name } acceso a { $name }
sync-screen-pick-once = macOS te pide que elijas el dispositivo una vez. { -brand-name } lo recuerda, así que no volverás a ver esto con este { $maker }.
# The same text for a device without a model name.
sync-screen-pick-once-device = macOS te pide que elijas el dispositivo una vez. { -brand-name } lo recuerda, así que no volverás a ver esto con este dispositivo.
sync-screen-select = Seleccionar { $name }…
# What a screen reader hears after "Eject device": the device of the device box.
sync-device-spoken = { $name }, { $connection }.
sync-device-spoken-facts = { $name }, { $connection }. { $facts }.
# What a screen reader hears after the button of a direction card: its state and its text.
sync-direction-spoken-done = Actualizado. { $text }
# The same button while no book of the library is on the device: sync-screen-none-shared.
sync-direction-spoken-none-shared = Todavía no hay ningún libro en ambos lados. { $text }
sync-direction-spoken-count = { $changes } { $books }. { $text }
sync-direction-spoken-counting = Contando los cambios. { $text }
# A direction that carries nothing to the device: "No changes", and why.
sync-direction-spoken-nothing = Sin cambios. { $text }
# The name of a tab of the review for a screen reader: "Device → Readwyn, 245 changes".
sync-review-tab-spoken = { $direction }, { $changes }
# What a screen reader hears after "Show" and "Hide" of the books that only the device has.
sync-device-only-spoken = { $count ->
    [one] 1 libro en { $device } no está en esta biblioteca
    [many] { $count } de libros en { $device } no están en esta biblioteca
   *[other] { $count } libros en { $device } no están en esta biblioteca
}
# The lines of the review for a screen reader: the list of the lines, the head of a book
# ("Middlemarch, 2 changes · 1 kept"), and a change ("Progress, changed: 18% to 22%").
sync-review-lines = Cambios
sync-review-book-spoken = { $title }, { $summary }
sync-review-change-spoken = { $label }: { $content }
sync-review-change-spoken-hint = { $label }: { $content }. { $hint }
sync-review-values-spoken = de { $old } a { $new }
# The field and the kind of a change for a screen reader, in place of the verb and the
# middle dot of the sheet ("Add · Progress"): "Progress, new". $field is the field as the
# sheet shows it: sync-field-* or sync-item-*. "new": the target does not have it yet;
# "changed": the target has another value; "to delete": the apply deletes it from the
# target; "kept": merging keeps it on the target.
sync-review-change-new-spoken = { $field }, se agrega
sync-review-change-changed-spoken = { $field }, cambia
sync-review-change-deleted-spoken = { $field }, se elimina
sync-review-change-kept-spoken = { $field }, se conserva
# A page in a value of the review for a screen reader: "~p. 196" of the sheet is "about
# page 196", and "p. 12" is "page 12".
sync-review-page-estimated-spoken = aproximadamente página { $page }
sync-review-page-spoken = página { $page }
sync-review-quote-spoken = { $text }. { $note }
# The same when $text ends a sentence: no second full stop.
sync-review-quote-spoken-ended = { $text } { $note }
sync-review-shelf-spoken = { $name }, { $tail }
sync-review-stars-spoken = { $count ->
    [one] 1 estrella
    [many] { $count } de estrellas
   *[other] { $count } estrellas
}
# The date of the first sync with the device, for a screen reader after "Eject device": the
# drawn line says "syncing since 2 Dec 2026", which sounded like a sync that still runs.
sync-since-spoken = sincronizado con { -brand-name } desde el { $date }
# What a screen reader hears after the merge option: what On and Off do. On the Sync screen
# the option acts on both directions; in the review, on the direction of the review.
# $maker is the kind of the device: "Kobo", "Kindle".
sync-merge-spoken = Si está activado, conserva los resaltados, las notas y las palabras que solo tiene el lado que recibe. Si está desactivado, los reemplaza, de modo que cada libro queda igual en la biblioteca y en el { $maker }.
sync-merge-spoken-from-device = Si está activado, conserva los resaltados, las notas y las palabras que solo tiene la biblioteca. Si está desactivado, los reemplaza, de modo que cada libro de la biblioteca queda exactamente igual que en el { $maker }.
sync-merge-spoken-to-device = Si está activado, conserva los resaltados, las notas y las palabras que solo tiene el { $maker }. Si está desactivado, los reemplaza, de modo que cada libro del { $maker } queda exactamente igual que en la biblioteca.
# What a screen reader hears after "Keep finished books", on the Sync screen and in the
# review: what On and Off do. $maker is the kind of the device: "Kobo", "Kindle".
sync-keep-finished-spoken = Si está activado, los libros leídos al 100 % en la biblioteca siguen terminados: una sincronización desde el { $maker } excluye su estado, su progreso y su tiempo de lectura. Si está desactivado, toma esos datos del { $maker }, también para un libro terminado.
# The books that only the device has, as a list for a screen reader after "Hide": the name
# of the list, and each book with its author and its facts, "Silas Marner, by George
# Eliot. EPUB, 2.0 MB, not opened". $facts are the facts of the screen with commas.
sync-device-only-list = Libros que no están en esta biblioteca
sync-device-book-spoken = { $title }, de { $author }. { $facts }
sync-device-book-spoken-no-author = { $title }. { $facts }
# The line of a book of the review for a screen reader, with the kinds of its changes: "A
# Little Life, 17 changes: progress, 9 highlights, 6 notes". $summary is the drawn count,
# and $kinds a list of the sync-review-kind-* texts.
sync-review-book-kinds-spoken = { $title }, { $summary }: { $kinds }
# The kinds of the changes of a book, with their count, in the list of
# sync-review-book-kinds-spoken. A field that changes once has no count: "progress".
sync-review-kind-status = { $count ->
    [one] estado
    [many] { $count } de cambios del estado
   *[other] { $count } cambios del estado
}
sync-review-kind-progress = { $count ->
    [one] progreso
    [many] { $count } de cambios del progreso
   *[other] { $count } cambios del progreso
}
sync-review-kind-rating = { $count ->
    [one] valoración
    [many] { $count } de cambios de la valoración
   *[other] { $count } cambios de la valoración
}
sync-review-kind-time-read = { $count ->
    [one] tiempo de lectura
    [many] { $count } de cambios del tiempo de lectura
   *[other] { $count } cambios del tiempo de lectura
}
sync-review-kind-highlight = { $count ->
    [one] 1 resaltado
    [many] { $count } de resaltados
   *[other] { $count } resaltados
}
sync-review-kind-note = { $count ->
    [one] 1 nota
    [many] { $count } de notas
   *[other] { $count } notas
}
sync-review-kind-colour = { $count ->
    [one] 1 color
    [many] { $count } de colores
   *[other] { $count } colores
}
sync-review-kind-date = { $count ->
    [one] 1 fecha
    [many] { $count } de fechas
   *[other] { $count } fechas
}
sync-review-kind-word = { $count ->
    [one] 1 palabra
    [many] { $count } de palabras
   *[other] { $count } palabras
}
sync-review-kind-shelf = { $count ->
    [one] 1 estante
    [many] { $count } de estantes
   *[other] { $count } estantes
}
# The review of a sync with a reading service (the boards SyncServiceReview.dc.html,
# SyncServiceReviewFrom.dc.html, SyncServiceReviewFetching.dc.html,
# SyncServiceReviewNone.dc.html, and SyncServiceReviewNoneLeftOut.dc.html). $service is the
# name of the service, for example "Goodreads".
sync-service-review-subtitle-changes = { $service } · marca los cambios que quieres sincronizar. No se envía nada hasta que sincronices.
sync-service-review-to = { -brand-name } → { $service }
sync-service-review-from = { $service } → { -brand-name }
sync-service-review-not-on-service = Aún no está en { $service }
sync-service-review-removed-on-service = Quitado de { $service }
# $date is a short date: "20 Nov".
sync-service-review-changed-on = cambiado en { $service } el { $date }
sync-service-review-ticked-changes = { $on } de { $all ->
    [one] 1 cambio marcado
    [many] { $all } de cambios marcados
   *[other] { $all } cambios marcados
}
sync-service-review-sync-changes = { $count ->
    [one] Sincronizar 1 cambio
    [many] Sincronizar { $count } de cambios
   *[other] Sincronizar { $count } cambios
}
# The note under changes that tick together: the service changes one with the other.
sync-service-review-linked = { $service } aplica estos cambios a la vez.
# The group "Progress" of the review: the books whose progress differs from the last
# progress sent. The words after the heading, with a no-break space.
sync-service-review-progress = Progreso
sync-service-review-progress-tail = { "\u00A0" }· no forma parte de la sincronización
sync-service-review-progress-note = La sincronización no envía el progreso. Para enviar el progreso de un libro, usa “Enviar progreso a { $service }” en el menú del libro.
# A book of the group "Progress": its progress, and the last progress sent with its date
# ("28 Nov").
sync-service-review-progress-line = { $percent } % · último envío: { $last } % el { $date }
sync-service-review-progress-never = { $percent } % · nunca enviado
sync-service-review-review-date = { $service } pone a una reseña nueva o cambiada la fecha del día en que la recibe.
sync-service-review-fetching = Leyendo tus estantes de { $service }…
sync-service-review-fetching-note = { $service } acepta una solicitud por segundo, así que una biblioteca grande tarda un tiempo.
sync-service-review-nothing = Nada que sincronizar
sync-service-review-nothing-note = Tus estantes, valoraciones, reseñas y fechas de lectura son iguales en { -brand-name } y en { $service }.
sync-service-review-nothing-left-out-note = Los demás libros son iguales en { -brand-name } y en { $service }.
sync-service-review-done = Listo
# The fields of a change in the review: "Update · Rating".
sync-service-field-status = Estado
sync-service-field-shelf = Estante
sync-service-field-rating = Valoración
sync-service-field-review = Reseña
sync-service-field-spoilers = Spoilers
sync-service-field-date-read = Fecha de lectura
sync-service-spoilers-yes = Contiene spoilers
sync-service-spoilers-no = Sin spoilers
# After a sync with a reading service: the ticked books that changed after the review.
sync-state-changed-after-review = { $count ->
    [one] 1 libro cambió después de la revisión y quedó fuera: vuelve a sincronizar para verlo.
    [many] { $count } de libros cambiaron después de la revisión y quedaron fuera: vuelve a sincronizar para verlos.
   *[other] { $count } libros cambiaron después de la revisión y quedaron fuera: vuelve a sincronizar para verlos.
}
sync-service-review-sync-plain = Sincronizar
# The sheet while a sync with a reading service runs (SyncServiceSyncing.dc.html).
sync-service-syncing-title = Sincronizando con { $service }…
sync-service-syncing-changes = { $count ->
    [one] 1 cambio marcado
    [many] { $count } de cambios marcados
   *[other] { $count } cambios marcados
} · nada más cambia.
sync-service-syncing-send-take = Enviando { $sent ->
    [one] 1 libro
    [many] { $sent } de libros
   *[other] { $sent } libros
} y trayendo { $taken ->
    [one] 1 libro
    [many] { $taken } de libros
   *[other] { $taken } libros
}
sync-service-syncing-send = Enviando { $sent ->
    [one] 1 libro
    [many] { $sent } de libros
   *[other] { $sent } libros
}
sync-service-syncing-take = Trayendo { $taken ->
    [one] 1 libro
    [many] { $taken } de libros
   *[other] { $taken } libros
}
sync-service-syncing-note = { $service } acepta una solicitud por segundo, así que cada libro tarda unos segundos. Mantén la app abierta hasta que termine la sincronización.
sync-service-syncing-button = Sincronizando…
# The summary of a sync with a reading service (SyncServiceDone.dc.html).
sync-service-done-title = Sincronización con { $service } terminada
sync-service-done-counts = { $sent ->
    [one] Se envió 1 libro
    [many] Se enviaron { $sent } de libros
   *[other] Se enviaron { $sent } libros
}, { $received ->
    [one] se recibió 1 libro
    [many] se recibieron { $received } de libros
   *[other] se recibieron { $received } libros
}
sync-service-done-sent-books = { $sent ->
    [one] Se envió 1 libro
    [many] Se enviaron { $sent } de libros
   *[other] Se enviaron { $sent } libros
}
sync-service-done-received-books = { $received ->
    [one] Se recibió 1 libro
    [many] Se recibieron { $received } de libros
   *[other] Se recibieron { $received } libros
}
sync-service-done-nothing = No se envió ni se recibió nada.
sync-service-done-sent = Enviados a { $service }
sync-service-done-received = Recibidos de { $service }
# The count after a heading of the summary, with a no-break space: " · 2 books".
sync-service-done-books = { " " }· { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
}
sync-service-done-didnt-sync = { " " }· estos no se sincronizaron
sync-service-done-added = Agregado a { $service }
sync-service-left-unticked = Sin marcar. La próxima revisión lo vuelve a mostrar.
sync-service-left-changed = Cambiado después de la revisión. Vuelve a sincronizar para ver el cambio.
sync-service-left-while-syncing = Cambiado durante la sincronización. La próxima sincronización envía el cambio.
