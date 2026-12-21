## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Narração
# The note beside "Narration" in the voice menu.
listen-narration-source = Do livro
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Narração · Do livro
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Narração, do livro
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
listen-getting-ready = Preparando · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = Baixar
listen-try-again = Tentar novamente
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = Ainda não há vozes em { $language }.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, sob{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = Vozes em { $language }
listen-picker-note = Os livros em { $language } usam a voz marcada. Um livro pode ter sua própria voz em Editar detalhes.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = Os livros em { $language } usam a voz marcada, inclusive “{ $title }”. Um livro pode ter sua própria voz em Editar detalhes.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = Os livros em { $language } usam a voz marcada. “{ $title }” tem sua própria voz, { $voice }: altere-⁠a no menu de voz da barra de reprodução.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · também adiciona { $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } por voz
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Mais lenta neste Mac: pode pausar enquanto se prepara
   *[other] Mais lenta neste computador: pode pausar enquanto se prepara
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] Os livros são lidos em voz alta neste Mac, sem rede.
   *[other] Os livros são lidos em voz alta neste computador, sem rede.
}
# The note on looked-up words under the list.
listen-words-note = As palavras consultadas também usam estas vozes. Sem uma delas, usam a voz do sistema.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Menos de 1 min até o fim do capítulo
listen-chapter-left-hours = { $hours } h { $minutes } min até o fim do capítulo
listen-chapter-left-minutes = { $minutes } min até o fim do capítulo
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = Preparando a voz…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] Deseja ouvir com uma voz natural em { $language }?
   *[standard] Deseja ouvir com uma voz padrão em { $language }?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] A voz lê neste Mac, sem rede.
   *[other] A voz lê neste computador, sem rede.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] A voz lê neste Mac, sem rede, e adiciona { $languages }.
   *[other] A voz lê neste computador, sem rede, e adiciona { $languages }.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Baixando uma voz natural em { $language }
   *[standard] Baixando uma voz padrão em { $language }
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Criando audiolivro · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Iniciando…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = Tempo restante: cerca de { $hours } h
listen-audiobook-left-minutes = Tempo restante: cerca de { $minutes } min
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Audiolivro parado perto do início
   *[other] Audiolivro parado em { $percent }%
}
# The muted line under it.
listen-audiobook-stopped-note = O áudio feito até agora é mantido.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Continuar
listen-audiobook-ready = Audiolivro pronto · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Criando o audiolivro
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = O audiolivro do livro inteiro está pronto: { $size }. O botão “Ouvir no leitor” o reproduz.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = O audiolivro de “{ $title }” está pronto: { $size }. O botão “Ouvir no leitor” da ficha do livro o reproduz.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = O audiolivro de “{ $title }” não foi criado. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = Ele só toca no { -brand-name }, não em outros apps.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = O audiolivro só toca na voz { $voice }. Outra voz lê sem ele.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Lido por { $voice }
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
listen-first-download-voice = Primeiro baixe uma voz nos Ajustes
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Criar audiolivro…
listen-create-audiobook = Criar audiolivro
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = Remover o audiolivro de “{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Isso libera { $size } neste Mac. Você pode criá-⁠lo novamente.
   *[other] Isso libera { $size } neste computador. Você pode criá-⁠lo novamente.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Parar
listen-audiobook-listen = Ouvir no leitor
listen-audiobook-remove = Remover…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Remover audiolivro
listen-audiobook-alert-cancel = Cancelar
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Criar audiolivro
listen-voice-sheet-note = O { -brand-name } lê o livro inteiro com antecedência nesta voz, para que “Ouvir” no leitor toque na hora, também offline. O audiolivro só toca no { -brand-name }. O livro também usa esta voz no leitor.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = O { -brand-name } lê o livro inteiro com antecedência nesta voz, para que “Ouvir” no leitor toque na hora, também offline. O audiolivro só toca no { -brand-name }. O livro também usa esta voz no leitor. Outra voz começa o audiolivro novamente, e os { $percent }% feitos na voz { $voice } são descartados.
listen-voice-sheet-other = Outras vozes: Ajustes › Leitura › Ouvir.
listen-voice-sheet-cancel = Cancelar
listen-voice-sheet-create = Criar audiolivro
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. A voz que lê o audiolivro. O livro também a usa no leitor. O audiolivro contém o livro inteiro. As teclas de seta escolhem a voz. Outras vozes: Ajustes › Leitura › Ouvir.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Cria um audiolivro do livro inteiro, na voz marcada.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Parar
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = Remover { $size }?
listen-picker-cancel = Cancelar
listen-picker-remove = Remover
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Remover as vozes naturais…
   *[standard] Remover as vozes padrão…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = Remover { $voice }…
# The mark of a group whose download is ready.
listen-picker-ready = Pronto
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Parar a amostra
listen-picker-play-sample = Reproduzir uma amostra
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Parar a amostra de { $voice }
listen-picker-play-sample-spoken = Reproduzir uma amostra de { $voice }
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Ainda não baixada. Tab vai para o botão “Baixar” dela.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = Baixar { $voice }, { $size }
listen-picker-try-again-voice-spoken = Tentar baixar { $voice } novamente
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = Os livros em { $language } usam { $voice }, { $accent }, a menos que um livro tenha sua própria voz.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = Nenhuma voz em { $language } está pronta ainda.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = As teclas de seta para cima e para baixo passam de uma voz a outra, e Espaço escolhe uma. O botão antes de uma voz reproduz a amostra dela.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Até você escolher uma voz aqui, um livro em outra grafia recebe a voz do sotaque dessa grafia.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Vozes naturais: um download de { $size } que também adiciona { $languages }
listen-picker-natural-alone-spoken = Vozes naturais: um download de { $size }
listen-picker-standard-spoken = Vozes padrão: { $sizes } por voz
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Vozes naturais: prontas
listen-picker-done = OK
