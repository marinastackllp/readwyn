## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = மொழி
languages-choice = மொழி
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Mac-ஐப் போலவே
   *[other] சிஸ்டத்தைப் போலவே
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = இப்போது { $language }
languages-choice-note = { -brand-name } மீண்டும் தொடங்கும்போது புதிய மொழிக்கு மாறும்.
# The button after a change of the language.
languages-restart = இப்போது மறுதொடக்கம் செய்
# The second line of a language whose script has no font on this computer.
languages-needs-font = எழுத்துரு தேவை · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = எழுத்துருவைப் பதிவிறக்குகிறது · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = மொழிகளுக்கான எழுத்துருக்கள்
languages-fonts-note = { $system ->
    [mac] { -brand-name } இந்த எழுத்துமுறைகளை இந்த Mac-இன் எழுத்துருவைக் கொண்டோ, நீங்கள் பதிவிறக்கும் { -brand-name } எழுத்துருவைக் கொண்டோ காட்டுகிறது.
   *[other] { -brand-name } இந்த எழுத்துமுறைகளை இந்தக் கணினியின் எழுத்துருவைக் கொண்டோ, நீங்கள் பதிவிறக்கும் { -brand-name } எழுத்துருவைக் கொண்டோ காட்டுகிறது.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = தமிழ்
languages-script-japanese = ஜப்பானிய
languages-script-simplified-chinese = எளிய சீன
languages-script-traditional-chinese = பாரம்பரிய சீன
languages-script-korean = கொரிய
# The font that the app uses for a script.
languages-font-system = சிஸ்டம் எழுத்துரு · { $name }
languages-font-readwyn = { -brand-name } எழுத்துரு
languages-font-none = { $system ->
    [mac] இந்த Mac-இல் எழுத்துரு இல்லை
   *[other] இந்தக் கணினியில் எழுத்துரு இல்லை
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = பதிவிறக்கு · { $size }
languages-cancel = ரத்துசெய்
languages-retry = மீண்டும் முயல்
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name } எழுத்துரு
languages-use-system = சிஸ்டம் எழுத்துரு
languages-remove = அகற்று
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = { $script } எழுத்துருவை அகற்றவா?
languages-remove-message = { $system ->
    [mac] { -brand-name } { $language } மொழியில் உள்ளது, இந்த Mac-இல் அதற்கு வேறு எழுத்துரு இல்லை. அடுத்த முறை { -brand-name } ஆங்கிலத்தில் தொடங்கும்.
   *[other] { -brand-name } { $language } மொழியில் உள்ளது, இந்தக் கணினியில் அதற்கு வேறு எழுத்துரு இல்லை. அடுத்த முறை { -brand-name } ஆங்கிலத்தில் தொடங்கும்.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = { $script } எழுத்துரு பதிவிறக்கப்பட்டது.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = { $script } எழுத்துரு, { $percent } சதவீதம்

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } { $language } மொழியில் கிடைக்கும். { $script } எழுத்துருவை ({ $size }) பதிவிறக்கவும்.
languages-offer-download = பதிவிறக்கு
languages-offer-not-now = இப்போது வேண்டாம்
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = { $script } எழுத்துருவைப் பதிவிறக்குகிறது · { $progress }
languages-offer-ready = { $script } எழுத்துரு தயாராக உள்ளது.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = { $language } மொழியில் மறுதொடக்கம் செய்
languages-offer-retry = மீண்டும் முயல்

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = இந்தப் புத்தகம் { $script } மொழியில் உள்ளது. இதைப் படிக்க { $script } எழுத்துருவை ({ $size }) பதிவிறக்கவும்.
languages-reader-download = பதிவிறக்கு
languages-reader-not-now = இப்போது வேண்டாம்
languages-reader-downloading = { $script } எழுத்துருவைப் பதிவிறக்குகிறது · { $progress }
