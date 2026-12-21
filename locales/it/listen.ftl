## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Narrazione
# The note beside "Narration" in the voice menu.
listen-narration-source = Dal libro
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Narrazione · Dal libro
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Narrazione, dal libro
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice } (Automatica)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = Preparazione in corso · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = Scarica
listen-try-again = Riprova
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = Ancora nessuna voce in { $language }.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, sotto licenza{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = Voci in { $language }
listen-picker-note = I libri in { $language } usano la voce con il segno di spunta. Un libro può avere una voce propria in Modifica dettagli.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = I libri in { $language } usano la voce con il segno di spunta, anche “{ $title }”. Un libro può avere una voce propria in Modifica dettagli.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = I libri in { $language } usano la voce con il segno di spunta. “{ $title }” ha una voce propria, { $voice }: puoi cambiarla nel menu Voce della barra di riproduzione.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · aggiunge anche voci in { $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } per ogni voce
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Più lenta su questo Mac: può fermarsi mentre si prepara
   *[other] Più lenta su questo computer: può fermarsi mentre si prepara
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] I libri vengono letti ad alta voce su questo Mac, senza rete.
   *[other] I libri vengono letti ad alta voce su questo computer, senza rete.
}
# The note on looked-up words under the list.
listen-words-note = Anche le parole cercate usano queste voci. Senza una voce, usano la voce di sistema.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Fine capitolo tra meno di 1 min
listen-chapter-left-hours = Fine capitolo tra { $hours } h { $minutes } min
listen-chapter-left-minutes = Fine capitolo tra { $minutes } min
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = Preparazione della voce…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] Vuoi ascoltare con una voce naturale in { $language }?
   *[standard] Vuoi ascoltare con una voce standard in { $language }?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] Legge su questo Mac, senza rete.
   *[other] Legge su questo computer, senza rete.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] Legge su questo Mac, senza rete, e aggiunge voci in { $languages }.
   *[other] Legge su questo computer, senza rete, e aggiunge voci in { $languages }.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Download di una voce naturale in { $language }
   *[standard] Download di una voce standard in { $language }
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Creazione dell’audiolibro · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Avvio in corso…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = Tempo rimanente: circa { $hours } h
listen-audiobook-left-minutes = Tempo rimanente: circa { $minutes } min
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Audiolibro interrotto vicino all’inizio
   *[other] Audiolibro interrotto: { $percent }%
}
# The muted line under it.
listen-audiobook-stopped-note = L’audio creato finora è conservato.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Continua
listen-audiobook-ready = Audiolibro pronto · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Creazione dell’audiolibro in corso
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = L’audiolibro di tutto il libro è pronto: { $size }. Il pulsante “Ascolta nel lettore” lo riproduce.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = L’audiolibro di “{ $title }” è pronto: { $size }. Il pulsante “Ascolta nel lettore” nella pagina del libro lo riproduce.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = L’audiolibro di “{ $title }” non è stato creato. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = Si ascolta solo in { -brand-name }, non in altre app.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = L’audiolibro si ascolta solo con la voce { $voice }. Con un’altra voce, la lettura non usa l’audiolibro.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Voce: { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = voce: { $voice }
listen-voice-automatic-spoken = voce: { $voice } (Automatica)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = Prima scarica una voce nelle Impostazioni
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Crea audiolibro…
listen-create-audiobook = Crea audiolibro
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = Vuoi rimuovere l’audiolibro di “{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Rimuovendolo, liberi { $size } su questo Mac. Puoi crearlo di nuovo.
   *[other] Rimuovendolo, liberi { $size } su questo computer. Puoi crearlo di nuovo.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Interrompi
listen-audiobook-listen = Ascolta nel lettore
listen-audiobook-remove = Rimuovi…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Rimuovi audiolibro
listen-audiobook-alert-cancel = Annulla
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Crea audiolibro
listen-voice-sheet-note = { -brand-name } legge in anticipo tutto il libro con questa voce, così “Ascolta nel lettore” parte subito, anche offline. L’audiolibro si ascolta solo in { -brand-name }. Il libro usa questa voce anche nel lettore.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } legge in anticipo tutto il libro con questa voce, così “Ascolta nel lettore” parte subito, anche offline. L’audiolibro si ascolta solo in { -brand-name }. Il libro usa questa voce anche nel lettore. Un’altra voce fa ripartire l’audiolibro da capo ed elimina la parte già creata con { $voice } ({ $percent }%).
listen-voice-sheet-other = Altre voci: Impostazioni › Lettura › Ascolto.
listen-voice-sheet-cancel = Annulla
listen-voice-sheet-create = Crea audiolibro
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. La voce che legge l’audiolibro. Il libro la usa anche nel lettore. L’audiolibro contiene tutto il libro. I tasti freccia scelgono la voce. Altre voci: Impostazioni › Lettura › Ascolto.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Crea un audiolibro di tutto il libro, con la voce con il segno di spunta.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Interrompi
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = Vuoi rimuovere { $size }?
listen-picker-cancel = Annulla
listen-picker-remove = Rimuovi
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Rimuovi le voci naturali…
   *[standard] Rimuovi le voci standard…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = Rimuovi { $voice }…
# The mark of a group whose download is ready.
listen-picker-ready = Pronto
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Interrompi l’esempio
listen-picker-play-sample = Riproduci un esempio
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Interrompi l’esempio di { $voice }
listen-picker-play-sample-spoken = Riproduci un esempio di { $voice }
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Non ancora scaricata. Tab porta al suo pulsante Scarica.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = Scarica { $voice }, { $size }
listen-picker-try-again-voice-spoken = Riprova a scaricare { $voice }
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = I libri in { $language } usano { $voice }, { $accent }, a meno che un libro non abbia una voce propria.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = Nessuna voce in { $language } è ancora pronta.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = Freccia su e freccia giù passano da una voce all’altra e Spazio ne sceglie una. Il pulsante prima di una voce riproduce il suo esempio.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Finché non scegli una voce qui, un libro con un’altra grafia riceve la voce del suo accento.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Voci naturali: un download di { $size } che aggiunge anche voci in { $languages }
listen-picker-natural-alone-spoken = Voci naturali: un download di { $size }
listen-picker-standard-spoken = Voci standard: { $sizes } per ogni voce
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Voci naturali: pronte
listen-picker-done = Fine
