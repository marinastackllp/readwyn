window-place-library = Biblioteca
window-place-notebook = Cuaderno
window-place-stats = Estadísticas
window-place-health = Limpieza
window-place-sync = Sincronización
window-place-settings = Ajustes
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
window-place-notebook-words-spoken = { $notebook }, { $count ->
    [one] 1 palabra
    [many] { $shown } de palabras
   *[other] { $shown } palabras
}
window-place-notebook-description = Mis palabras y tus notas de los libros
window-place-year-review-description = Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
window-place-year-review-description-books = { $count ->
    [one] 1 libro terminado. Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
    [many] { $count } de libros terminados. Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
   *[other] { $count } libros terminados. Una historia breve de tu año, tarjeta a tarjeta. Todos los años están en Estadísticas.
}
window-year-review-line = { $count ->
    [one] 1 libro · Ver tu año
    [many] { $count } de libros · Ver tu año
   *[other] { $count } libros · Ver tu año
}
window-year-review-line-see = Ver tu año
window-sync-description = { $device }: Expulsar dispositivo, las opciones de este dispositivo y la revisión de sus cambios.
window-place-health-spoken = { $count ->
    [one] Limpieza, 1 resultado
    [many] Limpieza, { $shown } de resultados
   *[other] Limpieza, { $shown } resultados
}
window-show-sidebar = Mostrar barra lateral
window-sidebar = Barra lateral
window-title = { -brand-name }
window-search-placeholder = Buscar títulos, autores y series
window-search-spoken = Buscar títulos, autores y series
window-shelf-name-placeholder = Nuevo estante
window-find-author-placeholder = Buscar un autor
window-find-tag-placeholder = Buscar una etiqueta
window-review-placeholder = ¿Qué te pareció el libro?
window-search-description = F1 dice las teclas de la ventana.

window-no-library = Sin biblioteca
window-switcher-spoken = { $name }, { $line }
window-switcher-spoken-remote = { $name }, una biblioteca de { $device }, acceso: { $level }
window-switcher-switch-or-create = Cambiar a otra o crear una nueva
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
window-manage-libraries = Administrar bibliotecas…
window-no-device = Sin dispositivo
window-pair-deny = Denegar
window-pair-allow = Permitir
window-device-access = Dar acceso…
window-device-open-sync = Abrir Sincronización
window-device-review = Revisar cambios
window-device-more = Más acciones de este dispositivo
window-device-more-spoken = Más acciones de { $device }
window-device-menu-sync = Sincronizar
window-eject-device = Expulsar { $name }
window-importing-calibre = Importando de calibre
window-quit-importing-title = ¿Detener la importación de calibre y salir?
window-quit-importing-device-title = ¿Detener la importación de { $device } y salir?
window-quit-importing-text = { $count ->
    [one] La importación se detiene después del libro actual. El libro que llegó se queda en “{ $library }”.
    [many] La importación se detiene después del libro actual. Los { $count } de libros que llegaron se quedan en “{ $library }”.
   *[other] La importación se detiene después del libro actual. Los { $count } libros que llegaron se quedan en “{ $library }”.
}
window-quit-imports-title = ¿Detener las importaciones y salir?
window-quit-imports-text = Cada importación se detiene después de su libro actual. Los libros que llegaron se quedan en sus bibliotecas.
window-quit-importing-keep = Seguir importando
window-quit-importing-quit = Detener y salir
window-quit-stopping-import = Deteniendo la importación…
window-quit-merge-title = ¿Detener la combinación y salir?
window-quit-split-title = ¿Detener la división y salir?
window-quit-add-title = ¿Dejar de agregar libros y salir?
window-quit-fetch-title = ¿Dejar de obtener los detalles de los libros y salir?
window-quit-covers-title = ¿Detener la búsqueda de portadas y salir?
window-quit-count-title = ¿Dejar de contar palabras y salir?
window-quit-convert-title = ¿Dejar de convertir libros y salir?
window-quit-check-title = ¿Dejar de comprobar los archivos de los libros y salir?
window-quit-sync-title = ¿Detener la sincronización y salir?
window-quit-send-title = ¿Detener el envío al dispositivo y salir?
window-quit-remove-title = ¿Dejar de quitar el libro del dispositivo y salir?
window-quit-eject-title = ¿Dejar de expulsar el dispositivo y salir?
window-quit-restore-title = ¿Detener la restauración de la copia de seguridad y salir?
window-quit-goodreads-title = ¿Detener la importación de Goodreads y salir?
window-quit-offline-title = ¿Detener la descarga del libro y salir?
window-quit-tasks-title = ¿Detener estas tareas y salir?
window-quit-whole-text = Si no se completa, tus libros se quedan como están.
window-quit-parts-text = Lo que ya está hecho se conserva.
window-quit-search-text = Lo que una búsqueda haya encontrado hasta ahora no se agrega a tus libros. Puedes volver a buscar más tarde.
window-quit-device-text = { -brand-name } termina primero lo que escribe en el dispositivo, durante un minuto como máximo. Mantén el dispositivo conectado hasta que { -brand-name } se cierre.
window-quit-tasks-device-text = Lo que ya está hecho se conserva. Si hay un dispositivo conectado, mantenlo conectado hasta que { -brand-name } se cierre.
window-quit-tasks-keep = Seguir trabajando
window-quit-tasks-quit = Detener y salir
window-quit-stopping-tasks = Deteniendo las tareas…
window-quit-lost-notes-title = { $count ->
    [one] Tu nota no está guardada.
    [many] Tus notas no están guardadas.
   *[other] Tus notas no están guardadas.
}
window-quit-lost-notes-text = { $count ->
    [one] { -brand-name } no puede guardarla en la biblioteca ni en este equipo. Si sales ahora, la nota se pierde.
    [many] { -brand-name } no puede guardarlas en la biblioteca ni en este equipo. Si sales ahora, las notas se pierden.
   *[other] { -brand-name } no puede guardarlas en la biblioteca ni en este equipo. Si sales ahora, las notas se pierden.
}
window-quit-lost-reviews-title = { $count ->
    [one] Tu reseña no está guardada.
    [many] Tus reseñas no están guardadas.
   *[other] Tus reseñas no están guardadas.
}
window-quit-lost-reviews-text = { $count ->
    [one] { -brand-name } no puede guardarla en la biblioteca ni en este equipo. Si sales ahora, la reseña se pierde.
    [many] { -brand-name } no puede guardarlas en la biblioteca ni en este equipo. Si sales ahora, las reseñas se pierden.
   *[other] { -brand-name } no puede guardarlas en la biblioteca ni en este equipo. Si sales ahora, las reseñas se pierden.
}
window-quit-lost-both-title = Tus notas y reseñas no están guardadas.
window-quit-lost-both-text = { -brand-name } no puede guardarlas en la biblioteca ni en este equipo. Si sales ahora, las notas y reseñas se pierden.
window-quit-lost-quit = Salir de todos modos
window-quit-lost-cancel = Cancelar
window-quit-saving-title = Tus cambios aún se están guardando
window-quit-saving-text = Si sales ahora, los cambios que no estén guardados se pierden.
window-quit-saving-keep = Seguir esperando
window-quit-saving-quit = Salir de todos modos
window-waiting-to-send = Esperando para enviar

window-guest-private = Lectura privada
window-guest-badge = INVITADO
window-guest-connected-line = Conectado a { $name }
window-guest-unreachable-line = No se puede contactar con { $name }
window-guest-open = Abrir y leer todos los libros
window-guest-nothing-saved = No se guarda nada: ni progreso, ni resaltados, ni valoraciones

window-toast-error = Error
window-toast-dismiss = Cerrar
window-toast-undo = Deshacer
window-toast-held-spoken = { $text } Deshacer está en el aviso.
window-toast-more-failures = { $more ->
    [one] { $shown } Y 1 problema más.
    [many] { $shown } Y { $more } de problemas más.
   *[other] { $shown } Y { $more } problemas más.
}
window-chooser-opens = Abriendo el selector de archivos…
window-chooser-failed = { $system ->
    [mac] No se abrió el selector de archivos. Reinicia { -brand-name } y vuelve a intentarlo.
    [windows] { -brand-name } no recibió ningún archivo ni carpeta del selector de archivos. Elige uno en un disco de este equipo y vuelve a intentarlo.
   *[other] No se abrió el selector de archivos. Instala xdg-desktop-portal-gtk y vuelve a intentarlo.
}
window-device-spoken = { $device }, { $line }
window-title-remote = { -brand-name }, bibliotecas de { $name }
window-switcher-description-remote-read = Elegir una biblioteca. El nivel Lectura te permite establecer el estado de lectura de un libro, guardar tu punto de lectura, resaltar, tener libros disponibles sin conexión y sincronizar un lector electrónico.
window-connection-description = Abre Otros dispositivos en Ajustes: la conexión, tu acceso y Desconectar.
window-device-status-spoken = { $device }, { $line }. { $action } está en la barra lateral: { $back } tres veces desde la búsqueda.
window-pair-request-spoken = { $name } solicita conectarse, con el número de vinculación { $number }. Permitir y Denegar están en la barra lateral: { $back } desde la búsqueda va a ellos. En Ajustes, Otros dispositivos también permite elegir su acceso.
window-remote-status-spoken = Mostrando las bibliotecas de { $name }.
window-library-opened-spoken = La ventana ahora muestra { $place }.
window-keys-spoken = Tab va de la barra lateral a la búsqueda y a los libros, y { $back } vuelve atrás. La barra lateral contiene la Biblioteca, el Cuaderno con tus resaltados y Mis palabras, Estadísticas y Sincronización, con la revisión de un lector electrónico y Expulsar dispositivo. Las teclas de flecha pasan de un libro a otro, y Retorno abre la ficha de un libro. { $menu } abre el menú de un libro. { $search } va a la búsqueda. { $add } agrega libros. { $settings } abre Ajustes, con las voces, los lectores electrónicos y los otros dispositivos. Escape vuelve a la biblioteca. F1 vuelve a decir estas teclas.
window-keys-notebook-spoken = En las pestañas, las teclas de flecha izquierda y derecha muestran Resaltados o Mis palabras. Tab va a la búsqueda, a los libros y a la lista. En la lista, las teclas de flecha arriba y abajo pasan de un elemento a otro. En un resaltado, Retorno va a sus acciones. En una palabra, Retorno muestra su entrada completa, y Tab va a Quitar. Escape vuelve a la biblioteca. F1 vuelve a decir estas teclas.
window-keys-book-spoken = Tab recorre las acciones del libro y llega a sus pestañas, y { $back } vuelve atrás. En las pestañas, las teclas de flecha izquierda y derecha muestran Resumen, Resaltados, Reseña y Detalles. Resumen contiene los estantes del libro. Escape vuelve a la biblioteca. F1 vuelve a decir estas teclas.
window-keys-filter-spoken = Tab va a la siguiente casilla o sección, y { $back } vuelve atrás. Espacio marca una casilla o elige un chip. En una sección de chips, las teclas de flecha izquierda y derecha pasan de un chip a otro. Escape cierra el filtro. F1 vuelve a decir estas teclas.
window-keys-place-spoken = Tab recorre esta página y luego la barra lateral, y { $back } vuelve atrás. Escape vuelve a la biblioteca. { $search } va a la búsqueda. { $settings } abre Ajustes. F1 vuelve a decir estas teclas.
window-start-failed-title = { -brand-name } no pudo iniciarse
window-start-failed-text = { $reason } Sal de { -brand-name } y vuelve a abrir la app.
window-start-failed-quit = Salir
window-start-failed-no-window = El sistema no abrió ninguna ventana para { -brand-name }.
