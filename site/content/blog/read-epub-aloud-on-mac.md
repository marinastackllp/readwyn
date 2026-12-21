+++
title = "Read an EPUB aloud on a Mac with a natural voice"
description = "Click Listen in Readwyn, download a voice once, and the book reads aloud on your Mac with no network. Create audiobook speaks a whole book ahead of time."
date = 2026-11-27
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["listening", "reading", "languages", "epub"]
topic = "listening"
order = 1
share = "mac-reader-listening"
share_alt = "A page of Middlemarch in the Readwyn reader, with the player bar of Listen floating under the text and the spoken word marked in the accent colour"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2026-11-27T13:00:00Z"
+++

Open the EPUB in [Readwyn](/download/) and click [“Listen”](/features/#listen) in the top bar. The app ships with no voice, so the first click brings an offer: “Listen with a natural English voice?”, a download of about 100 MB. Accept it, and the book starts reading as soon as the voice is ready. From then on the voice runs on your Mac's own processor with no network, the page turns with it, and the word being spoken carries a wash of your accent colour.

{{<plate screen="reader-listening" alt="A spread of Middlemarch, Book II, Chapter XX, in the Readwyn reader. The word “amazement” has a light wash of the accent colour. A floating bar under the text holds back, pause, forward, the speed 1×, the voice chip Heart · Natural, and “14 min left in chapter”." caption="The player bar floats over the foot of the pages and covers the page number, never the text." />}}

## The offer, and what it downloads

The offer says why the download is worth it: “It reads on this Mac with no network, and adds Spanish, French, Portuguese and Italian.” One download of the Natural voices covers those five languages. Next to Download are “Not now” and “Voices…”, which opens the voice picker over the reader if you'd rather have a smaller Standard voice.

Listen never uses the system voices of macOS, and nothing is sent anywhere to be read. It reads only with voices from a list that comes with Readwyn, every one downloaded by you, and each has one of two labels: Natural or Standard. A Standard voice is a download of its own, 64 to 78 MB, and asks less of the processor. If a Natural voice can't keep up on your Mac, the picker says “Slower on this Mac: can pause while it prepares” under it, and unless you've chosen a voice yourself, Readwyn reads with a ready Standard voice instead.

## The languages

Every voice passed a pronunciation check before it went into Readwyn's list. Four languages have both kinds, two have only Natural voices, and six have only Standard ones:

| Language | Natural | Standard |
|---|---|---|
| English | Heart, Bella, Michael (American); Emma, George, Fable (British) | Joe, Kathleen, Norman (American); Cori, Jenny, Alba (British) |
| Spanish | Dora, Alex | Davefx, Sharvard |
| French | Siwis | Siwis |
| Italian | Sara, Nicola | Serena, Paola |
| Portuguese (Brazil) | Dora, Alex | none |
| German | Anna, Jürgen, Eponine, Michael, Vera | none |
| Dutch | none | Pim, Ronnie, Alex (the Netherlands); Nathalie, Rdh (Flanders) |
| Polish | none | Darkman |
| Czech | none | Jirka |
| Chinese (Mandarin) | none | Chaowen |
| Finnish | none | Harri |
| Russian | none | Dmitri |

German's Natural voices come as a separate download of 160 MB. A book in a language outside the table, Japanese for example, gets a plain answer in Settings: “No voices for Japanese yet.”

Settings › Reading › Listen lists the languages of the books in your libraries, each with its voice (“Heart · Natural”), a play button, and “Change…”. The picker that “Change…” opens has a sample for every voice, even one you haven't downloaded: a short clip ships with the app for that. Left alone, Readwyn chooses the nearest accent, so an Australian novel gets a British voice and a Canadian one an American voice. The voice chip on the player bar, or the Voice field of Edit details, gives one book a voice of its own.

## While it reads

The bar has back, play or pause, forward, the speed, the voice chip, and the time left in the chapter. Space plays and pauses. Back and forward move a sentence at a time; back restarts the current sentence if more than 2 seconds of it played. The speed runs from 0.75× to 2× and keeps the pitch of the voice, and a change of speed or of voice carries on from the word that was playing, not from the start of the sentence.

The page follows the voice. Turn somewhere else and the page stays where you put it; where the time left was, the bar then offers “Back to voice” and “Listen here”. To start at a particular word, select it and click the headphones button, “Listen from here”, in the popover.

Readwyn doesn't convert the book before it speaks. It keeps about five pages of audio ready ahead of you and leaves short pauses: a quarter of a second after a sentence, longer after a paragraph and a heading. A formula is read as words (“the fraction x plus 1, over 2, end fraction”). A book that comes with its own read-along narration, EPUB Media Overlays, plays that recording by default instead of a voice.

## Create audiobook

To have the whole book spoken in the background, open the book's page in the library and pick “Create audiobook” from the “…” menu. Its second line names the voice that will read (“Read by Heart · Natural”). With more than one voice ready for the book's language, the item becomes “Create audiobook…” and a sheet asks which one, with a sample of each; the voice you pick becomes the book's voice in the reader too.

While it runs, the space under the cover shows “Creating audiobook · 34%” with Stop. Stopping or quitting loses nothing: the next run carries on from the sentences already made. At the end you get “Audiobook ready · 290 MB”, “Listen in the reader”, and “Remove…”.

In Readwyn's own test, in a macOS virtual machine, Grimms' Fairy Tales (about 417 pages) with Cori · Standard gave 4,802 sentences and 7 h 56 min of audio in 113 MB. It took 6 min 42 s to make, about 71 times faster than listening to it.

One limit matters if you want an audiobook file: the audiobook plays only in Readwyn. There's no export to a file, so you won't get an M4B or an MP3 to copy to a phone or another app. What you get instead is audio that the reader plays without the voice having to speak it again, with the page following along. Each audio file also carries a machine-readable mark that says a computer generated it.

## On Linux, in Apple Books, and on an e-reader

The same voices read on Linux, also with no network: [read EPUB books aloud on Linux](/blog/read-epub-aloud-on-linux/) covers what the packages bring. Apple Books has a Play button for the books that include its Read Aloud feature, and Edit › Speech › Start Speaking for any book ([can Apple Books read a book aloud on a Mac?](/blog/apple-books-read-aloud-on-mac/)). For e-readers, see [which Kindles and Kobos read aloud](/blog/text-to-speech-on-e-readers/).
