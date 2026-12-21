## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = Idioma
languages-choice = Idioma
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Igual que la Mac
   *[other] Igual que el sistema
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Ahora: { $language }
languages-choice-note = { -brand-name } cambia al nuevo idioma cuando se vuelve a abrir.
# The button after a change of the language.
languages-restart = Reiniciar ahora
# The second line of a language whose script has no font on this computer.
languages-needs-font = Necesita un tipo de letra · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Descargando el tipo de letra · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Tipos de letra para idiomas
languages-fonts-note = { $system ->
    [mac] { -brand-name } muestra estas escrituras con un tipo de letra de esta Mac o con un tipo de letra de { -brand-name } que descargues.
   *[other] { -brand-name } muestra estas escrituras con un tipo de letra de este equipo o con un tipo de letra de { -brand-name } que descargues.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = tamil
languages-script-japanese = japonés
languages-script-simplified-chinese = chino simplificado
languages-script-traditional-chinese = chino tradicional
languages-script-korean = coreano
# The font that the app uses for a script.
languages-font-system = Tipo de letra del sistema · { $name }
languages-font-readwyn = Tipo de letra de { -brand-name }
languages-font-none = { $system ->
    [mac] No hay tipo de letra en esta Mac
   *[other] No hay tipo de letra en este equipo
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Descargar · { $size }
languages-cancel = Cancelar
languages-retry = Reintentar
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = Tipo de letra de { -brand-name }
languages-use-system = Tipo de letra del sistema
languages-remove = Quitar
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = ¿Quitar el tipo de letra { $script }?
languages-remove-message = { $system ->
    [mac] { -brand-name } está en { $language } y esta Mac no tiene otro tipo de letra para ese idioma. La próxima vez, { -brand-name } se abrirá en inglés.
   *[other] { -brand-name } está en { $language } y este equipo no tiene otro tipo de letra para ese idioma. La próxima vez, { -brand-name } se abrirá en inglés.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = El tipo de letra { $script } está descargado.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = Tipo de letra { $script }, { $percent } por ciento

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } está disponible en { $language }. Descarga el tipo de letra { $script } ({ $size }).
languages-offer-download = Descargar
languages-offer-not-now = Ahora no
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = Descargando el tipo de letra { $script } · { $progress }
languages-offer-ready = El tipo de letra { $script } está listo.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Reiniciar en { $language }
languages-offer-retry = Reintentar

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = Este libro está en { $script }. Descarga el tipo de letra { $script } ({ $size }) para leerlo.
languages-reader-download = Descargar
languages-reader-not-now = Ahora no
languages-reader-downloading = Descargando el tipo de letra { $script } · { $progress }
