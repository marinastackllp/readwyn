languages-section = Language
languages-choice = Language
languages-same-as-system = { $system ->
    [mac] Same as the Mac
   *[other] Same as the system
}
languages-system-now = Now { $language }
languages-choice-note = { -brand-name } changes to the new language when it starts again.
languages-restart = Restart now
languages-needs-font = Needs a font · { $size }
languages-font-downloading = Downloading the font · { $progress }

languages-fonts = Fonts for languages
languages-fonts-note = { $system ->
    [mac] { -brand-name } draws these scripts with a font of this Mac, or with a { -brand-name } font that you download.
   *[other] { -brand-name } draws these scripts with a font of this computer, or with a { -brand-name } font that you download.
}
languages-script-tamil = Tamil
languages-script-japanese = Japanese
languages-script-simplified-chinese = Simplified Chinese
languages-script-traditional-chinese = Traditional Chinese
languages-script-korean = Korean
languages-font-system = System font · { $name }
languages-font-readwyn = { -brand-name } font
languages-font-none = { $system ->
    [mac] No font on this Mac
   *[other] No font on this computer
}
languages-download = Download · { $size }
languages-cancel = Cancel
languages-retry = Retry
languages-use-readwyn = { -brand-name } font
languages-use-system = System font
languages-remove = Remove
languages-remove-title = Remove the { $script } font?
languages-remove-message = { $system ->
    [mac] { -brand-name } is in { $language }, and this Mac has no other font for it. { -brand-name } starts in English next time.
   *[other] { -brand-name } is in { $language }, and this computer has no other font for it. { -brand-name } starts in English next time.
}
languages-remove-message-next = { $system ->
    [mac] { -brand-name } is in { $language }, and this Mac has no other font for it. { -brand-name } starts in { $next } next time.
   *[other] { -brand-name } is in { $language }, and this computer has no other font for it. { -brand-name } starts in { $next } next time.
}
languages-font-ready-spoken = The { $script } font is downloaded.
languages-font-progress-spoken = { $script } font, { $percent } percent

languages-offer = { -brand-name } is available in { $language }. Download the { $script } font ({ $size }).
languages-offer-download = Download
languages-offer-not-now = Not now
languages-offer-downloading = Downloading the { $script } font · { $progress }
languages-offer-ready = The { $script } font is ready.
languages-offer-restart = Restart in { $language }
languages-offer-retry = Retry

languages-reader-offer = This book is in { $script }. Download the { $script } font ({ $size }) to read it.
languages-reader-download = Download
languages-reader-not-now = Not now
languages-reader-downloading = Downloading the { $script } font · { $progress }
languages-reader-retry = Retry
languages-not-loaded = The languages did not load. { $reason }
languages-font-not-downloaded = The font of the language was not downloaded. { $reason }
