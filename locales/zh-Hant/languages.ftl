## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = 語言
languages-choice = 語言
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] 跟隨 Mac
   *[other] 跟隨系統
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = 目前：{ $language }
languages-choice-note = { -brand-name } 會在下次啟動時切換為新語言。
# The button after a change of the language.
languages-restart = 立即重新啟動
# The second line of a language whose script has no font on this computer.
languages-needs-font = 需要字體 · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = 正在下載字體 · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = 語言字體
languages-fonts-note = { $system ->
    [mac] { -brand-name } 會使用這台 Mac 上的字體或你下載的 { -brand-name } 字體來顯示這些文字。
   *[other] { -brand-name } 會使用這台電腦上的字體或你下載的 { -brand-name } 字體來顯示這些文字。
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = 坦米爾文
languages-script-japanese = 日文
languages-script-simplified-chinese = 簡體中文
languages-script-traditional-chinese = 繁體中文
languages-script-korean = 韓文
# The font that the app uses for a script.
languages-font-system = 系統字體 · { $name }
languages-font-readwyn = { -brand-name } 字體
languages-font-none = { $system ->
    [mac] 這台 Mac 上沒有字體
   *[other] 這台電腦上沒有字體
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = 下載 · { $size }
languages-cancel = 取消
languages-retry = 重試
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name } 字體
languages-use-system = 系統字體
languages-remove = 移除
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = 要移除{ $script }字體嗎？
languages-remove-message = { $system ->
    [mac] { -brand-name } 的語言是{ $language }，而這台 Mac 上沒有適用於它的其他字體。下次啟動時，{ -brand-name } 會使用英文。
   *[other] { -brand-name } 的語言是{ $language }，而這台電腦上沒有適用於它的其他字體。下次啟動時，{ -brand-name } 會使用英文。
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = { $script }字體已下載。
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = { $script }字體，百分之 { $percent }

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } 現已支援{ $language }。請下載{ $script }字體（{ $size }）。
languages-offer-download = 下載
languages-offer-not-now = 現在不要
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = 正在下載{ $script }字體 · { $progress }
languages-offer-ready = { $script }字體已就緒。
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = 以{ $language }重新啟動
languages-offer-retry = 重試

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = 這本書使用{ $script }。下載{ $script }字體（{ $size }）即可閱讀。
languages-reader-download = 下載
languages-reader-not-now = 現在不要
languages-reader-downloading = 正在下載{ $script }字體 · { $progress }
