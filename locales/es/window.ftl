## The library window: crates/ryn-ui/src/window/, the sidebar of the boards Library*.dc.html,
## and the rail of LibraryLarger175.dc.html and LibraryLarger200.dc.html of design/quire/.

# The places of the sidebar and of the rail.
window-place-library = Biblioteca
window-place-notebook = Cuaderno
window-place-stats = Estadísticas
window-place-health = Limpieza
window-place-sync = Sincronización
window-place-settings = Ajustes
# The name of a place of the sidebar and of the rail with its count, for a screen reader:
# "Library, 412 books".
window-place-library-spoken = { $count ->
    [one] Biblioteca, 1 libro
    [many] Biblioteca, { $shown } de libros
   *[other] Biblioteca, { $shown } libros
}
window-place-notebook-spoken = { $count ->
    [one] Cuaderno, 1 resaltado
    [many] Cuaderno, { $shown } de resaltados
   *[other] Cuaderno, { $shown } resaltados
}
# The name of the Notebook with its count of My Words, for a screen reader: "Notebook, 0
# highlights, 2 words". $notebook is a text of window-place-notebook-spoken. The name said
# only the highlights, and nothing on the way from the library counted My Words.
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 palabra
    [many] { $shown } de palabras
   *[other] { $shown } palabras
}
# What the Notebook holds, for a screen reader: the description of its place. Orca 46 leaves
# out a description too like the name, and "Highlights, notes and My Words" was too like
# "Notebook, 0 highlights, 0 words": keep the words of the name out of this line.
window-place-notebook-description = Mis palabras y tus notas de los libros
# The row of the sidebar in the season of year in review (LibraryYearRow.dc.html): its name
# is stats-year-title ("Your 2026 in books"). What it opens, for a screen reader.
window-place-year-review-description = Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
# The same description in a year with books finished: it names their count.
window-place-year-review-description-books = { $count ->
    [one] 1 libro terminado. Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
    [many] { $count } de libros terminados. Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
   *[other] { $count } libros terminados. Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
}
# The small line under the title of the row: the books finished in the year, and what the
# row opens.
window-year-review-line = { $count ->
    [one] 1 libro · Ver tu año
    [many] { $count } de libros · Ver tu año
   *[other] { $count } libros · Ver tu año
}
# The small line under the title of the row in a year with time read and no book finished.
window-year-review-line-see = Ver tu año
# The description of Sync in the sidebar while an e-reader is connected, for a screen reader:
# what its page holds. "Kindle: Eject device, the options of this device, and the review of
# its changes." The button said only "Sync", and the reader looked for Eject elsewhere.
window-sync-description = { $device }: Expulsar dispositivo, las opciones de este dispositivo y la revisión de sus cambios.
window-place-health-spoken = { $count ->
    [one] Limpieza, 1 resultado
    [many] Limpieza, { $shown } de resultados
   *[other] Limpieza, { $shown } resultados
}
# The button of the rail that opens the whole sidebar over the window, and the name of that
# sidebar for a screen reader.
window-show-sidebar = Mostrar barra lateral
window-sidebar = Barra lateral
# The title of a window of the app. The window draws no title bar, but the system shows the
# title in the Window menu and to a screen reader.
window-title = { -brand-name }
# The empty texts of the fields of the window (crates/ryn-ui/src/window/desk.rs).
window-search-placeholder = Buscar títulos, autores y series
# The name that a screen reader says for the search field of the window. It says the
# action, "search", also where the placeholder leaves the verb out for the width of the
# field (the search icon shows the action).
window-search-spoken = Buscar títulos, autores y series
window-shelf-name-placeholder = Nuevo estante
window-find-author-placeholder = Buscar un autor
window-find-tag-placeholder = Buscar una etiqueta
window-review-placeholder = ¿Qué te pareció el libro?
# The description of the search of the library, for a screen reader: the window opens on it,
# and nothing said that F1 says the keys of the window.
window-search-description = F1 dice las teclas de la ventana.

### The switcher of the libraries and the device card of the sidebar
### (crates/ryn-ui/src/window/sidebar.rs, the boards LibrarySwitcher.dc.html,
### LibrarySwitcherRemote.dc.html, and LibraryPairRequest.dc.html).

# The name of the switcher without a library.
window-no-library = Sin biblioteca
# The switcher for a screen reader: the library and its line, "My library, 21 books", and
# what the button does.
window-switcher-spoken = { $name }, { $line }
# The switcher while the app shows the libraries of another device, for a screen reader:
# "My library, a library of readwyn-robots, access: Read". "level" is the level of this
# device on the other one. The line of the switcher, "readwyn-robots · Read", did not say
# what the name and the word were.
window-switcher-spoken-remote = { $name }, una biblioteca de { $device }, acceso: { $level }
# The description of the switcher for a screen reader: what its menu does. It shares few
# words with the name of the switcher ("Home library, 2 books"): Orca 46 drops a
# description that is too like the name.
window-switcher-switch-or-create = Cambiar a otra o crear una nueva
# The description of the switcher while the app shows the libraries of another device:
# what the level of this device allows there. "access" is one of server-your-access-guest,
# server-your-access-read, or server-your-access-admin: "Read, keep your place, highlight,
# keep books offline and sync a Kobo." The name said only "access: Read", which sounded
# like read-only.
window-switcher-description-remote = Elegir una biblioteca. Tu acceso: { $access }
window-libraries-here = { $system ->
    [mac] Bibliotecas en esta Mac
   *[other] Bibliotecas en este equipo
}
window-create-library = Crear biblioteca…
window-import-calibre = Importar de calibre…
window-use-libraries-here = { $system ->
    [mac] Usar las bibliotecas de esta Mac
   *[other] Usar las bibliotecas de este equipo
}
window-use-libraries-other = Usar las bibliotecas de otro equipo…
# The item of the libraries menu that opens Settings › Libraries (LibrarySwitcher.dc.html).
window-manage-libraries = Administrar bibliotecas…
# The title of the device card without a device.
window-no-device = Sin dispositivo
# The buttons of a request to pair.
window-pair-deny = Denegar
window-pair-allow = Permitir
window-device-access = Dar acceso…
# The button of the device card without changes: it opens the Sync screen.
window-device-open-sync = Abrir Sincronización
window-device-review = Revisar cambios
# The "…" button of the device card, beside Review changes (LibraryDeviceMenu.dc.html): its
# tooltip, and its name for a screen reader, "More for Kobo Clara 2E".
window-device-more = Más acciones de este dispositivo
window-device-more-spoken = Más acciones de { $device }
# The first item of the menu of the device card: it opens the Sync page.
window-device-menu-sync = Sincronizar
# The eject button of the device card in the sidebar, as the screen reader speaks it and as
# its tooltip shows it: "Eject Kobo Clara 2E" (LibraryOnDevice.dc.html).
window-eject-device = Expulsar { $name }
window-importing-calibre = Importando de calibre
# The alert of a quit, or of the close of the last window, while an import from calibre runs
# in the app (QuitWhileImporting.dc.html). The text counts the books that arrived and names
# their library.
window-quit-importing-title = ¿Detener la importación de calibre y salir?
# The same question for an import from an e-reader.
window-quit-importing-device-title = ¿Detener la importación de { $device } y salir?
window-quit-importing-text = { $count ->
    [one] La importación se detiene después del libro actual. El libro que llegó se queda en “{ $library }”.
    [many] La importación se detiene después del libro actual. Los { $count } de libros que llegaron se quedan en “{ $library }”.
   *[other] La importación se detiene después del libro actual. Los { $count } libros que llegaron se quedan en “{ $library }”.
}
# The same question while several imports run (QuitWhileImportsRun.dc.html).
window-quit-imports-title = ¿Detener las importaciones y salir?
window-quit-imports-text = Cada importación se detiene después de su libro actual. Los libros que llegaron se quedan en sus bibliotecas.
window-quit-importing-keep = Seguir importando
window-quit-importing-quit = Detener y salir
# The busy line while the app waits for the import to stop before it quits.
window-quit-stopping-import = Deteniendo la importación…
window-waiting-to-send = Esperando para enviar

### The card of a guest (crates/ryn-ui/src/window/sidebar.rs, the board
### LibrarySwitcherRemote.dc.html).

window-guest-private = Lectura privada
# The badge of the card. It shows in capitals.
window-guest-badge = INVITADO
# The line of the server of a guest: "Connected to Study Mac". $name is the name of the
# server, which the card shows in bold.
window-guest-connected-line = Conectado a { $name }
window-guest-unreachable-line = No se puede contactar con { $name }
window-guest-open = Abrir y leer todos los libros
window-guest-nothing-saved = No se guarda nada: ni progreso, ni resaltados, ni valoraciones

### The toast at the foot of the window (crates/ryn-ui/src/window/toast.rs).

# The word before the text of an error.
window-toast-error = Error
window-toast-dismiss = Cerrar
# The button of a held toast that takes its change back (crates/ryn-ui/src/window/toast_stack.rs).
window-toast-undo = Deshacer
# What a screen reader hears of a held toast: its text, and that it can be undone.
# "Removed “Middlemarch”. Undo is in the toast."
window-toast-held-spoken = { $text } Deshacer está en el aviso.
# What a screen reader hears while the file chooser of the system opens: on Linux it takes
# seconds to show.
window-chooser-opens = Abriendo el selector de archivos…
# What a screen reader says of the e-reader of a button of the card: "Kobo Clara 2E, Connected over USB".
window-device-spoken = { $device }, { $line }
# The title of the library window while it shows the libraries of another computer: the
# start of the app and each return to the window say it ("Readwyn, libraries on
# readwyn-robots"). The window draws no title bar.
window-title-remote = { -brand-name }, bibliotecas de { $name }
# The description of the switcher on another computer with the level Read: what Read
# allows there, with the reading status, which "Read" did not seem to allow.
# The name already ends "access: Read", so the description does not say the level again.
window-switcher-description-remote-read = Elegir una biblioteca. El nivel Lectura te permite establecer el estado de lectura de un libro, guardar tu punto de lectura, resaltar, tener libros disponibles sin conexión y sincronizar un Kobo.
# The description of the item "Connection to readwyn-robots…" of the libraries menu, for a
# screen reader: where it goes.
window-connection-description = Abre Otros dispositivos en Ajustes: la conexión, tu acceso y Desconectar.
# The live status as the app starts with an e-reader connected, and as one connects:
# "Kobo Libra Colour, Connected · 245 changes from the Kobo. Review changes is in the
# sidebar: Shift+Tab three times from the search." $line is the line of the device card,
# $action is window-device-review, window-device-open-sync (no direction has changes), or
# window-device-access, and $back is Shift+Tab on Linux.
# The status gave no action and no place, and the readers looked for the device after the
# search. From the search, Shift+Tab goes to Settings, to the "…" of the card, then to the
# button.
window-device-status-spoken = { $device }, { $line }. { $action } está en la barra lateral: { $back } tres veces desde la búsqueda.
# The live status when another device asks to pair with this one, in the library window:
# "readwyn-robots asks to connect, with the pairing number 507 424. …". $back is Shift+Tab on
# Linux. The request showed only in the sidebar, and nothing said it.
window-pair-request-spoken = { $name } solicita conectarse, con el número de vinculación { $number }. Permitir y Denegar están en la barra lateral: { $back } desde la búsqueda va a ellos. En Ajustes, Otros dispositivos también permite elegir su acceso.
# The live status when the window shows the libraries of another computer: "Showing the
# libraries on readwyn-robots." The title of the window names it too, but it comes after the
# window first shows, and a screen reader does not say the new title.
window-remote-status-spoken = Mostrando las bibliotecas de { $name }.
# The live status when "Open" of Settings › Libraries brought the library window to the
# front on another library. "place" is the name of the library and its line ("Comics, No
# books yet", library-welcome-spoken).
window-library-opened-spoken = La ventana ahora muestra { $place }.
# What a screen reader hears after F1 in the library window: its keys. Each key is the name
# of the key on this system: $back is Shift+Tab, $menu Shift+F10, $search Ctrl+F, $add
# Ctrl+O, and $settings Ctrl+, on Linux. It names the places of the sidebar: the reader did
# not find My Words, and went to Settings to eject an e-reader.
window-keys-spoken = Tab va de la barra lateral a la búsqueda y a los libros, y { $back } vuelve atrás. La barra lateral contiene la Biblioteca, el Cuaderno con tus resaltados y Mis palabras, Estadísticas y Sincronización, con la revisión de un lector electrónico y Expulsar dispositivo. Las teclas de flecha pasan de un libro a otro, y Retorno abre la ficha de un libro. { $menu } abre el menú de un libro. { $search } va a la búsqueda. { $add } agrega libros. { $settings } abre Ajustes, con las voces, los lectores electrónicos y los otros dispositivos. Escape vuelve a la biblioteca. F1 vuelve a decir estas teclas.
# What a screen reader hears after F1 in the Notebook.
window-keys-notebook-spoken = En las pestañas, las teclas de flecha izquierda y derecha muestran Resaltados o Mis palabras. Tab va a la búsqueda, a los libros y a la lista. En la lista, las teclas de flecha arriba y abajo pasan de un elemento a otro. En un resaltado, Retorno va a sus acciones. En una palabra, Retorno muestra su entrada completa, y Tab va a Quitar. Escape vuelve a la biblioteca. F1 vuelve a decir estas teclas.
# What a screen reader hears after F1 on the page of a book. $back is Shift+Tab on Linux.
window-keys-book-spoken = Tab recorre las acciones del libro y llega a sus pestañas, y { $back } vuelve atrás. En las pestañas, las teclas de flecha izquierda y derecha muestran Resumen, Resaltados, Reseña y Detalles. Resumen contiene los estantes del libro. Escape vuelve a la biblioteca. F1 vuelve a decir estas teclas.
# What a screen reader hears after F1 in the Filter dialog of the library. $back is Shift+Tab
# on Linux.
window-keys-filter-spoken = Tab va a la siguiente casilla o sección, y { $back } vuelve atrás. Espacio marca una casilla o elige un chip. En una sección de chips, las teclas de flecha izquierda y derecha pasan de un chip a otro. Escape cierra el filtro. F1 vuelve a decir estas teclas.
# What a screen reader hears after F1 on Stats, Library health, and Sync. $back is Shift+Tab,
# $search Ctrl+F, and $settings Ctrl+, on Linux.
window-keys-place-spoken = Tab recorre esta página y luego la barra lateral, y { $back } vuelve atrás. Escape vuelve a la biblioteca. { $search } va a la búsqueda. { $settings } abre Ajustes. F1 vuelve a decir estas teclas.
# The alert of a start of the app that failed (StartFailed.dc.html). It is an alert of the
# system: the app has no window. $reason is the message of the error, a full sentence.
window-start-failed-title = { -brand-name } no pudo iniciarse
window-start-failed-text = { $reason } Sal de { -brand-name } y vuelve a abrir la app.
window-start-failed-quit = Salir
# The reason of the alert if the system does not give the app a window, for example on a
# Linux session without a driver of the graphics card.
window-start-failed-no-window = El sistema no abrió ninguna ventana para { -brand-name }.
