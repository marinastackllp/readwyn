## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = 语言
languages-choice = 语言
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] 跟随 Mac
   *[other] 跟随系统
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = 当前：{ $language }
languages-choice-note = { -brand-name } 将在下次启动时切换到新语言。
# The button after a change of the language.
languages-restart = 立即重新启动
# The second line of a language whose script has no font on this computer.
languages-needs-font = 需要字体 · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = 正在下载字体 · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = 语言字体
languages-fonts-note = { $system ->
    [mac] { -brand-name } 使用这台 Mac 上的字体或你下载的 { -brand-name } 字体来显示这些文字。
   *[other] { -brand-name } 使用这台电脑上的字体或你下载的 { -brand-name } 字体来显示这些文字。
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = 泰米尔文
languages-script-japanese = 日文
languages-script-simplified-chinese = 简体中文
languages-script-traditional-chinese = 繁体中文
languages-script-korean = 韩文
# The font that the app uses for a script.
languages-font-system = 系统字体 · { $name }
languages-font-readwyn = { -brand-name } 字体
languages-font-none = { $system ->
    [mac] 这台 Mac 上没有字体
   *[other] 这台电脑上没有字体
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = 下载 · { $size }
languages-cancel = 取消
languages-retry = 重试
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name } 字体
languages-use-system = 系统字体
languages-remove = 移除
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = 要移除{ $script }字体吗？
languages-remove-message = { $system ->
    [mac] { -brand-name } 的语言是{ $language }，而这台 Mac 上没有适用于它的其他字体。下次启动时，{ -brand-name } 将使用英语。
   *[other] { -brand-name } 的语言是{ $language }，而这台电脑上没有适用于它的其他字体。下次启动时，{ -brand-name } 将使用英语。
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = { $script }字体已下载。
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = { $script }字体，百分之 { $percent }

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name } 现已支持{ $language }。请下载{ $script }字体（{ $size }）。
languages-offer-download = 下载
languages-offer-not-now = 暂不
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = 正在下载{ $script }字体 · { $progress }
languages-offer-ready = { $script }字体已就绪。
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = 以{ $language }重新启动
languages-offer-retry = 重试

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = 这本书使用{ $script }。下载{ $script }字体（{ $size }）即可阅读。
languages-reader-download = 下载
languages-reader-not-now = 暂不
languages-reader-downloading = 正在下载{ $script }字体 · { $progress }
