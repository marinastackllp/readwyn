## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = Sprache
languages-choice = Sprache
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Wie der Mac
   *[other] Wie das System
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Derzeit { $language }
languages-choice-note = { -brand-name } wechselt beim nächsten Start zur neuen Sprache.
# The button after a change of the language.
languages-restart = Jetzt neu starten
# The second line of a language whose script has no font on this computer.
languages-needs-font = Benötigt eine Schrift · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Schrift wird heruntergeladen · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Schriften für Sprachen
languages-fonts-note = { $system ->
    [mac] { -brand-name } stellt diese Schriftsysteme mit einer Schrift auf diesem Mac dar oder mit einer { -brand-name }-Schrift, die du herunterlädst.
   *[other] { -brand-name } stellt diese Schriftsysteme mit einer Schrift auf diesem Computer dar oder mit einer { -brand-name }-Schrift, die du herunterlädst.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = Tamil
languages-script-japanese = Japanisch
languages-script-simplified-chinese = Chinesisch (vereinfacht)
languages-script-traditional-chinese = Chinesisch (traditionell)
languages-script-korean = Koreanisch
# The font that the app uses for a script.
languages-font-system = Systemschrift · { $name }
languages-font-readwyn = { -brand-name }-Schrift
languages-font-none = { $system ->
    [mac] Keine Schrift auf diesem Mac
   *[other] Keine Schrift auf diesem Computer
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Herunterladen · { $size }
languages-cancel = Abbrechen
languages-retry = Erneut versuchen
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name }-Schrift
languages-use-system = Systemschrift
languages-remove = Entfernen
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = Schrift für { $script } entfernen?
languages-remove-message = { $system ->
    [mac] { -brand-name } ist auf { $language } eingestellt, und dieser Mac hat keine andere Schrift dafür. Beim nächsten Start ist { -brand-name } auf Englisch.
   *[other] { -brand-name } ist auf { $language } eingestellt, und dieser Computer hat keine andere Schrift dafür. Beim nächsten Start ist { -brand-name } auf Englisch.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = Die Schrift für { $script } ist heruntergeladen.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = Schrift für { $script }, { $percent } Prozent

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } ist auf { $language } verfügbar. Lade die Schrift für { $script } herunter ({ $size }).
languages-offer-download = Herunterladen
languages-offer-not-now = Nicht jetzt
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = Schrift für { $script } wird heruntergeladen · { $progress }
languages-offer-ready = Die Schrift für { $script } ist bereit.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Auf { $language } neu starten
languages-offer-retry = Erneut versuchen

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = Dieses Buch ist auf { $script }. Lade die Schrift für { $script } herunter ({ $size }), um es zu lesen.
languages-reader-download = Herunterladen
languages-reader-not-now = Nicht jetzt
languages-reader-downloading = Schrift für { $script } wird heruntergeladen · { $progress }
