## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = Język
languages-choice = Język
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Jak na Macu
   *[other] Jak w systemie
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Teraz: { $language }
languages-choice-note = { -brand-name } zmieni język po ponownym uruchomieniu.
# The button after a change of the language.
languages-restart = Uruchom ponownie teraz
# The second line of a language whose script has no font on this computer.
languages-needs-font = Wymaga czcionki · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Pobieranie czcionki · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Czcionki dla języków
languages-fonts-note = { $system ->
    [mac] { -brand-name } wyświetla te pisma czcionką z tego Maca lub czcionką { -brand-name }, którą pobierzesz.
   *[other] { -brand-name } wyświetla te pisma czcionką z tego komputera lub czcionką { -brand-name }, którą pobierzesz.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = tamilski
languages-script-japanese = japoński
languages-script-simplified-chinese = chiński uproszczony
languages-script-traditional-chinese = chiński tradycyjny
languages-script-korean = koreański
# The font that the app uses for a script.
languages-font-system = Czcionka systemowa · { $name }
languages-font-readwyn = Czcionka { -brand-name }
languages-font-none = { $system ->
    [mac] Brak czcionki na tym Macu
   *[other] Brak czcionki na tym komputerze
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Pobierz · { $size }
languages-cancel = Anuluj
languages-retry = Spróbuj ponownie
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = Czcionka { -brand-name }
languages-use-system = Czcionka systemowa
languages-remove = Usuń
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = Usunąć czcionkę (język { $script })?
languages-remove-message = { $system ->
    [mac] Język aplikacji { -brand-name } to { $language }, a ten Mac nie ma dla niego innej czcionki. Przy następnym uruchomieniu { -brand-name } będzie po angielsku.
   *[other] Język aplikacji { -brand-name } to { $language }, a ten komputer nie ma dla niego innej czcionki. Przy następnym uruchomieniu { -brand-name } będzie po angielsku.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = Pobrano czcionkę (język { $script }).
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = Czcionka (język { $script }), { $percent } procent

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } jest dostępny w języku: { $language }. Pobierz czcionkę (język { $script }, { $size }).
languages-offer-download = Pobierz
languages-offer-not-now = Nie teraz
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = Pobieranie czcionki (język { $script }) · { $progress }
languages-offer-ready = Czcionka (język { $script }) jest gotowa.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Uruchom ponownie: { $language }
languages-offer-retry = Spróbuj ponownie

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = Język tej książki: { $script }. Pobierz czcionkę dla tego języka ({ $size }), aby przeczytać książkę.
languages-reader-download = Pobierz
languages-reader-not-now = Nie teraz
languages-reader-downloading = Pobieranie czcionki (język { $script }) · { $progress }
