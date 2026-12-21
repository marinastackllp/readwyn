## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Vertonung
# The note beside "Narration" in the voice menu.
listen-narration-source = Aus dem Buch
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Vertonung · Aus dem Buch
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Vertonung, aus dem Buch
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice } (Automatisch)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = Wird vorbereitet · { $percent } %
# The button of a download that has not started, and of a download that failed.
listen-download = Herunterladen
listen-try-again = Erneut versuchen
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = Noch keine Stimmen für { $language }.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, unter{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = Stimmen für { $language }
listen-picker-note = Bücher auf { $language } verwenden die Stimme mit dem Häkchen. Ein Buch kann unter „Details bearbeiten“ eine eigene Stimme haben.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = Bücher auf { $language } verwenden die Stimme mit dem Häkchen, auch „{ $title }“. Ein Buch kann unter „Details bearbeiten“ eine eigene Stimme haben.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = Bücher auf { $language } verwenden die Stimme mit dem Häkchen. „{ $title }“ hat eine eigene Stimme, { $voice }: Ändere sie im Stimmenmenü der Wiedergabeleiste.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · fügt auch { $languages } hinzu
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } pro Stimme
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Langsamer auf diesem Mac: kann beim Vorbereiten pausieren
   *[other] Langsamer auf diesem Computer: kann beim Vorbereiten pausieren
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] Bücher werden auf diesem Mac vorgelesen, ohne Netzwerk.
   *[other] Bücher werden auf diesem Computer vorgelesen, ohne Netzwerk.
}
# The note on looked-up words under the list.
listen-words-note = Nachgeschlagene Wörter verwenden ebenfalls diese Stimmen. Ohne eine davon verwenden sie die Systemstimme.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Weniger als 1 Min. im Kapitel übrig
listen-chapter-left-hours = { $hours } Std. { $minutes } Min. im Kapitel übrig
listen-chapter-left-minutes = { $minutes } Min. im Kapitel übrig
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = Stimme wird vorbereitet …
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] Mit einer natürlichen Stimme für { $language } anhören?
   *[standard] Mit einer Standardstimme für { $language } anhören?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] Sie liest auf diesem Mac vor, ohne Netzwerk.
   *[other] Sie liest auf diesem Computer vor, ohne Netzwerk.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] Sie liest auf diesem Mac vor, ohne Netzwerk, und fügt { $languages } hinzu.
   *[other] Sie liest auf diesem Computer vor, ohne Netzwerk, und fügt { $languages } hinzu.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Eine natürliche Stimme für { $language } wird heruntergeladen
   *[standard] Eine Standardstimme für { $language } wird heruntergeladen
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Hörbuch wird erstellt · { $percent } %
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Wird gestartet …
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = Etwa { $hours } Std. übrig
listen-audiobook-left-minutes = Etwa { $minutes } Min. übrig
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Hörbuch kurz nach dem Anfang gestoppt
   *[other] Hörbuch bei { $percent } % gestoppt
}
# The muted line under it.
listen-audiobook-stopped-note = Das bisherige Audio bleibt gespeichert.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Fortsetzen
listen-audiobook-ready = Hörbuch bereit · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Hörbuch wird erstellt
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = Das Hörbuch des ganzen Buchs ist bereit: { $size }. Die Schaltfläche „In der Leseansicht anhören“ gibt das Hörbuch wieder.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = Das Hörbuch von „{ $title }“ ist bereit: { $size }. Die Schaltfläche „In der Leseansicht anhören“ in seiner Buchansicht gibt das Hörbuch wieder.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = Das Hörbuch von „{ $title }“ wurde nicht erstellt. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = Es läuft nur in { -brand-name }, nicht in anderen Apps.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = Das Hörbuch läuft nur mit der Stimme { $voice }. Eine andere Stimme liest ohne das Hörbuch vor.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Gelesen von { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = Stimme: { $voice }
listen-voice-automatic-spoken = Stimme: { $voice } (Automatisch)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = Lade zuerst eine Stimme in den Einstellungen herunter
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Hörbuch erstellen …
listen-create-audiobook = Hörbuch erstellen
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = Hörbuch von „{ $title }“ entfernen?
listen-audiobook-remove-text = { $system ->
    [mac] Dadurch werden { $size } auf diesem Mac frei. Du kannst es erneut erstellen.
   *[other] Dadurch werden { $size } auf diesem Computer frei. Du kannst es erneut erstellen.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Stoppen
listen-audiobook-listen = In der Leseansicht anhören
listen-audiobook-remove = Entfernen …
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Hörbuch entfernen
listen-audiobook-alert-cancel = Abbrechen
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Hörbuch erstellen
listen-voice-sheet-note = { -brand-name } bereitet das ganze Buch vorab mit dieser Stimme vor, damit „Anhören“ in der Leseansicht sofort startet, auch offline. Das Hörbuch läuft nur in { -brand-name }. Das Buch verwendet diese Stimme auch in der Leseansicht.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } bereitet das ganze Buch vorab mit dieser Stimme vor, damit „Anhören“ in der Leseansicht sofort startet, auch offline. Das Hörbuch läuft nur in { -brand-name }. Das Buch verwendet diese Stimme auch in der Leseansicht. Mit einer anderen Stimme beginnt das Hörbuch von vorn, und die bereits mit { $voice } erstellten { $percent } % werden entfernt.
listen-voice-sheet-other = Andere Stimmen: Einstellungen › Lesen › Anhören.
listen-voice-sheet-cancel = Abbrechen
listen-voice-sheet-create = Hörbuch erstellen
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. Die Stimme, die das Hörbuch spricht. Das Buch verwendet sie auch in der Leseansicht. Das Hörbuch enthält das ganze Buch. Die Pfeiltasten wählen die Stimme. Andere Stimmen: Einstellungen › Lesen › Anhören.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Erstellt ein Hörbuch des ganzen Buchs mit der Stimme mit dem Häkchen.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Stoppen
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = { $size } entfernen?
listen-picker-cancel = Abbrechen
listen-picker-remove = Entfernen
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Natürliche Stimmen entfernen …
   *[standard] Standardstimmen entfernen …
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = { $voice } entfernen …
# The mark of a group whose download is ready.
listen-picker-ready = Bereit
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Hörprobe stoppen
listen-picker-play-sample = Hörprobe wiedergeben
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Hörprobe von { $voice } stoppen
listen-picker-play-sample-spoken = Hörprobe von { $voice } wiedergeben
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Noch nicht heruntergeladen. Tab führt zu ihrer Schaltfläche „Herunterladen“.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = { $voice } herunterladen, { $size }
listen-picker-try-again-voice-spoken = Herunterladen von { $voice } erneut versuchen
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = Bücher auf { $language } verwenden { $voice }, { $accent }, sofern ein Buch keine eigene Stimme hat.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = Noch ist keine Stimme für { $language } bereit.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = Die Pfeiltasten nach oben und unten führen von Stimme zu Stimme, und die Leertaste wählt eine. Die Schaltfläche vor einer Stimme gibt ihre Hörprobe wieder.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Bis du hier eine Stimme wählst, erhält ein Buch in einer anderen Schreibweise die Stimme seines Akzents.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Natürliche Stimmen: ein Download von { $size }, der auch { $languages } hinzufügt
listen-picker-natural-alone-spoken = Natürliche Stimmen: ein Download von { $size }
listen-picker-standard-spoken = Standardstimmen: { $sizes } pro Stimme
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Natürliche Stimmen: bereit
listen-picker-done = Fertig
