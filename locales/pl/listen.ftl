## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Narracja
# The note beside "Narration" in the voice menu.
listen-narration-source = Z książki
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Narracja · Z książki
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Narracja, z książki
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice } (Automatycznie)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = Przygotowywanie · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = Pobierz
listen-try-again = Spróbuj ponownie
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = Nie ma jeszcze głosów (język { $language }).
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, na licencji{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = Głosy: { $language }
listen-picker-note = Książki (język { $language }) używają zaznaczonego głosu. Książka może mieć własny głos, ustawiony w oknie „Edytuj szczegóły”.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = Książki (język { $language }) używają zaznaczonego głosu, także książka „{ $title }”. Książka może mieć własny głos, ustawiony w oknie „Edytuj szczegóły”.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = Książki (język { $language }) używają zaznaczonego głosu. Książka „{ $title }” ma własny głos { $voice }: zmienisz go w menu głosu odtwarzacza.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · dodaje też języki: { $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } na każdy głos
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Wolniejszy na tym Macu: może się zatrzymywać podczas przygotowywania
   *[other] Wolniejszy na tym komputerze: może się zatrzymywać podczas przygotowywania
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] Książki są czytane na głos na tym Macu, bez sieci.
   *[other] Książki są czytane na głos na tym komputerze, bez sieci.
}
# The note on looked-up words under the list.
listen-words-note = Słowa sprawdzane w słowniku też używają tych głosów. Jeśli nie ma takiego głosu, używają głosu systemowego.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Do końca rozdziału: mniej niż 1 min
listen-chapter-left-hours = Do końca rozdziału: { $hours } godz. { $minutes } min
listen-chapter-left-minutes = Do końca rozdziału: { $minutes } min
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = Przygotowywanie głosu…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] Słuchać naturalnego głosu (język { $language })?
   *[standard] Słuchać standardowego głosu (język { $language })?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] Głos czyta na tym Macu, bez sieci.
   *[other] Głos czyta na tym komputerze, bez sieci.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] Głos czyta na tym Macu, bez sieci, i dodaje języki: { $languages }.
   *[other] Głos czyta na tym komputerze, bez sieci, i dodaje języki: { $languages }.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Pobieranie naturalnego głosu (język { $language })
   *[standard] Pobieranie standardowego głosu (język { $language })
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Tworzenie audiobooka · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Rozpoczynanie…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = Pozostało ok. { $hours } godz.
listen-audiobook-left-minutes = Pozostało ok. { $minutes } min
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Audiobook zatrzymany blisko początku
   *[other] Audiobook zatrzymany przy { $percent }%
}
# The muted line under it.
listen-audiobook-stopped-note = Dotychczasowe nagranie zostaje zachowane.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Kontynuuj
listen-audiobook-ready = Audiobook gotowy · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Tworzenie audiobooka
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = Audiobook całej książki jest gotowy: { $size }. Odtworzy go przycisk „Słuchaj w widoku czytania”.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = Audiobook książki „{ $title }” jest gotowy: { $size }. Odtworzy go przycisk „Słuchaj w widoku czytania” na karcie tej książki.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = Audiobook książki „{ $title }” nie został utworzony. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = Można go odtworzyć tylko w aplikacji { -brand-name }, nie w innych aplikacjach.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = Audiobook działa tylko z głosem { $voice }. Inny głos czyta bez audiobooka.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Czyta: { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = głos: { $voice }
listen-voice-automatic-spoken = głos: { $voice } (Automatycznie)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = Najpierw pobierz głos w Ustawieniach
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Utwórz audiobook…
listen-create-audiobook = Utwórz audiobook
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = Usunąć audiobook książki „{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Audiobook ({ $size }) zostanie usunięty z tego Maca. Możesz utworzyć go ponownie.
   *[other] Audiobook ({ $size }) zostanie usunięty z tego komputera. Możesz utworzyć go ponownie.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Zatrzymaj
listen-audiobook-listen = Słuchaj w widoku czytania
listen-audiobook-remove = Usuń…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Usuń audiobook
listen-audiobook-alert-cancel = Anuluj
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Utwórz audiobook
listen-voice-sheet-note = { -brand-name } przygotowuje z wyprzedzeniem całą książkę tym głosem, więc przycisk „Słuchaj w widoku czytania” odtwarza ją od razu, także offline. Audiobook działa tylko w aplikacji { -brand-name }. Książka używa tego głosu także w widoku czytania.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } przygotowuje z wyprzedzeniem całą książkę tym głosem, więc przycisk „Słuchaj w widoku czytania” odtwarza ją od razu, także offline. Audiobook działa tylko w aplikacji { -brand-name }. Książka używa tego głosu także w widoku czytania. Inny głos tworzy audiobook od nowa, a już utworzona część ({ $percent }%, głos { $voice }) zostaje usunięta.
listen-voice-sheet-other = Inne głosy: Ustawienia › Czytanie › Słuchanie.
listen-voice-sheet-cancel = Anuluj
listen-voice-sheet-create = Utwórz audiobook
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. Głos, który czyta audiobook. Książka używa go także w widoku czytania. Audiobook zawiera całą książkę. Klawisze strzałek wybierają głos. Inne głosy: Ustawienia › Czytanie › Słuchanie.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Tworzy audiobook całej książki zaznaczonym głosem.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Zatrzymaj
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = Usunąć { $size }?
listen-picker-cancel = Anuluj
listen-picker-remove = Usuń
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Usuń głosy naturalne…
   *[standard] Usuń głosy standardowe…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = Usuń głos { $voice }…
# The mark of a group whose download is ready.
listen-picker-ready = Gotowe
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Zatrzymaj próbkę
listen-picker-play-sample = Odtwórz próbkę
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Zatrzymaj próbkę głosu { $voice }
listen-picker-play-sample-spoken = Odtwórz próbkę głosu { $voice }
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Jeszcze nie pobrano. Klawisz Tab przechodzi do przycisku „Pobierz”.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = Pobierz głos { $voice }, { $size }
listen-picker-try-again-voice-spoken = Spróbuj ponownie pobrać głos { $voice }
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = Książki (język { $language }) używają głosu { $voice }, { $accent }, chyba że książka ma własny głos.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = Nie ma jeszcze gotowego głosu (język { $language }).
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = Klawisze strzałek w górę i w dół przechodzą od głosu do głosu, a spacja wybiera głos. Przycisk przed głosem odtwarza jego próbkę.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Dopóki nie wybierzesz tu głosu, książka w innej pisowni dostaje głos z akcentem tej pisowni.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Głosy naturalne: jedno pobieranie ({ $size }), które dodaje też języki: { $languages }
listen-picker-natural-alone-spoken = Głosy naturalne: jedno pobieranie ({ $size })
listen-picker-standard-spoken = Głosy standardowe: { $sizes } na każdy głos
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Głosy naturalne: gotowe
listen-picker-done = Gotowe
