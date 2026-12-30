listen-narration = Narración
listen-narration-source = Del libro
listen-narration-line = Narración · Del libro
listen-narration-spoken = Narración, del libro
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
listen-voice-automatic = { $voice } (Automática)

listen-getting-ready = Preparando · { $percent } %
listen-download = Descargar
listen-try-again = Reintentar
listen-no-voices = Aún no hay voces en { $language }.
listen-credit = { $voices }: { $source }, bajo{ " " }
listen-credit-end = .
listen-picker-title = Voces en { $language }
listen-picker-note = Los libros en { $language } usan la voz marcada. Un libro puede tener su propia voz en Editar detalles.
listen-picker-note-book = Los libros en { $language } usan la voz marcada, también “{ $title }”. Un libro puede tener su propia voz en Editar detalles.
listen-picker-note-own-voice = Los libros en { $language } usan la voz marcada. “{ $title }” tiene su propia voz, { $voice }: cámbiala en el menú de voces del reproductor.
listen-picker-voice-reads = { $voice } lee “{ $title }” ahora.
listen-picker-narration-plays = “{ $title }” se reproduce con su propia narración.
listen-natural-note = { $size } · también agrega { $languages }
listen-standard-note = { $sizes } por voz
listen-prepares-ahead = { $system ->
    [mac] Más lenta en esta Mac: puede pausar mientras se prepara
   *[other] Más lenta en este equipo: puede pausar mientras se prepara
}
listen-speak-note = { $system ->
    [mac] Los libros se leen en voz alta en esta Mac, sin conexión.
   *[other] Los libros se leen en voz alta en este equipo, sin conexión.
}
listen-words-note = Las palabras consultadas también usan estas voces. Si no hay ninguna, usan la voz del sistema. Una palabra o expresión corta en alemán siempre usa la voz del sistema.

listen-chapter-left-under-minute = Tiempo restante del capítulo: menos de 1 min
listen-chapter-left-hours = Tiempo restante del capítulo: { $hours } h { $minutes } min
listen-chapter-left-minutes = Tiempo restante del capítulo: { $minutes } min
listen-preparing = Preparando la voz…
listen-offer-title = { $quality ->
    [natural] ¿Quieres escuchar con una voz natural en { $language }?
   *[standard] ¿Quieres escuchar con una voz estándar en { $language }?
}
listen-offer-note = { $system ->
    [mac] Lee en esta Mac, sin conexión.
   *[other] Lee en este equipo, sin conexión.
}
listen-offer-note-adds = { $system ->
    [mac] Lee en esta Mac, sin conexión, y agrega { $languages }.
   *[other] Lee en este equipo, sin conexión, y agrega { $languages }.
}
listen-downloading-title = { $quality ->
    [natural] Descargando una voz natural en { $language }
   *[standard] Descargando una voz estándar en { $language }
}

listen-audiobook-creating = Creando el audiolibro · { $percent } %
listen-audiobook-starting = Iniciando…
listen-audiobook-left-hours = Tiempo restante: aprox. { $hours } h
listen-audiobook-left-minutes = Tiempo restante: aprox. { $minutes } min
listen-audiobook-stopped = { $percent ->
    [0] Audiolibro detenido cerca del principio
   *[other] Audiolibro detenido al { $percent } %
}
listen-audiobook-stopped-note = El audio creado hasta ahora se conserva.
listen-audiobook-continue = Continuar
listen-audiobook-ready = Audiolibro listo · { $size }
listen-audiobook-creating-spoken = Creando el audiolibro
listen-audiobook-ready-spoken = El audiolibro de todo el libro está listo: { $size }. El botón Escuchar del lector lo reproduce.
listen-audiobook-ready-of = El audiolibro de “{ $title }” está listo: { $size }. El botón Escuchar del lector de su ficha lo reproduce.
listen-audiobook-failed-of = No se creó el audiolibro de “{ $title }”. { $reason }
listen-audiobook-ready-note = Solo se reproduce en { -brand-name }, no en otras apps.
listen-audiobook-voice-note = El audiolibro solo se reproduce con { $voice }. Otra voz lee sin él.
listen-read-by = Leído por { $voice }
listen-voice-spoken = voz: { $voice }
listen-voice-automatic-spoken = voz: { $voice } (Automática)
listen-create-audiobook-spoken = { $label }, { $line }
listen-first-download-voice = Primero descarga una voz en Ajustes
listen-create-audiobook-ask = Crear audiolibro…
listen-create-audiobook = Crear audiolibro
listen-audiobook-remove-title = ¿Quitar el audiolibro de “{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Quitarlo libera { $size } en esta Mac. Puedes volver a crearlo.
   *[other] Quitarlo libera { $size } en este equipo. Puedes volver a crearlo.
}
listen-audiobook-stop = Detener
listen-audiobook-listen = Escuchar en el lector
listen-audiobook-remove = Quitar…
listen-audiobook-alert-remove = Quitar audiolibro
listen-audiobook-alert-cancel = Cancelar
listen-voice-sheet-title = Crear audiolibro
listen-voice-sheet-note = { -brand-name } lee todo el libro por adelantado con esta voz, para que “Escuchar” suene al instante en el lector, también sin conexión. El audiolibro solo se reproduce en { -brand-name }. El libro también usa esta voz en el lector.
listen-voice-sheet-note-kept = { -brand-name } lee todo el libro por adelantado con esta voz, para que “Escuchar” suene al instante en el lector, también sin conexión. El audiolibro solo se reproduce en { -brand-name }. El libro también usa esta voz en el lector. Otra voz vuelve a empezar el audiolibro, y se pierde el { $percent } % creado con { $voice }.
listen-voice-sheet-other = Otras voces: Ajustes › Lectura › Escuchar.
listen-voice-sheet-cancel = Cancelar
listen-voice-sheet-create = Crear audiolibro
listen-voice-sheet-spoken = { $book }. La voz que lee el audiolibro. El libro también la usa en el lector. El audiolibro contiene todo el libro. Las teclas de flecha eligen la voz. Otras voces: Ajustes › Lectura › Escuchar.
listen-voice-sheet-create-spoken = Crea un audiolibro de todo el libro con la voz marcada.

listen-picker-stop = Detener
listen-picker-remove-ask = ¿Quitar { $size }?
listen-picker-cancel = Cancelar
listen-picker-remove = Quitar
listen-picker-remove-group = { $quality ->
    [natural] Quitar las voces naturales…
   *[standard] Quitar las voces estándares…
}
listen-picker-remove-voice = Quitar { $voice }…
listen-voices-not-removed = No se quitaron las voces. { $reason }
listen-language-not-added = No se agregó el idioma. { $reason }
listen-audiobook-not-removed = No se quitó el audiolibro. { $reason }
listen-picker-ready = Listo
listen-picker-stop-sample = Detener la muestra
listen-picker-play-sample = Reproducir una muestra
listen-picker-stop-sample-spoken = Detener la muestra de { $voice }
listen-picker-play-sample-spoken = Reproducir una muestra de { $voice }
listen-picker-voice-spoken = { $voice }, { $accent }
listen-picker-voice-not-ready = Aún sin descargar. Tab va a su botón Descargar.
listen-picker-download-voice-spoken = Descargar { $voice }, { $size }
listen-picker-try-again-voice-spoken = Reintentar la descarga de { $voice }
listen-picker-note-spoken = Los libros en { $language } usan { $voice }, { $accent }, salvo que un libro tenga su propia voz.
listen-picker-note-none-spoken = Aún no hay ninguna voz lista en { $language }.
listen-picker-keys-spoken = Las teclas de flecha arriba y abajo van de voz en voz, y Espacio elige una. El botón que hay antes de una voz reproduce su muestra.
listen-picker-automatic-spoken = Hasta que elijas una voz aquí, un libro con otra ortografía recibe la voz de su acento.
listen-picker-natural-spoken = Voces naturales: una descarga de { $size } que también agrega { $languages }
listen-picker-natural-alone-spoken = Voces naturales: una descarga de { $size }
listen-picker-standard-spoken = Voces estándares: { $sizes } por voz
listen-picker-natural-ready-spoken = Voces naturales: listas
listen-picker-done = Listo
listen-audiobook-not-made = No se creó el audiolibro. { $reason }
listen-audiobook-not-stopped = No se detuvo la creación del audiolibro. { $reason }
listen-audiobook-not-loaded = { -brand-name } no pudo comprobar el audiolibro. { $reason }
listen-sample-not-played = No se reprodujo la muestra. { $reason }
listen-sample-not-stopped = No se detuvo la muestra. { $reason }
listen-voices-not-loaded = No se pudieron cargar las voces. { $reason }
