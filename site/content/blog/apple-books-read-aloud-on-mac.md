+++
title = "Can Apple Books read a book aloud on a Mac?"
description = "Yes, two ways: the Play button for books with recorded narration, and Edit › Speech › Start Speaking for any other book, in the Mac's own voice."
date = 2026-11-27
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["accessibility", "listening", "reading"]
topic = "accessibility"
order = 6
share = "mac-reader-listening"
share_alt = "A page of Middlemarch in the Readwyn reader, with the player bar of Listen floating under the text and the spoken word marked in the accent colour"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2026-11-27T13:00:00Z"
+++

Yes, in two different ways. A book that comes with its own recorded narration has a Play button in the toolbar at the top of the book, and the narrator's voice reads it to you. Any other book can be read by the Mac's own synthetic voice: go to the page you want to hear and choose Edit › Speech › Start Speaking. Both are in [Apple's guide to reading in Books on Mac](https://support.apple.com/guide/books/ibks5f526382/mac), under “Have a book read to you”.

## Books with the Read Aloud feature

Apple's guide puts it as “books that include the Read Aloud feature”. These are books whose publisher recorded a narrator and timed the recording against the text, using the EPUB 3 part called Media Overlays. Apple's [guide for publishers](https://help.apple.com/itc/booksassetguide/en.lproj/static.html) says it supports this “only in fixed-layout books”, where every page has a set design ([fixed layout or reflowable](/blog/fixed-layout-vs-reflowable/)).

The pop-up menu next to the Play button chooses how the pages turn. Apple's publisher guide describes what happens next: reading begins on the current page, the text is highlighted as it's read (word by word, sentence by sentence, or not at all, depending on how the book was made), and with automatic page turns on, the page turns when its audio has finished.

## Every other book

For a book without narration, the Mac does the reading. Open the book, go to the page, and choose Edit › Speech › Start Speaking; Edit › Speech › Stop Speaking ends it ([Apple's help](https://support.apple.com/guide/mac-help/mh27448/mac)). Apple's guide for Books says only to go to the page you want to hear. It doesn't say whether the voice carries on to the next page by itself, so try it on your own book.

The voice is the Mac's system voice, set in System Settings. In the [macOS 27 guide](https://support.apple.com/guide/mac-help/change-the-voice-your-mac-uses-to-speak-text-mchlp2290/27/mac/27) that's Accessibility › Read & Speak › System voice. The Info button next to it lists more voices by language, each with a Play button for a sample, and a voice that isn't on the Mac yet is downloaded from Apple before you can use it. The same Info button holds how fast and how loud the voice speaks, and Pronunciations lets you fix a word it gets wrong.

## A shortcut, and a controller

Turn on “Speak selection” in the same Read & Speak settings and you can start speech from the keyboard instead of the menu. [Apple's help](https://support.apple.com/guide/mac-help/mh27448/mac) gives Option-Esc as the default shortcut, and pressing it again stops. Select a passage first and the Mac reads only that; with nothing selected, it reads the text it finds in the window. The Info button next to “Speak selection” sets three useful extras: a highlight on each word, each sentence, or both as they're spoken; the colours of those highlights; and when to show an onscreen controller, which changes the speed, steps back or forward one sentence, pauses, and stops.

VoiceOver, the screen reader built into macOS, is the other route. It describes every item on the screen, and you control the Mac with the keyboard. Apple mentions it as a tip on the same help page.

## Elsewhere

Readwyn's Listen is another way to have an EPUB read on a Mac, with a voice that you download once and that then runs on the computer without a network, and the page follows along ([how it works](/blog/read-epub-aloud-on-mac/)). It does the same [on Linux](/blog/read-epub-aloud-on-linux/). On a Kindle or a Kobo, what you get depends on the model and, in Kobo's case, on the country ([which e-readers read aloud](/blog/text-to-speech-on-e-readers/)).
