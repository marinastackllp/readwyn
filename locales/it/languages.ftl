## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = Lingua
languages-choice = Lingua
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Come il Mac
   *[other] Come il sistema
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Attualmente: { $language }
languages-choice-note = { -brand-name } passa alla nuova lingua al prossimo avvio.
# The button after a change of the language.
languages-restart = Riavvia ora
# The second line of a language whose script has no font on this computer.
languages-needs-font = Richiede un font · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Download del font · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Font per le lingue
languages-fonts-note = { $system ->
    [mac] { -brand-name } mostra queste scritture con un font di questo Mac o con un font di { -brand-name } che puoi scaricare.
   *[other] { -brand-name } mostra queste scritture con un font di questo computer o con un font di { -brand-name } che puoi scaricare.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = tamil
languages-script-japanese = giapponese
languages-script-simplified-chinese = cinese semplificato
languages-script-traditional-chinese = cinese tradizionale
languages-script-korean = coreano
# The font that the app uses for a script.
languages-font-system = Font di sistema · { $name }
languages-font-readwyn = Font di { -brand-name }
languages-font-none = { $system ->
    [mac] Nessun font su questo Mac
   *[other] Nessun font su questo computer
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Scarica · { $size }
languages-cancel = Annulla
languages-retry = Riprova
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = Font di { -brand-name }
languages-use-system = Font di sistema
languages-remove = Rimuovi
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = Vuoi rimuovere il font { $script }?
languages-remove-message = { $system ->
    [mac] { -brand-name } è in { $language } e questo Mac non ha altri font per questa lingua. Al prossimo avvio { -brand-name } si aprirà in inglese.
   *[other] { -brand-name } è in { $language } e questo computer non ha altri font per questa lingua. Al prossimo avvio { -brand-name } si aprirà in inglese.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = Il font { $script } è stato scaricato.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = Font { $script }, { $percent } per cento

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } è disponibile in { $language }. Scarica il font { $script } ({ $size }).
languages-offer-download = Scarica
languages-offer-not-now = Non ora
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = Download del font { $script } · { $progress }
languages-offer-ready = Il font { $script } è pronto.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Riavvia in { $language }
languages-offer-retry = Riprova

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = Questo libro è in { $script }. Scarica il font { $script } ({ $size }) per leggerlo.
languages-reader-download = Scarica
languages-reader-not-now = Non ora
languages-reader-downloading = Download del font { $script } · { $progress }
