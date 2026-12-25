+++
title = "Read EPUB books aloud on Linux with offline text to speech"
description = "Readwyn's deb and rpm packages read an EPUB aloud with voices that run on your computer: no speech-dispatcher, no system voices, and no network after one download."
date = 2026-11-27
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["linux", "listening", "epub"]
topic = "linux"
order = 103
share = "linux-library"
share_alt = "The library of Readwyn on Linux, with covers in a grid and the window controls at the top right"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2026-11-27T13:00:00Z"
+++

Install [Readwyn for Linux](/features/#linux) from its [deb or rpm package](/download/), open an EPUB, and click [“Listen”](/features/#listen) in the top bar of the reader. The first click offers a voice to download. After that one download, the book is read aloud by a voice that runs on your own processor, with no network and without the speech service of your desktop: Listen never uses a system voice.

## What a fresh install does

In Readwyn's check on an Ubuntu 24.04 desktop with GNOME, the new home folder held no voice and no model. Opening Marcus Aurelius's “Meditations” and clicking “Listen” brought up the offer. On Linux the offer reads:

> “Listen with a natural English voice?”
>
> “It reads on this computer with no network, and adds Spanish, French, Portuguese and Italian.”

The download is about 100 MB. When it finished, Emma · Natural, a British English voice, started reading. The text being read was marked on the page, and the page turned with the voice. A Standard voice, Cori, then downloaded from the voice picker, and the voice chip switched to it without losing the place. In the reader today, “Voices…” at the end of the voice chip's menu opens that picker.

A later check of the installed package, which could reach no program outside the package, downloaded voices and spoke with them: nothing else has to be installed, and the voice needs no network from then on.

## What the package carries, and what it doesn't

The packages come for x86_64 and arm64 and install on Ubuntu 22.04 LTS and later, Debian 12 and later, and the Fedora releases that Fedora supports ([on Ubuntu](/blog/install-readwyn-on-ubuntu/), [on Fedora](/blog/install-readwyn-on-fedora/)). For listening, they bring two things of their own:

- the ONNX Runtime library that runs the voices, at `/usr/lib/readwyn/libonnxruntime.so`;
- an `espeak-ng` program at `/usr/lib/readwyn/espeak-ng`, which Readwyn runs as a separate program to turn text into sounds for most of its voices.

They bring no voice, no model, and no espeak-ng data. Those arrive with the voice you choose, and the data for each language comes with its voices. So Readwyn doesn't need the `espeak-ng` of your distribution. The sound goes out through ALSA, which the package depends on.

Listen doesn't need speech-dispatcher either. The package only recommends it, for the speak button of the dictionary: a looked-up word is spoken with the book's downloaded voice if there is one, and only otherwise with the voice of the system. A German word always uses the voice of the system.

The voices aren't the ones a desktop already has. The Standard voices are retrained Piper voices, German's Natural voices come from Pocket TTS, and the other Natural voices are Kokoro. Readwyn's list has only voices whose licence allows commercial use, and no voice cloning. In the app you see only the labels, Natural and Standard.

## The rest works as on the Mac

The player bar, the speed from 0.75× to 2×, Space to play and pause, “Listen from here” on a selected word, and the twelve languages are the same on both systems. [Read an EPUB aloud on a Mac](/blog/read-epub-aloud-on-mac/) goes through them, with the table of voices. On Linux every “this Mac” of Listen reads “this computer”, so a Natural voice that can't keep up on your machine says “Slower on this computer: can pause while it prepares” in the picker, and the note of Settings › Reading › Listen says “Books are read aloud on this computer, with no network.”

“Create audiobook” is in the “…” menu of a book on Linux too. In Readwyn's test of the installed package, Grimms' Fairy Tales read by Cori · Standard came to 110 MB. After a restart the audiobook was ready, and it played without the voice having to speak it again. As on the Mac, it plays only in Readwyn: there's no export to an audio file.

Apple's approach on a Mac is in [can Apple Books read a book aloud on a Mac?](/blog/apple-books-read-aloud-on-mac/), and [which Kindles and Kobos read aloud](/blog/text-to-speech-on-e-readers/) covers e-readers.
