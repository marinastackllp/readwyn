## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = Taal
languages-choice = Taal
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Zelfde als de Mac
   *[other] Zelfde als het systeem
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Nu { $language }
languages-choice-note = { -brand-name } gebruikt de nieuwe taal na de volgende start.
# The button after a change of the language.
languages-restart = Start nu opnieuw
# The second line of a language whose script has no font on this computer.
languages-needs-font = Lettertype nodig · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Lettertype wordt gedownload · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Lettertypen voor talen
languages-fonts-note = { $system ->
    [mac] { -brand-name } toont deze schriften met een lettertype van deze Mac, of met een { -brand-name }-lettertype dat je downloadt.
   *[other] { -brand-name } toont deze schriften met een lettertype van deze computer, of met een { -brand-name }-lettertype dat je downloadt.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = Tamil
languages-script-japanese = Japans
languages-script-simplified-chinese = Vereenvoudigd Chinees
languages-script-traditional-chinese = Traditioneel Chinees
languages-script-korean = Koreaans
# The font that the app uses for a script.
languages-font-system = Systeemlettertype · { $name }
languages-font-readwyn = { -brand-name }-lettertype
languages-font-none = { $system ->
    [mac] Geen lettertype op deze Mac
   *[other] Geen lettertype op deze computer
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Download · { $size }
languages-cancel = Annuleer
languages-retry = Probeer opnieuw
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name }-lettertype
languages-use-system = Systeemlettertype
languages-remove = Haal weg
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = Lettertype weghalen ({ $script })?
languages-remove-message = { $system ->
    [mac] De taal van { -brand-name } is { $language }, en deze Mac heeft daarvoor geen ander lettertype. { -brand-name } start de volgende keer in het Engels.
   *[other] De taal van { -brand-name } is { $language }, en deze computer heeft daarvoor geen ander lettertype. { -brand-name } start de volgende keer in het Engels.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = Het lettertype voor het { $script } is gedownload.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = Lettertype voor het { $script }, { $percent } procent

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } is beschikbaar in het { $language }. Download het lettertype voor het { $script } ({ $size }).
languages-offer-download = Download
languages-offer-not-now = Niet nu
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = Het lettertype voor het { $script } wordt gedownload · { $progress }
languages-offer-ready = Het lettertype voor het { $script } is klaar voor gebruik.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Start opnieuw in het { $language }
languages-offer-retry = Probeer opnieuw

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = Taal van dit boek: { $script }. Download het lettertype voor deze taal ({ $size }) om het boek te lezen.
languages-reader-download = Download
languages-reader-not-now = Niet nu
languages-reader-downloading = Lettertype ({ $script }) wordt gedownload · { $progress }
