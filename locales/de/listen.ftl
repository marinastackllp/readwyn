listen-narration = Vertonung
listen-narration-source = Aus dem Buch
listen-narration-line = Vertonung · Aus dem Buch
listen-narration-spoken = Vertonung, aus dem Buch
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
listen-voice-automatic = { $voice } (Automatisch)

listen-getting-ready = Wird vorbereitet · { $percent } %
listen-download = Herunterladen
listen-try-again = Erneut versuchen
listen-no-voices = Noch keine Stimmen für { $language }.
listen-credit = { $voices }: { $source }, unter{ " " }
listen-credit-end = .
listen-picker-title = Stimmen für { $language }
listen-picker-note = Bücher auf { $language } verwenden die Stimme mit dem Häkchen. Ein Buch kann unter „Details bearbeiten“ eine eigene Stimme haben.
listen-picker-note-book = Bücher auf { $language } verwenden die Stimme mit dem Häkchen, auch „{ $title }“. Ein Buch kann unter „Details bearbeiten“ eine eigene Stimme haben.
listen-picker-note-own-voice = Bücher auf { $language } verwenden die Stimme mit dem Häkchen. „{ $title }“ hat eine eigene Stimme, { $voice }: Ändere sie im Stimmenmenü der Wiedergabeleiste.
listen-picker-voice-reads = „{ $title }“ wird gerade von { $voice } vorgelesen.
listen-picker-narration-plays = „{ $title }“ wird mit der eigenen Vertonung wiedergegeben.
listen-natural-note = { $size } · fügt auch { $languages } hinzu
listen-standard-note = { $sizes } pro Stimme
listen-prepares-ahead = { $system ->
    [mac] Langsamer auf diesem Mac: kann beim Vorbereiten pausieren
   *[other] Langsamer auf diesem Computer: kann beim Vorbereiten pausieren
}
listen-speak-note = { $system ->
    [mac] Bücher werden auf diesem Mac vorgelesen, ohne Netzwerk.
   *[other] Bücher werden auf diesem Computer vorgelesen, ohne Netzwerk.
}
listen-words-note = Nachgeschlagene Wörter verwenden ebenfalls diese Stimmen. Ohne eine davon verwenden sie die Systemstimme. Ein deutsches Wort oder eine kurze Wendung verwendet immer die Systemstimme.

listen-chapter-left-under-minute = Weniger als 1 Min. im Kapitel übrig
listen-chapter-left-hours = { $hours } Std. { $minutes } Min. im Kapitel übrig
listen-chapter-left-minutes = { $minutes } Min. im Kapitel übrig
listen-preparing = Stimme wird vorbereitet …
listen-offer-title = { $quality ->
    [natural] Mit einer natürlichen Stimme für { $language } anhören?
   *[standard] Mit einer Standardstimme für { $language } anhören?
}
listen-offer-note = { $system ->
    [mac] Sie liest auf diesem Mac vor, ohne Netzwerk.
   *[other] Sie liest auf diesem Computer vor, ohne Netzwerk.
}
listen-offer-note-adds = { $system ->
    [mac] Sie liest auf diesem Mac vor, ohne Netzwerk, und fügt { $languages } hinzu.
   *[other] Sie liest auf diesem Computer vor, ohne Netzwerk, und fügt { $languages } hinzu.
}
listen-downloading-title = { $quality ->
    [natural] Eine natürliche Stimme für { $language } wird heruntergeladen
   *[standard] Eine Standardstimme für { $language } wird heruntergeladen
}

listen-audiobook-creating = Hörbuch wird erstellt · { $percent } %
listen-audiobook-starting = Wird gestartet …
listen-audiobook-left-hours = Etwa { $hours } Std. übrig
listen-audiobook-left-minutes = Etwa { $minutes } Min. übrig
listen-audiobook-stopped = { $percent ->
    [0] Hörbuch kurz nach dem Anfang gestoppt
   *[other] Hörbuch bei { $percent } % gestoppt
}
listen-audiobook-stopped-note = Das bisherige Audio bleibt gespeichert.
listen-audiobook-continue = Fortsetzen
listen-audiobook-ready = Hörbuch bereit · { $size }
listen-audiobook-creating-spoken = Hörbuch wird erstellt
listen-audiobook-ready-spoken = Das Hörbuch des ganzen Buchs ist bereit: { $size }. Die Schaltfläche „In der Leseansicht anhören“ gibt das Hörbuch wieder.
listen-audiobook-ready-of = Das Hörbuch von „{ $title }“ ist bereit: { $size }. Die Schaltfläche „In der Leseansicht anhören“ in seiner Buchansicht gibt das Hörbuch wieder.
listen-audiobook-failed-of = Das Hörbuch von „{ $title }“ wurde nicht erstellt. { $reason }
listen-audiobook-ready-note = Es läuft nur in { -brand-name }, nicht in anderen Apps.
listen-audiobook-voice-note = Das Hörbuch läuft nur mit der Stimme { $voice }. Eine andere Stimme liest ohne das Hörbuch vor.
listen-read-by = Gelesen von { $voice }
listen-voice-spoken = Stimme: { $voice }
listen-voice-automatic-spoken = Stimme: { $voice } (Automatisch)
listen-create-audiobook-spoken = { $label }, { $line }
listen-first-download-voice = Lade zuerst eine Stimme in den Einstellungen herunter
listen-create-audiobook-ask = Hörbuch erstellen …
listen-create-audiobook = Hörbuch erstellen
listen-audiobook-remove-title = Hörbuch von „{ $title }“ entfernen?
listen-audiobook-remove-text = { $system ->
    [mac] Dadurch werden { $size } auf diesem Mac frei. Du kannst es erneut erstellen.
   *[other] Dadurch werden { $size } auf diesem Computer frei. Du kannst es erneut erstellen.
}
listen-audiobook-stop = Stoppen
listen-audiobook-listen = In der Leseansicht anhören
listen-audiobook-remove = Entfernen …
listen-audiobook-alert-remove = Hörbuch entfernen
listen-audiobook-alert-cancel = Abbrechen
listen-voice-sheet-title = Hörbuch erstellen
listen-voice-sheet-note = { -brand-name } bereitet das ganze Buch vorab mit dieser Stimme vor, damit „Anhören“ in der Leseansicht sofort startet, auch offline. Das Hörbuch läuft nur in { -brand-name }. Das Buch verwendet diese Stimme auch in der Leseansicht.
listen-voice-sheet-note-kept = { -brand-name } bereitet das ganze Buch vorab mit dieser Stimme vor, damit „Anhören“ in der Leseansicht sofort startet, auch offline. Das Hörbuch läuft nur in { -brand-name }. Das Buch verwendet diese Stimme auch in der Leseansicht. Mit einer anderen Stimme beginnt das Hörbuch von vorn, und die bereits mit { $voice } erstellten { $percent } % werden entfernt.
listen-voice-sheet-other = Andere Stimmen: Einstellungen › Lesen › Anhören.
listen-voice-sheet-cancel = Abbrechen
listen-voice-sheet-create = Hörbuch erstellen
listen-voice-sheet-spoken = { $book }. Die Stimme, die das Hörbuch spricht. Das Buch verwendet sie auch in der Leseansicht. Das Hörbuch enthält das ganze Buch. Die Pfeiltasten wählen die Stimme. Andere Stimmen: Einstellungen › Lesen › Anhören.
listen-voice-sheet-create-spoken = Erstellt ein Hörbuch des ganzen Buchs mit der Stimme mit dem Häkchen.

listen-picker-stop = Stoppen
listen-picker-remove-ask = { $size } entfernen?
listen-picker-cancel = Abbrechen
listen-picker-remove = Entfernen
listen-picker-remove-group = { $quality ->
    [natural] Natürliche Stimmen entfernen …
   *[standard] Standardstimmen entfernen …
}
listen-picker-remove-voice = { $voice } entfernen …
listen-voices-not-removed = Die Stimmen wurden nicht entfernt. { $reason }
listen-language-not-added = Die Sprache wurde nicht hinzugefügt. { $reason }
listen-audiobook-not-removed = Das Hörbuch wurde nicht entfernt. { $reason }
listen-picker-ready = Bereit
listen-picker-stop-sample = Hörprobe stoppen
listen-picker-play-sample = Hörprobe wiedergeben
listen-picker-stop-sample-spoken = Hörprobe von { $voice } stoppen
listen-picker-play-sample-spoken = Hörprobe von { $voice } wiedergeben
listen-picker-voice-spoken = { $voice }, { $accent }
listen-picker-voice-not-ready = Noch nicht heruntergeladen. Tab führt zu ihrer Schaltfläche „Herunterladen“.
listen-picker-download-voice-spoken = { $voice } herunterladen, { $size }
listen-picker-try-again-voice-spoken = Herunterladen von { $voice } erneut versuchen
listen-picker-note-spoken = Bücher auf { $language } verwenden { $voice }, { $accent }, sofern ein Buch keine eigene Stimme hat.
listen-picker-note-none-spoken = Noch ist keine Stimme für { $language } bereit.
listen-picker-keys-spoken = Die Pfeiltasten nach oben und unten führen von Stimme zu Stimme, und die Leertaste wählt eine. Die Schaltfläche vor einer Stimme gibt ihre Hörprobe wieder.
listen-picker-automatic-spoken = Bis du hier eine Stimme wählst, erhält ein Buch in einer anderen Schreibweise die Stimme seines Akzents.
listen-picker-natural-spoken = Natürliche Stimmen: ein Download von { $size }, der auch { $languages } hinzufügt
listen-picker-natural-alone-spoken = Natürliche Stimmen: ein Download von { $size }
listen-picker-standard-spoken = Standardstimmen: { $sizes } pro Stimme
listen-picker-natural-ready-spoken = Natürliche Stimmen: bereit
listen-picker-done = Fertig
listen-audiobook-not-made = Das Hörbuch wurde nicht erstellt. { $reason }
listen-audiobook-not-stopped = Die Erstellung des Hörbuchs wurde nicht gestoppt. { $reason }
listen-audiobook-not-loaded = { -brand-name } konnte das Hörbuch nicht prüfen. { $reason }
listen-sample-not-played = Die Hörprobe wurde nicht abgespielt. { $reason }
listen-sample-not-stopped = Die Hörprobe wurde nicht gestoppt. { $reason }
listen-voices-not-loaded = Die Stimmen konnten nicht geladen werden. { $reason }
