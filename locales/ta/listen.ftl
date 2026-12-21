## Listening in the reader (design/quire/ReaderListening*.dc.html, design/quire/ReaderNarration*.dc.html).

# The voice chip of the player bar while the book's own narration plays, and the item of
# the voice menu that goes back to it.
listen-narration = விவரிப்பு
# The note beside "Narration" in the voice menu.
listen-narration-source = புத்தகத்திலிருந்து
# The line under "Listen" in the menu of a book whose file has a recorded narration
# (BookMenu.dc.html), as the voice menu of the reader names it.
listen-narration-line = விவரிப்பு · புத்தகத்திலிருந்து
# What a screen reader hears of that line, after "Listen, ".
listen-narration-spoken = விவரிப்பு, புத்தகத்திலிருந்து
# What a screen reader hears of a voice: its name, its accent, and its quality ("Emma,
# British, Natural"). The chip of the player bar shows "Emma · Natural", and the voice menu
# shows the name and the accent: the spoken name is the same everywhere.
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
# What a screen reader hears of the voice chip of the player bar and of its item in the
# voice menu if the book has no voice of its own: the voice that Automatic picked ("Heart,
# American, Natural"). The chip shows only the voice.
listen-voice-automatic = { $voice } (தானியங்கு)

## Settings › Reading › Listen, the voice picker, and the credits (design/quire/SettingsSpeak.dc.html,
## design/quire/SettingsSpeakPicker.dc.html).

# The line of a download that the app makes ready after its bytes arrived. The code puts
# the quality of the voice and its separator before it ("Natural · ").
listen-getting-ready = தயார்செய்கிறது · { $percent }%
# The button of a download that has not started, and of a download that failed.
listen-download = பதிவிறக்கு
listen-try-again = மீண்டும் முயல்
# The line of a language of the Listen section that has no voice to download.
listen-no-voices = { $language } மொழிக்கு இன்னும் குரல்கள் இல்லை.
# A credit under the list of voices, before the link to its licence: "Cori and Alba: Hi-Fi
# TTS by Cori Samuel and others, under CC BY 4.0." The space at the end stays.
listen-credit = { $voices }: { $source }, உரிமம்:{ " " }
# The end of a credit, after the link to its licence: the full stop of "…under CC BY
# 4.0.".
listen-credit-end = .
# The title of the voice picker of a language.
listen-picker-title = { $language }: குரல்கள்
listen-picker-note = { $language } மொழியில் உள்ள புத்தகங்கள் குறியிட்ட குரலைப் பயன்படுத்துகின்றன. ஒரு புத்தகத்துக்கு விவரங்களைத் திருத்து என்பதில் அதன் சொந்தக் குரலை அமைக்கலாம்.
# The note of the voice picker over the reader ("Voices…"), for a book without a voice of
# its own: the voice with the check reads it too (design/quire/ReaderVoicePicker.dc.html).
listen-picker-note-book = “{ $title }” உட்பட, { $language } மொழியில் உள்ள புத்தகங்கள் குறியிட்ட குரலைப் பயன்படுத்துகின்றன. ஒரு புத்தகத்துக்கு விவரங்களைத் திருத்து என்பதில் அதன் சொந்தக் குரலை அமைக்கலாம்.
# The note of the voice picker over the reader, for a book with a voice of its own: the
# check does not change the voice of this book. The voice menu of the player bar does.
listen-picker-note-own-voice = { $language } மொழியில் உள்ள புத்தகங்கள் குறியிட்ட குரலைப் பயன்படுத்துகின்றன. “{ $title }”-க்குச் சொந்தக் குரல் உள்ளது, { $voice }: அதைப் பிளேயரின் குரல் மெனுவில் மாற்றவும்.
# The note of the group Natural of the picker: its size, and the other languages that its
# download adds.
listen-natural-note = { $size } · கூடவே { $languages } சேர்க்கப்படும்
# The note of the group Standard of the picker: the size of one voice, or its range.
listen-standard-note = ஒவ்வொரு குரலுக்கும் { $sizes }
# The line under a natural voice that prepares the next sentences ahead: this computer
# makes its audio slower than it plays, so listening can wait for it.
listen-prepares-ahead = { $system ->
    [mac] இந்த Mac-இல் மெதுவானது: தயார்செய்யும்போது இடைநிறுத்தலாம்
   *[other] இந்தக் கணினியில் மெதுவானது: தயார்செய்யும்போது இடைநிறுத்தலாம்
}
# The note of the Listen section.
listen-speak-note = { $system ->
    [mac] புத்தகங்கள் நெட்வொர்க் இல்லாமல் இந்த Mac-இல் உரக்கப் படிக்கப்படுகின்றன.
   *[other] புத்தகங்கள் நெட்வொர்க் இல்லாமல் இந்தக் கணினியில் உரக்கப் படிக்கப்படுகின்றன.
}
# The note on looked-up words under the list.
listen-words-note = பொருள் பார்த்த சொற்களும் இந்தக் குரல்களைப் பயன்படுத்துகின்றன. குரல் இல்லாவிட்டால், அவை சிஸ்டம் குரலைப் பயன்படுத்துகின்றன.

## The player bar and the offer of the reader (design/quire/ReaderListening.dc.html,
## design/quire/ReaderListenOffer.dc.html).

# The time that is left in the chapter, at the speed of the voice.
listen-chapter-left-under-minute = அத்தியாயத்தில் 1 நிமிடத்துக்கும் குறைவாக மீதம்
listen-chapter-left-hours = அத்தியாயத்தில் { $hours } ம.நே. { $minutes } நிமி. மீதம்
listen-chapter-left-minutes = அத்தியாயத்தில் { $minutes } நிமி. மீதம்
# The slot of the time left while the audio of the sentence is not ready: the voice is
# silent, and the highlight waits on its word.
listen-preparing = குரலைத் தயார்செய்கிறது…
# The title of the offer of a voice. `$quality` is natural or standard.
listen-offer-title = { $quality ->
    [natural] { $language }: இயற்கையான குரலில் கேட்கவா?
   *[standard] { $language }: வழக்கமான குரலில் கேட்கவா?
}
# The note of the offer.
listen-offer-note = { $system ->
    [mac] இது நெட்வொர்க் இல்லாமல் இந்த Mac-இல் படிக்கிறது.
   *[other] இது நெட்வொர்க் இல்லாமல் இந்தக் கணினியில் படிக்கிறது.
}
# The note of the offer of a download that adds other languages.
listen-offer-note-adds = { $system ->
    [mac] இது நெட்வொர்க் இல்லாமல் இந்த Mac-இல் படிக்கிறது, மேலும் சேர்க்கிறது: { $languages }.
   *[other] இது நெட்வொர்க் இல்லாமல் இந்தக் கணினியில் படிக்கிறது, மேலும் சேர்க்கிறது: { $languages }.
}
# The title of the offer while its voice downloads. `$quality` is natural or standard.
listen-downloading-title = { $quality ->
    [natural] { $language }: இயற்கையான குரலைப் பதிவிறக்குகிறது
   *[standard] { $language }: வழக்கமான குரலைப் பதிவிறக்குகிறது
}

## Create audiobook on the book screen (design/quire/BookAudiobook*.dc.html).

# The line of the book screen while the app makes the audiobook.
listen-audiobook-creating = ஒலிப்புத்தகத்தை உருவாக்குகிறது · { $percent }%
# The muted line under the bar of the audiobook, before the voice spoke its first sentence.
listen-audiobook-starting = தொடங்குகிறது…
# The muted line under the bar of the audiobook: the time left, at the speed of the voice
# on this computer.
listen-audiobook-left-hours = சுமார் { $hours } ம.நே. மீதம்
listen-audiobook-left-minutes = சுமார் { $minutes } நிமி. மீதம்
# The line of the book screen after the user stopped the audiobook
# (design/quire/BookAudiobookStopped.dc.html).
listen-audiobook-stopped = { $percent ->
    [0] ஒலிப்புத்தகம் தொடக்கத்துக்கு அருகில் நிறுத்தப்பட்டது
   *[other] ஒலிப்புத்தகம் { $percent }%-இல் நிறுத்தப்பட்டது
}
# The muted line under it.
listen-audiobook-stopped-note = இதுவரை உருவாக்கிய ஒலி அப்படியே வைக்கப்பட்டுள்ளது.
# The button that goes on with a stopped audiobook.
listen-audiobook-continue = தொடர்ந்து உருவாக்கு
listen-audiobook-ready = ஒலிப்புத்தகம் தயார் · { $size }
# What a screen reader hears once when the app starts to make the audiobook. The meter
# says the percent.
listen-audiobook-creating-spoken = ஒலிப்புத்தகத்தை உருவாக்குகிறது
# What a screen reader hears when the audiobook is ready: what it holds, its size, and the
# button that plays it. The line of the screen gives only the size.
listen-audiobook-ready-spoken = முழுப் புத்தகத்தின் ஒலிப்புத்தகம் தயார்: { $size }. ரீடரில் கேள் என்ற பொத்தான் அதை இயக்கும்.
# The toast at the end of an audiobook while the window shows another book: the title of
# the book, then the end. "The audiobook of “Middlemarch” is ready: 290 MB. The button
# Listen in the reader of its page plays it."
listen-audiobook-ready-of = “{ $title }”-இன் ஒலிப்புத்தகம் தயார்: { $size }. அதன் புத்தகப் பக்கத்தில் உள்ள ரீடரில் கேள் என்ற பொத்தான் அதை இயக்கும்.
# The same toast after a failure. $reason is a whole message: a message of fault.ftl, or a
# message of core.ftl of the audiobook (core-audiobook-*, core-download-stopped).
listen-audiobook-failed-of = “{ $title }”-இன் ஒலிப்புத்தகம் உருவாக்கப்படவில்லை. { $reason }
# The muted line under it: the audiobook is not an audio file for other apps.
listen-audiobook-ready-note = இது { -brand-name }-இல் மட்டுமே இயங்கும், பிற ஆப்ஸில் இயங்காது.
# The note of the voice menu of the player bar and of the Voice field of Edit details
# while the book has an audiobook: the reader plays it only in its voice
# (design/quire/ReaderListeningVoiceAudiobook.dc.html). $voice is the name of the voice
# ("Heart").
listen-audiobook-voice-note = ஒலிப்புத்தகம் { $voice } குரலில் மட்டுமே இயங்கும். வேறொரு குரல் அது இல்லாமல் படிக்கும்.
# The line under "Create audiobook" in the menu: the voice that reads it ("Heart · Natural").
listen-read-by = படிப்பது: { $voice }
# What a screen reader hears of that line: the voice, named as a voice ("Read by Heart"
# sounded like "by heart") with its spoken name ("Heart, American, Natural"), and if the
# book has no voice of its own, "(Automatic)" after the voice that Automatic picked, as
# Edit details says. The menu shows "Read by".
listen-voice-spoken = குரல்: { $voice }
listen-voice-automatic-spoken = குரல்: { $voice } (தானியங்கு)
# The name of the item "Create audiobook" for a screen reader: its label (`$label`) and its
# second line (`$line`) in one name, as the other items of the menu say theirs.
listen-create-audiobook-spoken = { $label }, { $line }
# The line under "Create audiobook" if no voice of the language of the book is ready.
listen-first-download-voice = முதலில் அமைப்புகளில் ஒரு குரலைப் பதிவிறக்கவும்
# The item of the "…" menu. It ends with "…" if it asks for the voice.
listen-create-audiobook-ask = ஒலிப்புத்தகத்தை உருவாக்கு…
listen-create-audiobook = ஒலிப்புத்தகத்தை உருவாக்கு
# The alert of "Remove…" of an audiobook.
listen-audiobook-remove-title = “{ $title }”-இன் ஒலிப்புத்தகத்தை அகற்றவா?
listen-audiobook-remove-text = { $system ->
    [mac] அதன் { $size } இந்த Mac-இலிருந்து அகற்றப்படும். நீங்கள் அதை மீண்டும் உருவாக்கலாம்.
   *[other] அதன் { $size } இந்தக் கணினியிலிருந்து அகற்றப்படும். நீங்கள் அதை மீண்டும் உருவாக்கலாம்.
}
# The buttons of the audiobook on the book screen.
listen-audiobook-stop = நிறுத்து
listen-audiobook-listen = ரீடரில் கேள்
listen-audiobook-remove = அகற்று…
# The buttons of the alert of "Remove…" of an audiobook.
listen-audiobook-alert-remove = ஒலிப்புத்தகத்தை அகற்று
listen-audiobook-alert-cancel = ரத்துசெய்
# The sheet that asks for the voice of an audiobook (design/quire/BookAudiobookVoice.dc.html).
listen-voice-sheet-title = ஒலிப்புத்தகத்தை உருவாக்கு
listen-voice-sheet-note = { -brand-name } இந்தக் குரலில் முழுப் புத்தகத்தையும் முன்கூட்டியே படித்து வைக்கிறது, அதனால் ரீடரில் “கேள்” உடனே, ஆஃப்லைனிலும் இயங்கும். ஒலிப்புத்தகம் { -brand-name }-இல் மட்டுமே இயங்கும். புத்தகம் ரீடரிலும் இந்தக் குரலைப் பயன்படுத்துகிறது.
# The note of the sheet while a stopped run kept part of the audiobook: another voice starts
# again and removes it. $voice is the voice of that run ("Heart").
listen-voice-sheet-note-kept = { -brand-name } இந்தக் குரலில் முழுப் புத்தகத்தையும் முன்கூட்டியே படித்து வைக்கிறது, அதனால் ரீடரில் “கேள்” உடனே, ஆஃப்லைனிலும் இயங்கும். ஒலிப்புத்தகம் { -brand-name }-இல் மட்டுமே இயங்கும். புத்தகம் ரீடரிலும் இந்தக் குரலைப் பயன்படுத்துகிறது. வேறொரு குரல் ஒலிப்புத்தகத்தை மீண்டும் தொடங்கும், { $voice } குரலில் உருவாக்கிய { $percent }% அகற்றப்படும்.
listen-voice-sheet-other = பிற குரல்கள்: அமைப்புகள் › வாசிப்பு › கேள்.
listen-voice-sheet-cancel = ரத்துசெய்
listen-voice-sheet-create = ஒலிப்புத்தகத்தை உருவாக்கு
# The description of the sheet for a screen reader: the book (`$book`, "Walden · Henry David
# Thoreau"), the note, what the audiobook holds, and the keys of the voices.
listen-voice-sheet-spoken = { $book }. ஒலிப்புத்தகத்தைப் படிக்கும் குரல். புத்தகம் ரீடரிலும் இதைப் பயன்படுத்துகிறது. ஒலிப்புத்தகம் முழுப் புத்தகத்தையும் கொண்டுள்ளது. அம்புக்குறி விசைகள் குரலைத் தேர்வுசெய்யும். பிற குரல்கள்: அமைப்புகள் › வாசிப்பு › கேள்.
# The description of the button "Create audiobook" of the sheet for a screen reader.
listen-voice-sheet-create-spoken = குறியிட்ட குரலில், முழுப் புத்தகத்தின் ஒலிப்புத்தகத்தை உருவாக்கும்.

## The voice picker (design/quire/SettingsSpeakPicker.dc.html).

# The button of a download that runs.
listen-picker-stop = நிறுத்து
# The question of the trash button of a download, with the size that it frees.
listen-picker-remove-ask = { $size }-ஐ அகற்றவா?
listen-picker-cancel = ரத்துசெய்
listen-picker-remove = அகற்று
# The tooltip of the trash button of the group Natural or Standard. `$quality` is natural
# or standard.
listen-picker-remove-group = { $quality ->
    [natural] இயற்கையான குரல்களை அகற்று…
   *[standard] வழக்கமான குரல்களை அகற்று…
}
# The tooltip of the trash button of one voice.
listen-picker-remove-voice = { $voice }-ஐ அகற்று…
# The mark of a group whose download is ready.
listen-picker-ready = தயார்
# The tooltip of the play button of a voice.
listen-picker-stop-sample = மாதிரியை நிறுத்து
listen-picker-play-sample = மாதிரியை இயக்கு
# The play button of a voice for a screen reader, with the name of the voice ("Emma").
listen-picker-stop-sample-spoken = { $voice }-இன் மாதிரியை நிறுத்து
listen-picker-play-sample-spoken = { $voice }-இன் மாதிரியை இயக்கு
# A row of the picker for a screen reader: the name of the voice and its accent
# ("Emma, American").
listen-picker-voice-spoken = { $voice }, { $accent }
# The description of a voice of the picker that is not on this computer.
listen-picker-voice-not-ready = இன்னும் பதிவிறக்கப்படவில்லை. Tab அதன் பதிவிறக்கு பொத்தானுக்குச் செல்லும்.
# The Download button of one voice for a screen reader: "Download Joe, 64 MB". The button
# shows only "Download" or "Try again".
listen-picker-download-voice-spoken = { $voice }-ஐப் பதிவிறக்கு, { $size }
listen-picker-try-again-voice-spoken = { $voice }-ஐப் பதிவிறக்க மீண்டும் முயல்
# The note of the picker for a screen reader: the voice of the language by its name and
# its accent ("English books use Heart, American"). The note of the screen says "the voice
# with the check".
listen-picker-note-spoken = ஒரு புத்தகத்துக்குச் சொந்தக் குரல் இல்லாவிட்டால், { $language } மொழியில் உள்ள புத்தகங்கள் { $voice }, { $accent } குரலைப் பயன்படுத்துகின்றன.
# The same while no voice of the language is ready.
listen-picker-note-none-spoken = { $language } மொழிக்கு இன்னும் எந்தக் குரலும் தயாராக இல்லை.
# The keys of the voices, after the note of the picker, for a screen reader.
listen-picker-keys-spoken = மேல், கீழ் அம்புக்குறி விசைகள் குரலிலிருந்து குரலுக்கு நகரும், Space ஒன்றைத் தேர்வுசெய்யும். குரலுக்கு முன் உள்ள பொத்தான் அதன் மாதிரியை இயக்கும்.
# After the note of the picker, for a screen reader, while the user has chosen no voice of
# the language: Automatic gives a book the voice of the accent of its spelling.
listen-picker-automatic-spoken = நீங்கள் இங்கே ஒரு குரலைத் தேர்வுசெய்யும் வரை, வேறோர் எழுத்துக்கூட்டல் முறையில் உள்ள புத்தகம் அதன் உச்சரிப்புக்கான குரலைப் பெறும்.
# A group of the picker for a screen reader, with what its download holds. The screen shows
# the title ("Natural") and the note ("92 MB · also adds French") apart.
listen-picker-natural-spoken = இயற்கையான குரல்கள்: { $size } அளவுள்ள ஒரே பதிவிறக்கம், கூடவே { $languages } சேர்க்கப்படும்
listen-picker-natural-alone-spoken = இயற்கையான குரல்கள்: { $size } அளவுள்ள ஒரே பதிவிறக்கம்
listen-picker-standard-spoken = வழக்கமான குரல்கள்: ஒவ்வொரு குரலுக்கும் { $sizes }
# The group Natural of the picker for a screen reader once its download is on this computer.
listen-picker-natural-ready-spoken = இயற்கையான குரல்கள்: தயார்
listen-picker-done = முடிந்தது
