## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Narración
# The note beside "Narration" in the voice menu.
listen-narration-source = Del libro
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Narración · Del libro
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Narración, del libro
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice } (Automática)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = Preparando · { $percent } %
# The button of a download that has not started, and of a download that failed.
listen-download = Descargar
listen-try-again = Reintentar
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = Aún no hay voces en { $language }.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, bajo{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = Voces en { $language }
listen-picker-note = Los libros en { $language } usan la voz marcada. Un libro puede tener su propia voz en Editar detalles.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = Los libros en { $language } usan la voz marcada, también “{ $title }”. Un libro puede tener su propia voz en Editar detalles.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = Los libros en { $language } usan la voz marcada. “{ $title }” tiene su propia voz, { $voice }: cámbiala en el menú de voces del reproductor.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · también agrega { $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } por voz
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Más lenta en esta Mac: puede pausar mientras se prepara
   *[other] Más lenta en este equipo: puede pausar mientras se prepara
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] Los libros se leen en voz alta en esta Mac, sin conexión.
   *[other] Los libros se leen en voz alta en este equipo, sin conexión.
}
# The note on looked-up words under the list.
listen-words-note = Las palabras consultadas también usan estas voces. Si no hay ninguna, usan la voz del sistema.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Tiempo restante del capítulo: menos de 1 min
listen-chapter-left-hours = Tiempo restante del capítulo: { $hours } h { $minutes } min
listen-chapter-left-minutes = Tiempo restante del capítulo: { $minutes } min
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = Preparando la voz…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] ¿Quieres escuchar con una voz natural en { $language }?
   *[standard] ¿Quieres escuchar con una voz estándar en { $language }?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] Lee en esta Mac, sin conexión.
   *[other] Lee en este equipo, sin conexión.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] Lee en esta Mac, sin conexión, y agrega { $languages }.
   *[other] Lee en este equipo, sin conexión, y agrega { $languages }.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Descargando una voz natural en { $language }
   *[standard] Descargando una voz estándar en { $language }
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Creando el audiolibro · { $percent } %
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Iniciando…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = Tiempo restante: aprox. { $hours } h
listen-audiobook-left-minutes = Tiempo restante: aprox. { $minutes } min
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Audiolibro detenido cerca del principio
   *[other] Audiolibro detenido al { $percent } %
}
# The muted line under it.
listen-audiobook-stopped-note = El audio creado hasta ahora se conserva.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Continuar
listen-audiobook-ready = Audiolibro listo · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Creando el audiolibro
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = El audiolibro de todo el libro está listo: { $size }. El botón Escuchar del lector lo reproduce.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = El audiolibro de “{ $title }” está listo: { $size }. El botón Escuchar del lector de su ficha lo reproduce.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = No se creó el audiolibro de “{ $title }”. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = Solo se reproduce en { -brand-name }, no en otras apps.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = El audiolibro solo se reproduce con { $voice }. Otra voz lee sin él.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Leído por { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = voz: { $voice }
listen-voice-automatic-spoken = voz: { $voice } (Automática)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = Primero descarga una voz en Ajustes
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Crear audiolibro…
listen-create-audiobook = Crear audiolibro
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = ¿Quitar el audiolibro de “{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Quitarlo libera { $size } en esta Mac. Puedes volver a crearlo.
   *[other] Quitarlo libera { $size } en este equipo. Puedes volver a crearlo.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Detener
listen-audiobook-listen = Escuchar en el lector
listen-audiobook-remove = Quitar…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Quitar audiolibro
listen-audiobook-alert-cancel = Cancelar
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Crear audiolibro
listen-voice-sheet-note = { -brand-name } lee todo el libro por adelantado con esta voz, para que “Escuchar” suene al instante en el lector, también sin conexión. El audiolibro solo se reproduce en { -brand-name }. El libro también usa esta voz en el lector.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } lee todo el libro por adelantado con esta voz, para que “Escuchar” suene al instante en el lector, también sin conexión. El audiolibro solo se reproduce en { -brand-name }. El libro también usa esta voz en el lector. Otra voz vuelve a empezar el audiolibro, y se pierde el { $percent } % creado con { $voice }.
listen-voice-sheet-other = Otras voces: Ajustes › Lectura › Escuchar.
listen-voice-sheet-cancel = Cancelar
listen-voice-sheet-create = Crear audiolibro
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. La voz que lee el audiolibro. El libro también la usa en el lector. El audiolibro contiene todo el libro. Las teclas de flecha eligen la voz. Otras voces: Ajustes › Lectura › Escuchar.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Crea un audiolibro de todo el libro con la voz marcada.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Detener
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = ¿Quitar { $size }?
listen-picker-cancel = Cancelar
listen-picker-remove = Quitar
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Quitar las voces naturales…
   *[standard] Quitar las voces estándares…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = Quitar { $voice }…
# The mark of a group whose download is ready.
listen-picker-ready = Listo
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Detener la muestra
listen-picker-play-sample = Reproducir una muestra
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Detener la muestra de { $voice }
listen-picker-play-sample-spoken = Reproducir una muestra de { $voice }
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Aún sin descargar. Tab va a su botón Descargar.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = Descargar { $voice }, { $size }
listen-picker-try-again-voice-spoken = Reintentar la descarga de { $voice }
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = Los libros en { $language } usan { $voice }, { $accent }, salvo que un libro tenga su propia voz.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = Aún no hay ninguna voz lista en { $language }.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = Las teclas de flecha arriba y abajo van de voz en voz, y Espacio elige una. El botón que hay antes de una voz reproduce su muestra.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Hasta que elijas una voz aquí, un libro con otra ortografía recibe la voz de su acento.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Voces naturales: una descarga de { $size } que también agrega { $languages }
listen-picker-natural-alone-spoken = Voces naturales: una descarga de { $size }
listen-picker-standard-spoken = Voces estándares: { $sizes } por voz
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Voces naturales: listas
listen-picker-done = Listo
