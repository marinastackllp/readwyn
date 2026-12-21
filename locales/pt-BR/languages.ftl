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
    [mac] Igual ao Mac
   *[other] Igual ao sistema
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Agora: { $language }
languages-choice-note = O { -brand-name } passa a usar o novo idioma quando for reiniciado.
# The button after a change of the language.
languages-restart = Reiniciar agora
# The second line of a language whose script has no font on this computer.
languages-needs-font = Requer uma fonte · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Baixando a fonte · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Fontes para idiomas
languages-fonts-note = { $system ->
    [mac] O { -brand-name } exibe estas escritas com uma fonte deste Mac ou com uma fonte do { -brand-name } que você baixar.
   *[other] O { -brand-name } exibe estas escritas com uma fonte deste computador ou com uma fonte do { -brand-name } que você baixar.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = Tâmil
languages-script-japanese = Japonês
languages-script-simplified-chinese = Chinês simplificado
languages-script-traditional-chinese = Chinês tradicional
languages-script-korean = Coreano
# The font that the app uses for a script.
languages-font-system = Fonte do sistema · { $name }
languages-font-readwyn = Fonte do { -brand-name }
languages-font-none = { $system ->
    [mac] Nenhuma fonte neste Mac
   *[other] Nenhuma fonte neste computador
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Baixar · { $size }
languages-cancel = Cancelar
languages-retry = Tentar novamente
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = Fonte do { -brand-name }
languages-use-system = Fonte do sistema
languages-remove = Remover
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = Remover a fonte ({ $script })?
languages-remove-message = { $system ->
    [mac] O { -brand-name } está em { $language }, e este Mac não tem outra fonte para esse idioma. Na próxima vez, o { -brand-name } abrirá em inglês.
   *[other] O { -brand-name } está em { $language }, e este computador não tem outra fonte para esse idioma. Na próxima vez, o { -brand-name } abrirá em inglês.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = A fonte para { $script } foi baixada.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = Fonte para { $script }, { $percent } por cento

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = O { -brand-name } está disponível em { $language }. Baixe a fonte para { $script } ({ $size }).
languages-offer-download = Baixar
languages-offer-not-now = Agora não
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = Baixando a fonte para { $script } · { $progress }
languages-offer-ready = A fonte para { $script } está pronta.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Reiniciar em { $language }
languages-offer-retry = Tentar novamente

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = Idioma deste livro: { $script }. Baixe a fonte desse idioma ({ $size }) para ler o livro.
languages-reader-download = Baixar
languages-reader-not-now = Agora não
languages-reader-downloading = Baixando a fonte ({ $script }) · { $progress }
