## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = 言語
languages-choice = 言語
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Macと同じ
   *[other] システムと同じ
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = 現在は{ $language }
languages-choice-note = { -brand-name }は次回の起動時に新しい言語に切り替わります。
# The button after a change of the language.
languages-restart = 今すぐ再起動
# The second line of a language whose script has no font on this computer.
languages-needs-font = フォントが必要 · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = フォントをダウンロード中 · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = 言語用のフォント
languages-fonts-note = { $system ->
    [mac] { -brand-name }は、これらの言語の文字をこのMacのフォント、またはダウンロードした{ -brand-name }フォントで表示します。
   *[other] { -brand-name }は、これらの言語の文字をこのコンピューターのフォント、またはダウンロードした{ -brand-name }フォントで表示します。
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = タミル語
languages-script-japanese = 日本語
languages-script-simplified-chinese = 簡体字中国語
languages-script-traditional-chinese = 繁体字中国語
languages-script-korean = 韓国語
# The font that the app uses for a script.
languages-font-system = システムフォント · { $name }
languages-font-readwyn = { -brand-name }フォント
languages-font-none = { $system ->
    [mac] このMacにはフォントがありません
   *[other] このコンピューターにはフォントがありません
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = ダウンロード · { $size }
languages-cancel = キャンセル
languages-retry = 再試行
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name }フォント
languages-use-system = システムフォント
languages-remove = 削除
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = { $script }フォントを削除しますか？
languages-remove-message = { $system ->
    [mac] { -brand-name }は{ $language }で表示されていて、このMacにはその言語用のフォントがほかにありません。次回の起動時、{ -brand-name }は英語で起動します。
   *[other] { -brand-name }は{ $language }で表示されていて、このコンピューターにはその言語用のフォントがほかにありません。次回の起動時、{ -brand-name }は英語で起動します。
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = { $script }フォントをダウンロードしました。
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = { $script }フォント、{ $percent }パーセント

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name }は{ $language }で利用できます。{ $script }フォント（{ $size }）をダウンロードしてください。
languages-offer-download = ダウンロード
languages-offer-not-now = 今はしない
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = { $script }フォントをダウンロード中 · { $progress }
languages-offer-ready = { $script }フォントの準備ができました。
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = { $language }で再起動
languages-offer-retry = 再試行

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = この本は{ $script }で書かれています。読むには{ $script }フォント（{ $size }）をダウンロードしてください。
languages-reader-download = ダウンロード
languages-reader-not-now = 今はしない
languages-reader-downloading = { $script }フォントをダウンロード中 · { $progress }
