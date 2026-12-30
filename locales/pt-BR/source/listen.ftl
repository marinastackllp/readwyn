listen-narration = Narration
listen-narration-source = From the book
listen-narration-line = Narration · From the book
listen-narration-spoken = Narration, from the book
listen-voice-name-spoken = { $voice }, { $accent }, { $quality }
listen-voice-automatic = { $voice } (Automatic)

listen-getting-ready = Getting it ready · { $percent }%
listen-download = Download
listen-try-again = Try again
listen-no-voices = No voices for { $language } yet.
listen-credit = { $voices }: { $source }, under{ " " }
listen-credit-end = .
listen-picker-title = { $language } voices
listen-picker-note = { $language } books use the voice with the check. A book can have its own voice in Edit details.
listen-picker-note-book = { $language } books use the voice with the check, “{ $title }” too. A book can have its own voice in Edit details.
listen-picker-note-own-voice = { $language } books use the voice with the check. “{ $title }” has its own voice, { $voice }: change it in the voice menu of the player.
listen-picker-voice-reads = { $voice } reads “{ $title }” now.
listen-picker-narration-plays = “{ $title }” plays its own narration.
listen-natural-note = { $size } · also adds { $languages }
listen-standard-note = { $sizes } for each voice
listen-prepares-ahead = { $system ->
    [mac] Slower on this Mac: can pause while it prepares
   *[other] Slower on this computer: can pause while it prepares
}
listen-speak-note = { $system ->
    [mac] Books are read aloud on this Mac, with no network.
   *[other] Books are read aloud on this computer, with no network.
}
listen-words-note = Looked-up words use these voices too. Without one, they use the system voice. A German word or short phrase always uses the system voice.

listen-chapter-left-under-minute = Under 1 min left in chapter
listen-chapter-left-hours = { $hours } h { $minutes } min left in chapter
listen-chapter-left-minutes = { $minutes } min left in chapter
listen-preparing = Preparing the voice…
listen-offer-title = { $quality ->
    [natural] Listen with a natural { $language } voice?
   *[standard] Listen with a standard { $language } voice?
}
listen-offer-note = { $system ->
    [mac] It reads on this Mac with no network.
   *[other] It reads on this computer with no network.
}
listen-offer-note-adds = { $system ->
    [mac] It reads on this Mac with no network, and adds { $languages }.
   *[other] It reads on this computer with no network, and adds { $languages }.
}
listen-downloading-title = { $quality ->
    [natural] Downloading a natural { $language } voice
   *[standard] Downloading a standard { $language } voice
}

listen-audiobook-creating = Creating audiobook · { $percent }%
listen-audiobook-starting = Starting…
listen-audiobook-left-hours = About { $hours } h left
listen-audiobook-left-minutes = About { $minutes } min left
listen-audiobook-stopped = { $percent ->
    [0] Audiobook stopped near the start
   *[other] Audiobook stopped at { $percent }%
}
listen-audiobook-stopped-note = The audio so far is kept.
listen-audiobook-continue = Continue
listen-audiobook-ready = Audiobook ready · { $size }
listen-audiobook-creating-spoken = Creating the audiobook
listen-audiobook-ready-spoken = The audiobook of the whole book is ready: { $size }. The button Listen in the reader plays it.
listen-audiobook-ready-of = The audiobook of “{ $title }” is ready: { $size }. The button Listen in the reader of its page plays it.
listen-audiobook-failed-of = The audiobook of “{ $title }” was not made. { $reason }
listen-audiobook-ready-note = It plays only in { -brand-name }, not in other apps.
listen-audiobook-voice-note = The audiobook plays only in { $voice }. Another voice reads without it.
listen-read-by = Read by { $voice }
listen-voice-spoken = voice: { $voice }
listen-voice-automatic-spoken = voice: { $voice } (Automatic)
listen-create-audiobook-spoken = { $label }, { $line }
listen-first-download-voice = First download a voice in Settings
listen-create-audiobook-ask = Create audiobook…
listen-create-audiobook = Create audiobook
listen-audiobook-remove-title = Remove the audiobook of “{ $title }”?
listen-audiobook-remove-text = { $system ->
    [mac] Its { $size } leave this Mac. You can create it again.
   *[other] Its { $size } leave this computer. You can create it again.
}
listen-audiobook-stop = Stop
listen-audiobook-listen = Listen in the reader
listen-audiobook-remove = Remove…
listen-audiobook-alert-remove = Remove audiobook
listen-audiobook-alert-cancel = Cancel
listen-voice-sheet-title = Create audiobook
listen-voice-sheet-note = { -brand-name } reads the whole book ahead in this voice, so Listen in the reader plays at once, also offline. The audiobook plays only in { -brand-name }. The book uses this voice in the reader too.
listen-voice-sheet-note-kept = { -brand-name } reads the whole book ahead in this voice, so Listen in the reader plays at once, also offline. The audiobook plays only in { -brand-name }. The book uses this voice in the reader too. Another voice starts the audiobook again, and the { $percent }% made in { $voice } goes.
listen-voice-sheet-other = Other voices: Settings › Reading › Listen.
listen-voice-sheet-cancel = Cancel
listen-voice-sheet-create = Create audiobook
listen-voice-sheet-spoken = { $book }. The voice that reads the audiobook. The book uses it in the reader too. The audiobook holds the whole book. The arrow keys choose the voice. Other voices: Settings › Reading › Listen.
listen-voice-sheet-create-spoken = Makes an audiobook of the whole book, in the voice with the check.

listen-picker-stop = Stop
listen-picker-remove-ask = Remove { $size }?
listen-picker-cancel = Cancel
listen-picker-remove = Remove
listen-picker-remove-group = { $quality ->
    [natural] Remove the Natural voices…
   *[standard] Remove the Standard voices…
}
listen-picker-remove-voice = Remove { $voice }…
listen-voices-not-removed = The voices were not removed. { $reason }
listen-language-not-added = The language was not added. { $reason }
listen-audiobook-not-removed = The audiobook was not removed. { $reason }
listen-picker-ready = Ready
listen-picker-stop-sample = Stop the sample
listen-picker-play-sample = Play a sample
listen-picker-stop-sample-spoken = Stop the sample of { $voice }
listen-picker-play-sample-spoken = Play a sample of { $voice }
listen-picker-voice-spoken = { $voice }, { $accent }
listen-picker-voice-not-ready = Not downloaded yet. Tab goes to its Download button.
listen-picker-download-voice-spoken = Download { $voice }, { $size }
listen-picker-try-again-voice-spoken = Try again to download { $voice }
listen-picker-note-spoken = { $language } books use { $voice }, { $accent }, unless a book has its own voice.
listen-picker-note-none-spoken = No { $language } voice is ready yet.
listen-picker-keys-spoken = Up and Down move from voice to voice, and Space chooses one. The button before a voice plays its sample.
listen-picker-automatic-spoken = Until you choose a voice here, a book in another spelling gets the voice of its accent.
listen-picker-natural-spoken = Natural voices: one download of { $size } that also adds { $languages }
listen-picker-natural-alone-spoken = Natural voices: one download of { $size }
listen-picker-standard-spoken = Standard voices: { $sizes } for each voice
listen-picker-natural-ready-spoken = Natural voices: ready
listen-picker-done = Done
listen-audiobook-not-made = The audiobook was not made. { $reason }
listen-audiobook-not-stopped = The audiobook was not stopped. { $reason }
listen-audiobook-not-loaded = { -brand-name } could not check the audiobook. { $reason }
listen-sample-not-played = The sample did not play. { $reason }
listen-sample-not-stopped = The sample did not stop. { $reason }
listen-voices-not-loaded = The voices did not load. { $reason }
