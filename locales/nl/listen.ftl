## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Ingesproken audio
# The note beside "Narration" in the voice menu.
listen-narration-source = Uit het boek
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Ingesproken audio · Uit het boek
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Ingesproken audio, uit het boek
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
listen-getting-ready = Voorbereiden · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = Download
listen-try-again = Probeer opnieuw
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = Nog geen stemmen in het { $language }.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, onder{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = Stemmen in het { $language }
listen-picker-note = Boeken in het { $language } gebruiken de stem met het vinkje. Een boek kan een eigen stem krijgen via ‘Wijzig gegevens’.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = Boeken in het { $language } gebruiken de stem met het vinkje, ook ‘{ $title }’. Een boek kan een eigen stem krijgen via ‘Wijzig gegevens’.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = Boeken in het { $language } gebruiken de stem met het vinkje. ‘{ $title }’ heeft een eigen stem, { $voice }: wijzig die in het stemmenmenu van de afspeelbalk.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · voegt ook { $languages } toe
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } per stem
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Trager op deze Mac: kan pauzeren tijdens het voorbereiden
   *[other] Trager op deze computer: kan pauzeren tijdens het voorbereiden
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] Boeken worden voorgelezen op deze Mac, zonder netwerk.
   *[other] Boeken worden voorgelezen op deze computer, zonder netwerk.
}
# The note on looked-up words under the list.
listen-words-note = Opgezochte woorden gebruiken ook deze stemmen. Zonder stem gebruiken ze de systeemstem.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Nog minder dan 1 min in dit hoofdstuk
listen-chapter-left-hours = Nog { $hours } u { $minutes } min in dit hoofdstuk
listen-chapter-left-minutes = Nog { $minutes } min in dit hoofdstuk
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = De stem wordt voorbereid…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] Luisteren met een natuurlijke stem in het { $language }?
   *[standard] Luisteren met een standaardstem in het { $language }?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] De stem leest voor op deze Mac, zonder netwerk.
   *[other] De stem leest voor op deze computer, zonder netwerk.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] De stem leest voor op deze Mac, zonder netwerk, en voegt { $languages } toe.
   *[other] De stem leest voor op deze computer, zonder netwerk, en voegt { $languages } toe.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Een natuurlijke stem in het { $language } wordt gedownload
   *[standard] Een standaardstem in het { $language } wordt gedownload
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Luisterboek wordt gemaakt · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Starten…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = Nog ongeveer { $hours } u
listen-audiobook-left-minutes = Nog ongeveer { $minutes } min
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Luisterboek gestopt bij het begin
   *[other] Luisterboek gestopt bij { $percent }%
}
# The muted line under it.
listen-audiobook-stopped-note = De audio tot nu toe blijft bewaard.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Ga verder
listen-audiobook-ready = Luisterboek klaar · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Het luisterboek wordt gemaakt
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = Het luisterboek van het hele boek is klaar: { $size }. De knop ‘Luister in de leesweergave’ speelt het af.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = Het luisterboek van ‘{ $title }’ is klaar: { $size }. De knop ‘Luister in de leesweergave’ op het boekoverzicht speelt het af.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = Het luisterboek van ‘{ $title }’ is niet gemaakt. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = Het speelt alleen in { -brand-name }, niet in andere apps.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = Het luisterboek speelt alleen met { $voice }. Een andere stem leest voor zonder het luisterboek.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Voorgelezen door { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = stem: { $voice }
listen-voice-automatic-spoken = stem: { $voice } (Automatisch)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = Download eerst een stem in Instellingen
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Maak luisterboek…
listen-create-audiobook = Maak luisterboek
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = Luisterboek van ‘{ $title }’ weghalen?
listen-audiobook-remove-text = { $system ->
    [mac] Er komt { $size } vrij op deze Mac. Je kunt het luisterboek opnieuw maken.
   *[other] Er komt { $size } vrij op deze computer. Je kunt het luisterboek opnieuw maken.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Stop
listen-audiobook-listen = Luister in de leesweergave
listen-audiobook-remove = Haal weg…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Haal luisterboek weg
listen-audiobook-alert-cancel = Annuleer
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Maak luisterboek
listen-voice-sheet-note = { -brand-name } bereidt het hele boek vooraf voor met deze stem, zodat ‘Luister in de leesweergave’ meteen afspeelt, ook offline. Het luisterboek speelt alleen in { -brand-name }. Het boek gebruikt deze stem ook in de leesweergave.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } bereidt het hele boek vooraf voor met deze stem, zodat ‘Luister in de leesweergave’ meteen afspeelt, ook offline. Het luisterboek speelt alleen in { -brand-name }. Het boek gebruikt deze stem ook in de leesweergave. Met een andere stem begint het luisterboek opnieuw, en verdwijnt de { $percent }% die met { $voice } is gemaakt.
listen-voice-sheet-other = Andere stemmen: Instellingen › Lezen › Luisteren.
listen-voice-sheet-cancel = Annuleer
listen-voice-sheet-create = Maak luisterboek
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. De stem die het luisterboek voorleest. Het boek gebruikt deze stem ook in de leesweergave. Het luisterboek bevat het hele boek. Met de pijltoetsen kies je de stem. Andere stemmen: Instellingen › Lezen › Luisteren.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Maakt een luisterboek van het hele boek, voorgelezen door de stem met het vinkje.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Stop
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = { $size } weghalen?
listen-picker-cancel = Annuleer
listen-picker-remove = Haal weg
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Haal de natuurlijke stemmen weg…
   *[standard] Haal de standaardstemmen weg…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = Haal { $voice } weg…
# The mark of a group whose download is ready.
listen-picker-ready = Klaar
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Stop het fragment
listen-picker-play-sample = Speel fragment af
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Stop het fragment van { $voice }
listen-picker-play-sample-spoken = Speel fragment van { $voice } af
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Nog niet gedownload. Met de Tab-toets ga je naar de knop ‘Download’.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = Download { $voice }, { $size }
listen-picker-try-again-voice-spoken = Probeer { $voice } opnieuw te downloaden
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = Boeken in het { $language } gebruiken { $voice }, { $accent }, tenzij een boek een eigen stem heeft.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = Er is nog geen stem in het { $language } klaar.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = Met de pijltoetsen omhoog en omlaag ga je van stem naar stem, en met de spatiebalk kies je er een. Met de knop vóór een stem speel je het fragment ervan af.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Zolang je hier geen stem kiest, krijgt een boek in een andere spelling de stem met het bijbehorende accent.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Natuurlijke stemmen: één download van { $size } die ook { $languages } toevoegt
listen-picker-natural-alone-spoken = Natuurlijke stemmen: één download van { $size }
listen-picker-standard-spoken = Standaardstemmen: { $sizes } per stem
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Natuurlijke stemmen: klaar
listen-picker-done = Gereed
