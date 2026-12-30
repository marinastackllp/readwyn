## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Narration
# The note beside "Narration" in the voice menu.
listen-narration-source = From the book
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Narration · From the book
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Narration, from the book
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice } (Automatic)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = Getting it ready · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = Download
listen-try-again = Try again
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = No voices for { $language } yet.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, under{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = { $language } voices
listen-picker-note = { $language } books use the voice with the check. A book can have its own voice in Edit details.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too.
listen-picker-note-book = { $language } books use the voice with the check, “{ $title }” too. A book can have its own voice in Edit details.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = { $language } books use the voice with the check. “{ $title }” has its own voice, { $voice }: change it in the voice menu of the player.
# A sentence after listen-picker-note, over the reader: another voice than the voice with
# the check reads the open book now (design/quire/ReaderVoicePickerOtherVoice.dc.html).
listen-picker-voice-reads = { $voice } reads “{ $title }” now.
# A sentence after listen-picker-note, over the reader: the open book plays its recorded
# narration, not a voice (design/quire/ReaderVoicePickerNarration.dc.html).
listen-picker-narration-plays = “{ $title }” plays its own narration.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · also adds { $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } for each voice
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Slower on this Mac: can pause while it prepares
   *[other] Slower on this computer: can pause while it prepares
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] Books are read aloud on this Mac, with no network.
   *[other] Books are read aloud on this computer, with no network.
}
# The note on looked-up words under the list.
listen-words-note = Looked-up words use these voices too. Without one, they use the system voice. A German word or short phrase always uses the system voice.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Under 1 min left in chapter
listen-chapter-left-hours = { $hours } h { $minutes } min left in chapter
listen-chapter-left-minutes = { $minutes } min left in chapter
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = Preparing the voice…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] Listen with a natural { $language } voice?
   *[standard] Listen with a standard { $language } voice?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] It reads on this Mac with no network.
   *[other] It reads on this computer with no network.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] It reads on this Mac with no network, and adds { $languages }.
   *[other] It reads on this computer with no network, and adds { $languages }.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Downloading a natural { $language } voice
   *[standard] Downloading a standard { $language } voice
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Creating audiobook · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Starting…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = About { $hours } h left
listen-audiobook-left-minutes = About { $minutes } min left
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Audiobook stopped near the start
   *[other] Audiobook stopped at { $percent }%
}
# The muted line under it.
listen-audiobook-stopped-note = The audio so far is kept.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Continue
listen-audiobook-ready = Audiobook ready · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Creating the audiobook
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = The audiobook of the whole book is ready: { $size }. The button Listen in the reader plays it.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = The audiobook of “{ $title }” is ready: { $size }. The button Listen in the reader of its page plays it.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = The audiobook of “{ $title }” was not made. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = It plays only in { -brand-name }, not in other apps.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = The audiobook plays only in { $voice }. Another voice reads without it.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Read by { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = voice: { $voice }
listen-voice-automatic-spoken = voice: { $voice } (Automatic)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = First download a voice in Settings
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Create audiobook…
listen-create-audiobook = Create audiobook
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = Remove the audiobook of “{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Its { $size } leave this Mac. You can create it again.
   *[other] Its { $size } leave this computer. You can create it again.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Stop
listen-audiobook-listen = Listen in the reader
listen-audiobook-remove = Remove…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Remove audiobook
listen-audiobook-alert-cancel = Cancel
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Create audiobook
listen-voice-sheet-note = { -brand-name } reads the whole book ahead in this voice, so Listen in the reader plays at once, also offline. The audiobook plays only in { -brand-name }. The book uses this voice in the reader too.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } reads the whole book ahead in this voice, so Listen in the reader plays at once, also offline. The audiobook plays only in { -brand-name }. The book uses this voice in the reader too. Another voice starts the audiobook again, and the { $percent }% made in { $voice } goes.
listen-voice-sheet-other = Other voices: Settings › Reading › Listen.
listen-voice-sheet-cancel = Cancel
listen-voice-sheet-create = Create audiobook
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. The voice that reads the audiobook. The book uses it in the reader too. The audiobook holds the whole book. The arrow keys choose the voice. Other voices: Settings › Reading › Listen.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Makes an audiobook of the whole book, in the voice with the check.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Stop
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = Remove { $size }?
listen-picker-cancel = Cancel
listen-picker-remove = Remove
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Remove the Natural voices…
   *[standard] Remove the Standard voices…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = Remove { $voice }…
# The error over the voice picker, or in the window after it closed, when the voices stay.
# `$reason` is one or more whole sentences: a message of fault.ftl. The message
# core-voices-not-removed shows alone.
listen-voices-not-removed = The voices were not removed. { $reason }
# The error in Settings of a language that the user added in Speak.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or a
# message of core.ftl about the language.
listen-language-not-added = The language was not added. { $reason }
# The error of Remove audiobook. core-audiobook-not-removed shows alone.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved.
listen-audiobook-not-removed = The audiobook was not removed. { $reason }
# The mark of a group whose download is ready.
listen-picker-ready = Ready
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Stop the sample
listen-picker-play-sample = Play a sample
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Stop the sample of { $voice }
listen-picker-play-sample-spoken = Play a sample of { $voice }
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Not downloaded yet. Tab goes to its Download button.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = Download { $voice }, { $size }
listen-picker-try-again-voice-spoken = Try again to download { $voice }
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = { $language } books use { $voice }, { $accent }, unless a book has its own voice.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = No { $language } voice is ready yet.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = Up and Down move from voice to voice, and Space chooses one. The button before a voice plays its sample.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Until you choose a voice here, a book in another spelling gets the voice of its accent.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Natural voices: one download of { $size } that also adds { $languages }
listen-picker-natural-alone-spoken = Natural voices: one download of { $size }
listen-picker-standard-spoken = Standard voices: { $sizes } for each voice
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Natural voices: ready
listen-picker-done = Done
# The error of Create audiobook, and the line on the page of the book.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
listen-audiobook-not-made = The audiobook was not made. { $reason }
# The error if the user stops the work on an audiobook.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
listen-audiobook-not-stopped = The audiobook was not stopped. { $reason }
# The error if an audiobook was started, stopped, or removed, and its new state did not load.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
listen-audiobook-not-loaded = { -brand-name } could not check the audiobook. { $reason }
# The error of the sample of a voice.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
listen-sample-not-played = The sample did not play. { $reason }
# The error if the user stops the sample of a voice.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
listen-sample-not-stopped = The sample did not stop. { $reason }
# The error of a list of voices.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
listen-voices-not-loaded = The voices did not load. { $reason }
