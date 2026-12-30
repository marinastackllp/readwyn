notebook-format-markdown = Markdown
notebook-format-plain-text = Texto sin formato
notebook-export-file = { $title } - Resaltados.{ $extension }
notebook-untitled = Sin título
notebook-word-in-book = , en { $title }

notebook-title = Cuaderno
notebook-tab-highlights = Resaltados
notebook-tab-words = Mis palabras
notebook-search-highlights = Buscar en resaltados y notas
notebook-search-words = Buscar en mis palabras
notebook-export = Exportar
notebook-exported = Exportado.
notebook-exported-file = Se exportó “{ $file }”.
notebook-show-in-folder = { $system ->
    [mac] Mostrar en Finder
    [windows] Mostrar en el Explorador de archivos
   *[other] Mostrar en la carpeta
}
notebook-exported-spoken = Se guardó “{ $file }” en { $folder }.
notebook-export-chooser-opens = Abriendo el selector de archivos en { $folder }…
notebook-could-not-save = No se guardó el archivo. Elige otra carpeta y vuelve a intentarlo.
notebook-copy-all-highlights = Copiar todo
notebook-open-book = Abrir libro
notebook-opening-book = Abriendo el libro
notebook-not-offline = Este libro no está disponible sin conexión. Se abre cuando su biblioteca vuelva a estar disponible.

notebook-book-line = { $highlights ->
    [one] 1 resaltado
    [many] { $highlights } de resaltados
   *[other] { $highlights } resaltados
}
notebook-book-line-with-notes = { $highlights ->
    [one] 1 resaltado
    [many] { $highlights } de resaltados
   *[other] { $highlights } resaltados
} · { $notes ->
    [one] 1 nota
    [many] { $notes } de notas
   *[other] { $notes } notas
}
notebook-chip-all = Todos { $count }
notebook-source-this-mac = { $system ->
    [mac] esta Mac
   *[other] este equipo
}
notebook-from-a-kobo = un { $maker }
notebook-unplaced = { $system ->
    [mac] Estos resaltados vienen de { $from }. La copia de esta Mac es otra edición y no tiene su texto, así que no tienen página ni contexto. Se quedan en el Cuaderno y en el dispositivo.
   *[other] Estos resaltados vienen de { $from }. La copia de este equipo es otra edición y no tiene su texto, así que no tienen página ni contexto. Se quedan en el Cuaderno y en el dispositivo.
}
notebook-unplaced-tolino = Estos resaltados vienen de un Tolino. El archivo notes.txt no indica ninguna posición en el libro, y su texto marcado no aparece exactamente una vez en el libro, así que no tienen página ni contexto. Se quedan en el Cuaderno.
notebook-matches = { $count ->
    [one] 1 coincidencia
    [many] { $count } de coincidencias
   *[other] { $count } coincidencias
}
notebook-no-hits = No hay resaltados ni notas que contengan “{ $query }”.
notebook-no-highlights-yet = Aún no hay resaltados. Resalta en el lector o sincroniza un dispositivo.
notebook-loading = Cargando…
notebook-highlights-not-loaded = No se pudieron cargar los resaltados
notebook-try-again = Reintentar
notebook-highlight-spoken = Resaltado { $colour }
notebook-highlight-spoken-page = Resaltado { $colour }, { $page }
notebook-highlight-spoken-note = { $highlight }. Nota: { $note }
notebook-page-spoken = página { $page }
notebook-page-estimated-spoken = aproximadamente página { $page }
notebook-percent-spoken = aproximadamente al { $percent } %
notebook-highlight-spoken-keys = { $highlight }. { $keys }
notebook-highlight-keys = Las teclas de flecha arriba y abajo van de resaltado en resaltado, y Retorno va a sus acciones.
notebook-highlight-start = { $start }…
notebook-highlight-action = { $action }: “{ $highlight }”
notebook-export-format = { $format }…
notebook-export-count = { $count ->
    [one] Exportar 1 resaltado
    [many] Exportar { $count } de resaltados
   *[other] Exportar { $count } resaltados
}
notebook-highlight-colour = Color: { $colour }
notebook-colour-menu = Color
notebook-book-first-row = { $highlight } Mayús+Tab va a Abrir en Cuaderno, Exportar y Copiar todo.

notebook-words = { $count ->
    [one] 1 palabra
    [many] { $count } de palabras
   *[other] { $count } palabras
}
notebook-all-words = { $count ->
    [one] 1 palabra
    [many] { $count } de palabras
   *[other] { $count } palabras
} · todas las bibliotecas
notebook-all-books = Todos los libros
notebook-words-loading = Cargando…
notebook-words-not-loaded = No se pudieron cargar las palabras
notebook-no-words-yet = Aún no hay palabras
notebook-no-words-help = Mantén presionada una palabra en el lector para consultarla y luego guárdala en Mis palabras.
notebook-no-words-help-sync = Mantén presionada una palabra en el lector para consultarla y luego guárdala en Mis palabras. Las palabras guardadas en un Kobo o un Kindle llegan con una sincronización: revisa Dispositivo → { -brand-name } en la página Sincronización.
notebook-go-to-sync = Ir a Sincronización
notebook-no-words-hold = Ninguna palabra contiene “{ $query }”.
notebook-words-order = Más recientes primero · haz clic en una palabra para ver su entrada completa
notebook-copy-all-words = Copiar todo
notebook-term-in-book = en { $title }
notebook-no-entry = { $system ->
    [mac] No hay ninguna entrada en los diccionarios de esta Mac.
   *[other] No hay ninguna entrada en los diccionarios de este equipo.
}
notebook-no-dictionary = No hay ningún diccionario listo. Descarga uno en Ajustes › Lectura › Consultar.
notebook-remove-words = { $count ->
    [0] Quitar
    [one] Quitar
    [many] Quitar { $count } de palabras
   *[other] Quitar { $count } palabras
}
notebook-remove-words-name = { $count ->
    [0] Quitar { $word }
    [one] Quitar { $word }
    [many] Quitar { $count } de palabras de { $word }
   *[other] Quitar { $count } palabras de { $word }
}
notebook-word-remove-keys = Tab va a { $remove }.
notebook-word-description = { $sense } { $keys }
notebook-words-removed = { $count ->
    [one] Se quitó { $word } de Mis palabras.
    [many] Se quitaron de Mis palabras { $count } de palabras de { $word }.
   *[other] Se quitaron de Mis palabras { $count } palabras de { $word }.
}
notebook-not-exported = No se exportaron los resaltados. { $reason }
notebook-word-not-spoken = No se pronunció la palabra. { $reason }
notebook-words-not-loaded-reason = No se pudieron cargar las palabras. { $reason }
