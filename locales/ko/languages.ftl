## The languages of the app and the fonts of their scripts: Settings › Language
## (SettingsLanguage*.dc.html, LinuxSettingsLanguage*.dc.html, WindowsSettingsLanguage*.dc.html),
## the offer of a language at the top of the library (LibraryLanguageOffer*.dc.html), and the
## offer of a font in the reader (ReaderScriptOffer.dc.html).

### The name of each language of the app, in its own language and script. Settings lists
### the languages by these names, in every language of the app. A translation leaves them
### out: the app then takes them from this file.


### Settings › Language: the choice of the language.

# The name of the section in the list of Settings, and the head of the choice.
languages-section = 언어
languages-choice = 언어
# The first item of the choice: the app follows the languages of the system.
languages-same-as-system = { $system ->
    [mac] Mac과 동일
   *[other] 시스템과 동일
}
# Under the choice: the language that "Same as the system" gives now, for example
# "Now English".
languages-system-now = 현재 { $language }
languages-choice-note = { -brand-name }은 다시 시작할 때 새 언어로 바뀝니다.
# The button after a change of the language.
languages-restart = 지금 다시 시작
# The second line of a language whose script has no font on this computer.
languages-needs-font = 서체 필요 · { $size }
# The second line while that font downloads: "Downloading the font · 3.1 of 9.4 MB".
languages-font-downloading = 서체 다운로드 중 · { $progress }

### Settings › Language: Fonts for languages.

languages-fonts = 언어별 서체
languages-fonts-note = { $system ->
    [mac] { -brand-name }은 이 언어들의 문자를 이 Mac의 서체 또는 다운로드한 { -brand-name } 서체로 표시합니다.
   *[other] { -brand-name }은 이 언어들의 문자를 이 컴퓨터의 서체 또는 다운로드한 { -brand-name } 서체로 표시합니다.
}
# The name of each script in the language of the app. The row shows it after the name
# of the script in its own script (the name of the language).
languages-script-tamil = 타밀어
languages-script-japanese = 일본어
languages-script-simplified-chinese = 중국어 간체
languages-script-traditional-chinese = 중국어 번체
languages-script-korean = 한국어
# The font that the app uses for a script.
languages-font-system = 시스템 서체 · { $name }
languages-font-readwyn = { -brand-name } 서체
languages-font-none = { $system ->
    [mac] 이 Mac에 서체 없음
   *[other] 이 컴퓨터에 서체 없음
}
# The button of a font that is not downloaded: "Download · 9.4 MB".
languages-download = 다운로드 · { $size }
languages-cancel = 취소
languages-retry = 다시 시도
# The choice of a downloaded font, when the system has a font for the script too.
languages-use-readwyn = { -brand-name } 서체
languages-use-system = 시스템 서체
languages-remove = 제거
# The question before "Remove" when the language of the app needs the font and the
# system has none.
languages-remove-title = { $script } 서체를 제거하겠습니까?
languages-remove-message = { $system ->
    [mac] { -brand-name }이 { $language }로 표시되고 있으며, 이 Mac에는 이 언어를 위한 다른 서체가 없습니다. 다음에는 { -brand-name }이 영어로 시작됩니다.
   *[other] { -brand-name }이 { $language }로 표시되고 있으며, 이 컴퓨터에는 이 언어를 위한 다른 서체가 없습니다. 다음에는 { -brand-name }이 영어로 시작됩니다.
}
# What a screen reader says at the end of a download.
languages-font-ready-spoken = { $script } 서체를 다운로드했습니다.
# What a screen reader says for the progress of a download: "Tamil font, 40 percent".
languages-font-progress-spoken = { $script } 서체, { $percent }퍼센트

### The offer of a language at the top of the library. The app shows it in that language
### (the language of the system), so a translation words it for a person who reads only
### that language. Until the translation has it, it is in English.

# "Readwyn is available in தமிழ். Download the Tamil font (0.4 MB)." The language is its
# own name (languages-name-*), and the script is its name in this language.
languages-offer = { -brand-name }을 { $language }로 사용할 수 있습니다. { $script } 서체({ $size })를 다운로드하십시오.
languages-offer-download = 다운로드
languages-offer-not-now = 지금 안 함
# "Downloading the Tamil font · 0.2 of 0.4 MB".
languages-offer-downloading = { $script } 서체 다운로드 중 · { $progress }
languages-offer-ready = { $script } 서체가 준비되었습니다.
# The button when the download is complete: "Restart in தமிழ்".
languages-offer-restart = { $language }로 다시 시작
languages-offer-retry = 다시 시도

### The offer of a font in the reader, for a book in a script that has no font on this
### computer. It is in the language of the app.

# "This book is in Japanese. Download the Japanese font (9.4 MB) to read it."
languages-reader-offer = 이 책은 { $script }(으)로 되어 있습니다. 읽으려면 { $script } 서체({ $size })를 다운로드하십시오.
languages-reader-download = 다운로드
languages-reader-not-now = 지금 안 함
languages-reader-downloading = { $script } 서체 다운로드 중 · { $progress }
