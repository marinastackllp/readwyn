## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer*.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.

languages-name-en = English
languages-name-ta = தமிழ்
languages-name-de = Deutsch
languages-name-fr = Français
languages-name-es = Español
languages-name-ja = 日本語
languages-name-zh-hans = 简体中文
languages-name-zh-hant = 繁體中文
languages-name-nl = Nederlands
languages-name-it = Italiano
languages-name-pt-br = Português (Brasil)
languages-name-ko = 한국어
languages-name-pl = Polski

### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = Language
languages-choice = Language
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Same as the Mac
   *[other] Same as the system
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = Now { $language }
languages-choice-note = { -brand-name } changes to the new language when it starts again.
# The button after a change of the language.
languages-restart = Restart now
# The second line of a language whose script has no font on this computer.
languages-needs-font = Needs a font · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = Downloading the font · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = Fonts for languages
languages-fonts-note = { $system ->
    [mac] { -brand-name } draws these scripts with a font of this Mac, or with a { -brand-name } font that you download.
   *[other] { -brand-name } draws these scripts with a font of this computer, or with a { -brand-name } font that you download.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = Tamil
languages-script-japanese = Japanese
languages-script-simplified-chinese = Simplified Chinese
languages-script-traditional-chinese = Traditional Chinese
languages-script-korean = Korean
# The font that the app uses for a script.
languages-font-system = System font · { $name }
languages-font-readwyn = { -brand-name } font
languages-font-none = { $system ->
    [mac] No font on this Mac
   *[other] No font on this computer
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = Download · { $size }
languages-cancel = Cancel
languages-retry = Retry
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name } font
languages-use-system = System font
languages-remove = Remove
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = Remove the { $script } font?
languages-remove-message = { $system ->
    [mac] { -brand-name } is in { $language }, and this Mac has no other font for it. { -brand-name } starts in English next time.
   *[other] { -brand-name } is in { $language }, and this computer has no other font for it. { -brand-name } starts in English next time.
}
# The same question when the next start is not in English: the user chose another language
# already, and $next is its own name (languages-name-*).
languages-remove-message-next = { $system ->
    [mac] { -brand-name } is in { $language }, and this Mac has no other font for it. { -brand-name } starts in { $next } next time.
   *[other] { -brand-name } is in { $language }, and this computer has no other font for it. { -brand-name } starts in { $next } next time.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = The { $script } font is downloaded.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = { $script } font, { $percent } percent

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } is available in { $language }. Download the { $script } font ({ $size }).
languages-offer-download = Download
languages-offer-not-now = Not now
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = Downloading the { $script } font · { $progress }
languages-offer-ready = The { $script } font is ready.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = Restart in { $language }
languages-offer-retry = Retry

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = This book is in { $script }. Download the { $script } font ({ $size }) to read it.
languages-reader-download = Download
languages-reader-not-now = Not now
languages-reader-downloading = Downloading the { $script } font · { $progress }
languages-reader-retry = Retry
# The error of the window Languages.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
languages-not-loaded = The languages did not load. { $reason }
# The error if the app language changed, but the font that draws it did not come.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
languages-font-not-downloaded = The font of the language was not downloaded. { $reason }
