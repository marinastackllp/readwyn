## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = Narration
# The note beside "Narration" in the voice menu.
listen-narration-source = Fournie par le livre
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = Narration · Fournie par le livre
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = Narration, fournie par le livre
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice } (Automatique)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = Préparation en cours · { $percent } %
# The button of a download that has not started, and of a download that failed.
listen-download = Télécharger
listen-try-again = Réessayer
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = { $language } : aucune voix pour l’instant.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices } : { $source }, sous{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = Voix : { $language }
listen-picker-note = { $language } : les livres de cette langue utilisent la voix cochée. Un livre peut avoir sa propre voix dans « Modifier les informations ».
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = { $language } : les livres de cette langue utilisent la voix cochée, « { $title } » aussi. Un livre peut avoir sa propre voix dans « Modifier les informations ».
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = { $language } : les livres de cette langue utilisent la voix cochée. « { $title } » a sa propre voix, { $voice } : changez-la dans le menu Voix de la barre de lecture.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · ajoute aussi : { $languages }
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = { $sizes } par voix
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] Plus lente sur ce Mac : peut faire une pause pendant la préparation
   *[other] Plus lente sur cet ordinateur : peut faire une pause pendant la préparation
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] Les livres sont lus à voix haute sur ce Mac, sans réseau.
   *[other] Les livres sont lus à voix haute sur cet ordinateur, sans réseau.
}
# The note on looked-up words under the list.
listen-words-note = Les mots cherchés utilisent aussi ces voix. À défaut, ils utilisent la voix du système.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = Moins d’1 min avant la fin du chapitre
listen-chapter-left-hours = { $hours } h { $minutes } min avant la fin du chapitre
listen-chapter-left-minutes = { $minutes } min avant la fin du chapitre
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = Préparation de la voix…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] Écouter avec une voix naturelle ({ $language }) ?
   *[standard] Écouter avec une voix standard ({ $language }) ?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] Elle lit sur ce Mac, sans réseau.
   *[other] Elle lit sur cet ordinateur, sans réseau.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] Elle lit sur ce Mac, sans réseau, et ajoute ces langues : { $languages }.
   *[other] Elle lit sur cet ordinateur, sans réseau, et ajoute ces langues : { $languages }.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] Téléchargement d’une voix naturelle ({ $language })
   *[standard] Téléchargement d’une voix standard ({ $language })
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = Création du livre audio · { $percent } %
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = Démarrage…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = { $hours ->
    [one] Environ { $hours } h restante
    [many] Environ { $hours } h restantes
   *[other] Environ { $hours } h restantes
}
listen-audiobook-left-minutes = { $minutes ->
    [one] Environ { $minutes } min restante
    [many] Environ { $minutes } min restantes
   *[other] Environ { $minutes } min restantes
}
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] Livre audio arrêté près du début
   *[other] Livre audio arrêté à { $percent } %
}
# The muted line under it.
listen-audiobook-stopped-note = L’audio déjà créé est conservé.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = Continuer
listen-audiobook-ready = Livre audio prêt · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = Création du livre audio
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = Le livre audio de tout le livre est prêt : { $size }. Le bouton « Écouter dans le lecteur » le lit.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = Le livre audio de « { $title } » est prêt : { $size }. Le bouton « Écouter dans le lecteur » de sa page le lit.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = Le livre audio de « { $title } » n’a pas été créé. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = Il ne se lit que dans { -brand-name }, pas dans d’autres apps.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = Le livre audio ne se lit qu’avec la voix { $voice }. Une autre voix lit sans lui.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = Lu par { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = voix : { $voice }
listen-voice-automatic-spoken = voix : { $voice } (Automatique)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = Téléchargez d’abord une voix dans les Réglages
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = Créer un livre audio…
listen-create-audiobook = Créer un livre audio
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = Retirer le livre audio de « { $title } » ?
listen-audiobook-remove-text = { $system ->
    [mac] Ses { $size } seront supprimés de ce Mac. Vous pourrez le créer de nouveau.
   *[other] Ses { $size } seront supprimés de cet ordinateur. Vous pourrez le créer de nouveau.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = Arrêter
listen-audiobook-listen = Écouter dans le lecteur
listen-audiobook-remove = Retirer…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = Retirer le livre audio
listen-audiobook-alert-cancel = Annuler
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = Créer un livre audio
listen-voice-sheet-note = { -brand-name } lit tout le livre à l’avance avec cette voix, pour que le bouton « Écouter dans le lecteur » démarre aussitôt, même hors ligne. Le livre audio ne se lit que dans { -brand-name }. Le livre utilise aussi cette voix dans le lecteur.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } lit tout le livre à l’avance avec cette voix, pour que le bouton « Écouter dans le lecteur » démarre aussitôt, même hors ligne. Le livre audio ne se lit que dans { -brand-name }. Le livre utilise aussi cette voix dans le lecteur. Une autre voix recommence le livre audio, et la partie déjà créée avec la voix { $voice } ({ $percent } %) est supprimée.
listen-voice-sheet-other = Autres voix : Réglages › Lecture › Écouter.
listen-voice-sheet-cancel = Annuler
listen-voice-sheet-create = Créer un livre audio
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. La voix qui lit le livre audio. Le livre l’utilise aussi dans le lecteur. Le livre audio contient tout le livre. Les touches fléchées choisissent la voix. Autres voix : Réglages › Lecture › Écouter.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = Crée un livre audio de tout le livre, avec la voix cochée.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = Arrêter
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = Retirer { $size } ?
listen-picker-cancel = Annuler
listen-picker-remove = Retirer
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] Retirer les voix naturelles…
   *[standard] Retirer les voix standard…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = Retirer la voix { $voice }…
# The mark of a group whose download is ready.
listen-picker-ready = Prête
# The tooltip of the play button of a voice.
listen-picker-stop-sample = Arrêter l’extrait
listen-picker-play-sample = Lire un extrait
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = Arrêter l’extrait de la voix { $voice }
listen-picker-play-sample-spoken = Lire un extrait de la voix { $voice }
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = Pas encore téléchargée. Tab mène à son bouton Télécharger.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = Télécharger la voix { $voice }, { $size }
listen-picker-try-again-voice-spoken = Réessayer de télécharger la voix { $voice }
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = { $language } : les livres de cette langue utilisent la voix { $voice }, { $accent }, sauf si un livre a sa propre voix.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = { $language } : aucune voix n’est encore prête.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = Flèche haut et Flèche bas passent d’une voix à l’autre, et Espace en choisit une. Le bouton avant une voix lit son extrait.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = Tant que vous ne choisissez pas de voix ici, un livre écrit dans une autre orthographe reçoit la voix de son accent.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = Voix naturelles : un seul téléchargement de { $size }, qui ajoute aussi ces langues : { $languages }
listen-picker-natural-alone-spoken = Voix naturelles : un seul téléchargement de { $size }
listen-picker-standard-spoken = Voix standard : { $sizes } par voix
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = Voix naturelles : prêtes
listen-picker-done = Terminé
