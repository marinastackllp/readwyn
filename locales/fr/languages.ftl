## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = Langue
languages-choice = Langue
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Comme le Mac
   *[other] Comme le système
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Actuellement : { $language }
languages-choice-note = { -brand-name } passe à la nouvelle langue au prochain lancement.
# The button after a change of the language.
languages-restart = Relancer maintenant
# The second line of a language whose script has no font on this computer.
languages-needs-font = Nécessite une police · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Téléchargement de la police · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Polices pour les langues
languages-fonts-note = { $system ->
    [mac] { -brand-name } affiche ces écritures avec une police de ce Mac, ou avec une police de { -brand-name } que vous téléchargez.
   *[other] { -brand-name } affiche ces écritures avec une police de cet ordinateur, ou avec une police de { -brand-name } que vous téléchargez.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = Tamoul
languages-script-japanese = Japonais
languages-script-simplified-chinese = Chinois simplifié
languages-script-traditional-chinese = Chinois traditionnel
languages-script-korean = Coréen
# The font that the app uses for a script.
languages-font-system = Police du système · { $name }
languages-font-readwyn = Police de { -brand-name }
languages-font-none = { $system ->
    [mac] Aucune police sur ce Mac
   *[other] Aucune police sur cet ordinateur
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Télécharger · { $size }
languages-cancel = Annuler
languages-retry = Réessayer
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = Police de { -brand-name }
languages-use-system = Police du système
languages-remove = Retirer
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = { $script } : retirer la police ?
languages-remove-message = { $system ->
    [mac] { -brand-name } est en { $language }, et ce Mac n’a pas d’autre police pour cette langue. { -brand-name } démarrera en anglais au prochain lancement.
   *[other] { -brand-name } est en { $language }, et cet ordinateur n’a pas d’autre police pour cette langue. { -brand-name } démarrera en anglais au prochain lancement.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = { $script } : la police est téléchargée.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = { $script } : téléchargement de la police, { $percent } pour cent

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } est disponible en { $language }. Téléchargez la police de cette langue ({ $script }, { $size }).
languages-offer-download = Télécharger
languages-offer-not-now = Pas maintenant
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = { $script } : téléchargement de la police · { $progress }
languages-offer-ready = { $script } : la police est prête.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Relancer en { $language }
languages-offer-retry = Réessayer

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = Langue de ce livre : { $script }. Téléchargez la police de cette langue ({ $size }) pour le lire.
languages-reader-download = Télécharger
languages-reader-not-now = Pas maintenant
languages-reader-downloading = { $script } : téléchargement de la police · { $progress }
