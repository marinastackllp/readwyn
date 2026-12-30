reader-image-no-description = Imagen sin descripción

reader-page-document = Página
reader-scroll-document = Vista de desplazamiento

reader-math-part = { $words } { $role }

reader-track = Punto de lectura del libro

reader-page-line = pág. { $page } de { $total }
reader-page-line-counting = pág. { $page } de …
reader-spoken-place = { $pages }, { $percent }
reader-spoken-page-of = Página { $page } de { $total }
reader-spoken-page-counting = Página { $page }
reader-spoken-pages-of = Páginas { $first } a { $last } de { $total }
reader-spoken-pages-counting = Páginas { $first } a { $last }
reader-spoken-place-in-view = { $view }: { $place }
reader-spoken-place-in-view-counting = { $view }: { $place }. Las páginas de esta vista se vuelven a contar.
reader-pages-view = Vista de páginas
reader-spoken-place-caret = { $place }. Esta línea está en la página { $page }.
reader-page-no-text = No hay texto en esta página
reader-page-images-no-text = { $count ->
    [one] Esta página tiene una imagen y no tiene texto
    [many] Esta página tiene { $count } de imágenes y no tiene texto
   *[other] Esta página tiene { $count } imágenes y no tiene texto
}

reader-add-target-books = { $count ->
    [one] 1 libro
    [many] { $count } de libros
   *[other] { $count } libros
}
reader-add-to-library = Agregar a { $library }
reader-file-place-not-saved = Tu punto de lectura no se guarda
reader-file-place-not-saved-until-add = Tu punto de lectura no se guarda hasta que agregues este libro
reader-file-no-highlights = Agrega el libro para conservar los resaltados
reader-file-no-bookmark-tip = Agrega el libro a una biblioteca para conservar un marcador
reader-file-no-bookmarks = Agrega el libro a una biblioteca para conservar un marcador.
reader-opened-from-own = Abierto desde { $library }.
reader-opened-from-named = Abierto desde tu { $library }.
reader-opened-from = Abierto desde tu biblioteca { $library }.
reader-opened-at-device-place = Abierto en el punto de lectura de tu { $device }.
reader-other-files = { $count ->
    [one] { -brand-name } abre un libro a la vez. El otro archivo no se abrió. Ábrelo por separado.
    [many] { -brand-name } abre un libro a la vez. Los otros { $count } de archivos no se abrieron. Abre cada uno por separado.
   *[other] { -brand-name } abre un libro a la vez. Los otros { $count } archivos no se abrieron. Abre cada uno por separado.
}

reader-pages-left-chapter = { $count ->
    [one] Queda 1 página del capítulo
    [many] Quedan { $shown } de páginas del capítulo
   *[other] Quedan { $shown } páginas del capítulo
}
reader-pages-left-chapter-last = Última página del capítulo
reader-pages-left-book = { $count ->
    [one] Queda 1 página del libro
    [many] Quedan { $shown } de páginas del libro
   *[other] Quedan { $shown } páginas del libro
}
reader-private-nothing-saved = No se guarda nada
reader-private-saved-page = Tu punto de lectura guardado sigue en la pág. { $page }
reader-private-saved-place = Tu punto de lectura guardado sigue donde estaba
reader-back-to-place = Volver a { $place }

reader-bookmark-page = pág. { $page }
reader-bookmark-page-here = pág. { $page } · esta página
reader-bookmark-here = esta página
reader-bookmark-tip-private = No hay marcadores en la lectura privada
reader-bookmark-tip-remove = Quitar marcador · { $shortcut }
reader-bookmark-tip-add = Agregar marcador · { $shortcut }
reader-full-screen = Pantalla completa
reader-full-screen-tip = Pantalla completa · { $shortcut }
reader-full-screen-exit = Salir de pantalla completa
reader-full-screen-exit-tip = Salir de pantalla completa · { $shortcut }
reader-full-screen-spoken = Pantalla completa. Las barras están ocultas. Presiona { $shortcut } para salir de la pantalla completa.
reader-full-screen-left = Pantalla completa desactivada.
reader-bookmark-marks-page = Marca la página { $page }
reader-bookmarks-empty-private = La lectura privada no guarda marcadores.
reader-bookmarks-empty-place = Presiona { $shortcut } para marcar este punto.
reader-bookmarks-empty-page = Presiona { $shortcut } para marcar esta página.

reader-contents-page-here = { $page } · estás aquí
reader-contents-here = estás aquí

reader-find-no-matches = Sin coincidencias
reader-find-position = { $current } de { $count }
reader-find-matches = { $count ->
    [one] 1 coincidencia
    [many] { $shown } de coincidencias
   *[other] { $shown } coincidencias
}
reader-find-count = { $count ->
    [one] 1 coincidencia · sin distinguir mayúsculas, también dentro de palabras
    [many] { $shown } de coincidencias · sin distinguir mayúsculas, también dentro de palabras
   *[other] { $shown } coincidencias · sin distinguir mayúsculas, también dentro de palabras
}
reader-find-place-page = pág. { $page }

reader-lookup-download = Descargar { $name }
reader-lookup-stop = Detener
reader-lookup-try-again = Reintentar
reader-lookup-not-ready = No hay ningún diccionario listo
reader-lookup-downloading = Descargando { $name }
reader-lookup-ready = { $name } está listo
reader-lookup-stop-spoken = Detener la descarga de { $name }
reader-lookup-getting-ready-spoken = Preparando { $name }
reader-lookup-no-system-dictionary = { $system ->
    [windows] Windows no tiene un diccionario propio.
   *[other] Linux no tiene un diccionario propio.
}
reader-lookup-no-system-dictionary-offer = { $system ->
    [windows] Windows no tiene un diccionario propio. { $offer }
   *[other] Linux no tiene un diccionario propio. { $offer }
}
reader-lookup-offer = { $name } funciona sin conexión.
reader-lookup-offer-language = { $name } funciona sin conexión, en { $language }.
reader-lookup-offer-size = { $name } funciona sin conexión: aprox. { $size }, una sola vez.
reader-lookup-offer-language-size = { $name } funciona sin conexión, en { $language }: aprox. { $size }, una sola vez.
reader-lookup-speaking-voice = Hablando, { $voice }
reader-lookup-speaking = Hablando

reader-footnote-title-label = Nota { $label }
reader-footnote-title = Nota
reader-open-away = { $title } no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
reader-open-away-no-title = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.
reader-key-selected = { $words }, seleccionado
reader-end-of-book = Fin del libro
reader-start-of-book = Principio del libro
reader-caret-cell = Fila { $row }, columna { $column }
reader-caret-cell-header = Fila { $row }, columna { $column }, { $header }
reader-caret-highlight = Resaltado { $colour }
reader-caret-cell-highlight = { $cell }. { $highlight }
reader-look-up-label = Consultar “{ $text }”
reader-find-label = Buscar “{ $text }” en el libro

reader-text-size = { $size } pt
reader-spacing-normal = Normal
reader-spacing-custom = Personalizado
reader-font-failed = No se pudo agregar “{ $name }”. { $reason }

reader-private = Lectura privada · no se guarda nada
reader-private-spoken = Lectura privada: no se guarda nada
reader-back-library = Biblioteca
reader-back-library-tip = Volver a la biblioteca
reader-back-book-tip = Volver al libro
reader-back-book-spoken = Volver a { $title }
reader-back-book-spoken-tip = Cierra este libro y vuelve a donde lo abriste
reader-aa = Aa
reader-contents = Contenido
reader-find = Buscar
reader-find-tip = Buscar en este libro { $shortcut }
reader-text = Texto
reader-text-tip = Texto y diseño
reader-contents-holds = Los capítulos y los marcadores
reader-text-holds = El tamaño, el color de la página, el estilo, el tipo de letra, el espaciado y el diseño
reader-keys-spoken = Las teclas de flecha arriba y abajo leen una línea. Avanzar página pasa la página. Tab va al siguiente enlace o a la siguiente nota, y Retorno lo abre. Mayúsculas con una tecla de flecha selecciona texto, y { $word } selecciona una palabra. { $start } va al principio del libro, y { $end } va al final del libro. { $page } va a una página por su número. { $menu } abre el menú del texto. { $toolbar } va a la barra de herramientas. { $tab ->
    [highlights] { $highlights } abre los resaltados del libro. F1 vuelve a decir estas teclas.
   *[none] F1 vuelve a decir estas teclas.
}
reader-previous-page = Página anterior
reader-next-page = Página siguiente
reader-loading = Cargando…

reader-contents-close = Cerrar
reader-contents-close-spoken = Cerrar el panel de contenido
reader-contents-tab = Contenido
reader-bookmarks-tab = Marcadores
reader-contents-no-match = Ningún capítulo tiene este nombre
reader-contents-filter-spoken = { $count ->
    [one] 1 capítulo: { $first }. La flecha abajo va a él.
    [many] { $count } de capítulos, el primero: { $first }. La flecha abajo va a ellos.
   *[other] { $count } capítulos, el primero: { $first }. La flecha abajo va a ellos.
}
reader-contents-panel = Contenido
reader-contents-tabs = Contenido y marcadores
reader-contents-panel-spoken = Las pestañas Contenido y Marcadores están en la parte superior del panel.
reader-contents-row-page = { $title }, página { $page }
reader-contents-row-page-here = { $title }, página { $page }, estás aquí
reader-contents-row-here = { $title }, estás aquí
reader-contents-parts = Partes de { $title }
reader-bookmarks-none = Aún no hay marcadores
reader-bookmark-remove-tip = Quitar marcador
reader-bookmark-row-spoken = { $title }, { $page }, { $date }
reader-bookmark-row-spoken-no-page = { $title }, { $date }
reader-bookmark-row-remove-hint = Tab o { $menu } va a Quitar.
reader-bookmark-row-described = { $passage }. { $hint }
reader-bookmark-row-described-ended = { $passage } { $hint }
reader-bookmark-removed = Marcador quitado
reader-bookmark-remove-spoken = Quitar marcador: { $title }, { $page }
reader-bookmark-remove-spoken-no-page = Quitar marcador: { $title }
reader-bookmark-added = Marcador agregado
reader-bookmark-added-page = Marcador agregado en la página { $page }
reader-bookmark-added-spread = Marcador agregado al principio de la página { $page }, en la doble página de la { $page } a la { $last }
reader-bookmarks-none-spoken = Aún no hay marcadores. { $line }
reader-highlights-tab = Resaltados
reader-highlights-tab-tip = Resaltados { $shortcut }
reader-contents-panel-highlights = Contenido, marcadores y resaltados
reader-contents-tabs-highlights = Contenido, marcadores y resaltados
reader-contents-panel-highlights-spoken = Las pestañas Contenido, Marcadores y Resaltados están en la parte superior del panel.
reader-highlights-list = Resaltados de este libro
reader-highlight-row-spoken = Resaltado { $colour }, { $chapter }, página { $page }: { $text }
reader-highlight-row-spoken-about = Resaltado { $colour }, { $chapter }, aproximadamente página { $page }: { $text }
reader-highlight-row-spoken-no-page = Resaltado { $colour }, { $chapter }: { $text }
reader-highlight-row-spoken-note = { $row }. Nota: { $note }
reader-highlight-row-spoken-note-ended = { $row } Nota: { $note }
reader-highlight-row-keys = Las teclas de flecha arriba y abajo van de resaltado en resaltado. Retorno muestra el resaltado en su página, con sus colores, su nota, Copiar y Eliminar.
reader-highlight-row-keys-private = Las teclas de flecha arriba y abajo van de resaltado en resaltado. Retorno muestra el resaltado en su página.
reader-highlights-none = Aún no hay resaltados
reader-highlights-empty-line = Selecciona palabras en la página y luego elige un color.
reader-highlights-empty-private = La lectura privada no crea resaltados.
reader-highlights-none-spoken = Aún no hay resaltados. { $line }
reader-highlights-not-in-copy = { $count ->
    [one] Esta copia no tiene tu resaltado
    [many] Esta copia no tiene tus { $count } de resaltados
   *[other] Esta copia no tiene tus { $count } resaltados
}
reader-highlights-not-loaded = No se pudieron cargar los resaltados
reader-highlights-not-loaded-spoken = No se pudieron cargar los resaltados. { $reason }
reader-highlights-try-again = Reintentar
reader-highlights-export = Exportar
reader-highlights-open-in-notebook = Abrir en Cuaderno

reader-find-previous-tip = Coincidencia anterior { $shortcut }
reader-find-next-tip = Coincidencia siguiente { $shortcut }
reader-find-done = Listo
reader-back-tip = Volver a donde estabas leyendo { $shortcut }
reader-back-spoken-tip = Vuelve a donde estabas leyendo
reader-stay-here = Quedarse aquí
reader-stay-spoken-tip = Hace de esta página tu punto de lectura, donde el libro se abre la próxima vez
reader-back-kept = Tu punto de lectura se queda en { $place }. Presiona Escape y luego Tab para llegar a “Volver a { $place }” y “Quedarse aquí”, en el pie de página.
reader-back-offered = Estabas en { $place }. Presiona { $shortcut } para volver ahí.
reader-stayed = Tu punto de lectura está ahora aquí
reader-find-spoken-match = Coincidencia { $current } de { $count }: { $context }
reader-find-spoken-position = Coincidencia { $current } de { $count }
reader-find-spoken-match-keys = { $total ->
    [one] Coincidencia { $current } de { $count }: { $context }. Retorno la muestra en la página.
    [many] Coincidencia { $current } de { $count }: { $context }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
   *[other] Coincidencia { $current } de { $count }: { $context }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
}
reader-find-spoken-position-keys = { $total ->
    [one] Coincidencia { $current } de { $count }. Retorno la muestra en la página.
    [many] Coincidencia { $current } de { $count }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
   *[other] Coincidencia { $current } de { $count }. Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
}
reader-find-spoken-match-keys-ended = { $total ->
    [one] Coincidencia { $current } de { $count }: { $context } Retorno la muestra en la página.
    [many] Coincidencia { $current } de { $count }: { $context } Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
   *[other] Coincidencia { $current } de { $count }: { $context } Retorno la muestra en la página, y Retorno otra vez o { $next } va a la coincidencia siguiente.
}

reader-go-to-page-pages-tip = Ir a la página… { $shortcut } · Páginas con este tamaño del texto
reader-go-to-page-title = Ir a la página
reader-go-to-page-field = Página
reader-go-to-page-go = Ir

reader-listen = Escuchar
reader-listen-tip = Escuchar · selecciona una palabra para empezar ahí
reader-listen-stop-tip = Dejar de escuchar
reader-listen-back-to-voice = Volver a la voz
reader-listen-back-to-voice-tip = Mostrar la frase que se lee
reader-listen-here = Escuchar aquí
reader-listen-here-tip = Escuchar desde el principio de esta página
reader-listen-no-voices = Aún no hay voces en { $language }.
reader-listen-close = Cerrar
reader-listen-offer-stop = Detener
reader-listen-offer-voices = Voces…
reader-listen-offer-later = Ahora no
reader-listen-offer-try-again = Reintentar
reader-listen-offer-download = Descargar
reader-listen-pause-tip = Pausar · Espacio
reader-listen-play-tip = Reproducir · Espacio
reader-listen-ended = Fin del libro
reader-listen-started = Escuchando con { $voice }. La barra del reproductor está debajo de la página: Tab llega a ella después del número de página.
reader-listen-started-no-voice = Escuchando. La barra del reproductor está debajo de la página: Tab llega a ella después del número de página.
reader-listen-chapter = Capítulo: { $title }
reader-listen-previous = Frase anterior
reader-listen-next = Frase siguiente
reader-listen-speed = Velocidad
reader-listen-voices = Voces…
reader-listen-player = Escuchando
reader-listen-player-chapter-left = Escuchando, { $chapter }, { $left }
reader-listen-player-chapter = Escuchando, { $chapter }
reader-listen-player-left = Escuchando, { $left }
reader-listen-speed-spoken = Velocidad, { $speed }
reader-listen-voice-spoken = Voz, { $voice }
reader-listen-voice-menu = Voz
reader-listen-voice-menu-book = La voz que elijas aquí pasa a ser la voz de este libro.
reader-listen-voice-automatic-tip = La opción Automática eligió { $voice }: este libro no tiene voz propia. Retorno hace que { $voice } sea la voz de este libro.
reader-listen-spoken-tip = Lee el libro en voz alta: su narración grabada, si la tiene; si no, una voz.

reader-lookup-phrases = Expresiones
reader-lookup-derivatives = Derivados
reader-lookup-origin = Origen
reader-lookup-spoken-part = { $name }:
reader-lookup-spoken-sense = { $number }. { $text }
reader-lookup-spoken-sense-label = { $number }. { $label }: { $text }
reader-lookup-spoken-sense-plain-label = { $label }: { $text }
reader-lookup-spoken-example = Por ejemplo: { $example }
reader-lookup-spoken-parent = De la entrada { $headword }:
reader-lookup-spoken-phrase = { $term }: { $text }
reader-lookup-spoken-section = { $heading }: { $text }
reader-lookup-saved = En Mis palabras
reader-lookup-save = Guardar en Mis palabras
reader-lookup-unsave-tip = Quitar de Mis palabras
reader-lookup-looked-up = Consultado:{ " " }
reader-lookup-no-entry = { $system ->
    [mac] No hay ninguna entrada en los diccionarios de esta Mac.
   *[other] No hay ninguna entrada en los diccionarios de este equipo.
}
reader-lookup-turn-on-more = Activa más diccionarios en Diccionario › Configuración.
reader-lookup-settings-path = Ajustes › Lectura › Consultar
reader-lookup-listen-tip = Escuchar desde aquí
reader-menu-highlight = Resaltar
reader-menu-add-note = Agregar nota
reader-menu-edit-note = Editar nota
reader-menu-copy = Copiar
reader-menu-delete-highlight = Eliminar resaltado
reader-menu-spoken = { $target }: “{ $text }”
reader-menu-spoken-long = { $target } desde “{ $start }” hasta “{ $end }”
reader-menu-spoken-note = { $menu }, con la nota “{ $note }”
reader-menu-spoken-no-note-first = { $target }, sin nota: “{ $text }”
reader-menu-spoken-long-no-note-first = { $target }, sin nota, desde “{ $start }” hasta “{ $end }”
reader-menu-target-selection = Selección
reader-menu-target-highlight = Resaltado
reader-menu-target-highlight-colour = Resaltado { $colour }
reader-menu-add-note-colour-spoken = Agregar nota o cambiar el color
reader-menu-edit-note-colour-spoken = Editar nota o cambiar el color
reader-menu-look-up-spoken = Consultar la palabra “{ $word }”
reader-menu-no-text = No hay texto aquí. Selecciona texto con Mayúsculas y una tecla de flecha, y luego presiona la tecla de menú.
reader-note-placeholder = Escribir una nota.
reader-find-placeholder = Buscar en el libro
reader-contents-placeholder = Buscar un capítulo

reader-highlight-colour = Color
reader-highlight-popover = Resaltado
reader-highlight-popover-spoken = Escape vuelve a la página; el resaltado se conserva.
reader-highlight-delete = Eliminar resaltado
reader-highlight-copy = Copiar
reader-highlight-add-note = Agregar nota
reader-highlight-edit-note = Editar nota
reader-highlight-edit-note-tip = Editar nota
reader-note-new-line = { $shortcut } para una línea nueva
reader-note-editor-spoken = { $shortcut } para una línea nueva. El color del resaltado está antes de la nota: presiona { $back } dos veces.
reader-note-cancel = Cancelar
reader-note-save = Guardar nota
reader-note-cancel-spoken-tip = Deja la nota como estaba. Un color nuevo ya está guardado.
reader-note-save-spoken-tip = Guarda la nota. Un color nuevo ya está guardado.
reader-note-saved = Nota guardada
reader-highlight-saved-no-note = Resaltado guardado sin nota
reader-highlight-colour-saved = El resaltado ahora es { $colour }
reader-highlight-made = Resaltado { $colour } creado: “{ $text }”
reader-highlight-made-no-text = Resaltado { $colour } creado
reader-highlight-not-saved = No se guardó el resaltado. { $reason }
reader-highlight-colour-not-saved = No se guardó el color del resaltado. { $reason }
reader-highlight-not-deleted = No se eliminó el resaltado. { $reason }
reader-highlight-not-restored = No se restauró el resaltado. { $reason }
reader-note-not-saved = No se guardó la nota. { $reason }
reader-setting-not-saved = No se guardó el ajuste. { $reason }
reader-font-not-removed = No se quitó el tipo de letra. { $reason }
reader-bookmark-not-saved = No se guardó el marcador. { $reason }
reader-bookmark-not-removed = No se quitó el marcador. { $reason }
reader-word-not-saved = No se guardó la palabra. { $reason }
reader-word-not-removed = No se quitó la palabra. { $reason }
reader-place-not-saved = No se guardó tu punto de lectura. { $reason }
reader-chapter-not-loaded = No se pudo cargar el capítulo. { $reason }
reader-word-not-looked-up = No se buscó la palabra en el diccionario. { $reason }
reader-search-stopped = La búsqueda se detuvo. { $reason }
reader-listen-not-started = No se inició la escucha. { $reason }
reader-listen-not-stopped = No se detuvo la escucha. { $reason }
reader-listen-not-moved = La escucha no pasó al otro lugar. { $reason }
reader-listen-voice-not-changed = No se cambió la voz. { $reason }
reader-listen-not-followed = La página no siguió a la voz. { $reason }
reader-selection-add-note = Agregar nota
reader-selection-private = No hay resaltados en la lectura privada
reader-selection-copy-tip = Copiar { $shortcut }
reader-selection-find = Buscar en el libro
reader-selection-look-up = Consultar · o mantén presionada una palabra
reader-selection-listen = Escuchar desde aquí
reader-footnote-go-to-note = Ir a la nota
reader-picture-title = Imagen
reader-picture-opens = Abre la imagen en toda la ventana
reader-picture-back = Volver a la página
reader-picture-back-tip = Volver a la página · Esc
reader-picture-fit = Volver a ajustar · { $shortcut }
reader-picture-keys = Escape vuelve a la página. { $larger } agranda la imagen, y las teclas de flecha la mueven.
reader-notes-heading = Notas
reader-text-font = Tipo de letra
reader-text-spacing = Espaciado
reader-text-layout = Diseño
reader-text-add-font-prompt = Agregar
reader-text-remove-font = Quitar tipo de letra
reader-text-add-font = Agregar tipo de letra…
reader-text-font-missing = No está en este equipo
reader-text-smaller = Texto más pequeño
reader-text-larger = Texto más grande
reader-text-page-colour = Color de la página
reader-text-choice-place-spoken = { $index } de { $count }
reader-text-page-app-tip = Sigue el aspecto claro u oscuro de la app
reader-text-customize-row = Personalizar
reader-text-customize-title = Personalizar
reader-text-customize-spoken = Personalizar, tipo de letra { $font }, vista { $view }
reader-text-customize-tip = Abre el tipo de letra, el espaciado y el diseño.
reader-text-page = Página
reader-text-style = Estilo
reader-text-fonts-note = Atkinson está pensado para la baja visión. Lexend está pensado para facilitar la lectura.
reader-text-font-low-vision-spoken = Pensado para la baja visión, { $index } de { $count }
reader-text-font-easier-reading-spoken = Pensado para facilitar la lectura, { $index } de { $count }
reader-text-page-app-spoken = Sigue el tema de la app, claro u oscuro, { $index } de { $count }
reader-text-line = Línea
reader-text-letters = Letras
reader-text-words = Palabras
reader-text-line-spoken = Interlineado
reader-text-letters-spoken = Espaciado entre letras
reader-text-words-spoken = Espaciado entre palabras
reader-text-view = Vista
reader-text-margins = Márgenes
reader-text-page-turn = Paso de página
reader-text-turn-spoken = Paso de página, { $turn }
reader-text-row-spoken = { $row }, { $summary }
reader-text-less-motion-fades = Menos movimiento está activado: las páginas pasan con un fundido.
reader-text-back = Texto
reader-text-back-spoken = Volver a Texto y diseño
reader-text-reset-to-style = Restablecer a { $style }
reader-text-applies = { $system ->
    [mac] Se aplica a todos los libros de esta Mac.
   *[other] Se aplica a todos los libros de este equipo.
}
reader-text-customize-dialog-spoken = { $system ->
    [mac] Personalizar: el tipo de letra, el espaciado y el diseño. Se aplica a todos los libros de esta Mac.
   *[other] Personalizar: el tipo de letra, el espaciado y el diseño. Se aplica a todos los libros de este equipo.
}
reader-opening = Abriendo el libro
reader-file-not-in-library = No está en tu biblioteca
reader-file-not-in-library-tip = No se guarda nada hasta que el libro esté en una biblioteca
reader-add-menu-heading = Agregar a
reader-notice-dismiss = Cerrar

reader-toc-section = Sección { $number }
