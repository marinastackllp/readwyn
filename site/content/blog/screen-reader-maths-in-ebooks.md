+++
title = "Can a screen reader read the maths in an ebook?"
description = "Only if the book holds its maths as MathML, the reading app hands it to the screen reader, and the screen reader can speak maths. What the tests of reading apps found."
date = 2026-11-27
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["accessibility", "maths", "epub"]
topic = "accessibility"
order = 8
share = "mac-reader-maths"
share_alt = "Two pages of a book in Readwyn with formulas set in the text: fractions, the quadratic formula, a sum, a 2 by 2 matrix, and an integral"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2026-11-27T13:00:00Z"
+++

Yes, but three things have to line up. The book has to carry its equations as MathML, the markup language for maths, rather than as pictures. The reading app has to pass that markup to the screen reader. And the screen reader has to know how to speak maths, ideally letting you step into a fraction or a root rather than hearing the whole thing as one flat string. When any of the three is missing, you hear a garbled line, an image's alt text, or nothing at all.

## What the tests found

The DAISY Consortium, the body behind the [DAISY talking-book standard](/blog/what-is-daisy-format/), runs [epubtest.org](https://epubtest.org/), where volunteers and accessibility experts test reading apps with screen readers against a set of test books. One test in the book for non-visual reading is about maths: it holds a block formula and an inline one in MathML, and passes if the screen reader recognises them as maths and lets you explore them in detail. For the current version of the book (2.0.1), the site lists 54 results for this test, 27 passes and 27 failures. These are nine of them, for the apps of Apple, Amazon, Kobo and Google and two readers that passed with NVDA, as the [results pages](https://epubtest.org/results) showed them in November 2026:

| App and screen reader | Result | What the tester noted | Last updated |
|---|---|---|---|
| [Apple Books, VoiceOver, iOS 26.2.1](https://epubtest.org/results/533) | Pass | VoiceOver offers ways to move inside the equation in its rotor, and also reads the alt text | July 2026 |
| [Apple Books 5.2, VoiceOver, macOS 13.5.1](https://epubtest.org/results/3725) | Fail | VoiceOver stopped at a horizontal line and couldn't get past it with VO-Right Arrow, and the maths was spoken as flat text with no structure | March 2025 |
| [Kindle 7.62, VoiceOver, iOS 26.5](https://epubtest.org/results/508) | Pass | Read character by character, then the alt text as well, so twice | September 2026 |
| [Kindle for Windows, NVDA, Windows 11](https://epubtest.org/results/509) | Fail | NVDA said “image graphic” | August 2026 |
| [Kobo 11.3.1, VoiceOver, iOS 26.5](https://epubtest.org/results/3672) | Pass | The equation was read correctly when the focus reached it | September 2026 |
| [Kobo 10.8.2, TalkBack, Android 16](https://epubtest.org/results/3717) | Fail | TalkBack didn't announce the subtraction, how x and y relate to the numbers, or the alt text | September 2026 |
| [Play Books, TalkBack, Android 16](https://epubtest.org/results/539) | Fail | TalkBack reached each character but not the structure, such as the numerator | October 2026 |
| [Thorium Reader, NVDA, Windows](https://epubtest.org/results/3632) | Pass | NVDA read the maths with its MathCAT add-on, though Thorium didn't always display the pages with maths | August 2026 |
| [Colibrio Reader, NVDA, Chrome, Windows 11](https://epubtest.org/results/3605) | Pass | Worked as expected | February 2026 |

The screen reader matters as much as the app. Over all 54 results, Narrator on Windows failed all seven times that testers tried it, in six apps, and TalkBack on Android failed in all ten. NVDA and JAWS passed in 15 of their 20 results on Windows, and VoiceOver on iOS in 10 of 12.

The same app can pass on one system and fail on another: Kobo passed with VoiceOver on iOS and failed with TalkBack on Android. The one Mac result for this test is Apple Books on macOS 13, from March 2025, so it says little about a current Mac. The rows come from individual testers on particular versions, so the table is a snapshot. The site also has a separate test book for maths, but in November 2026 it listed [no published results](https://epubtest.org/results/topic/math) for it.

## Pictures and plain text

Some ebooks put each equation in as an image. A screen reader can then read only the image's alt text, if the publisher wrote one. There's no numerator or denominator to step into. The [DAISY Knowledge Base](https://kb.daisy.org/publishing/docs/html/mathml.html) calls an image with alt text the less reliable choice, though more likely to work in old reading systems.

Typing a simple equation as ordinary text isn't much better. The Knowledge Base warns that assistive technologies often skip some of the symbols of an untagged equation such as “x + y = z”. If a publisher does not use MathML for it, the Knowledge Base says to wrap it in an element with the role `math`, so that the screen reader can change how it speaks.

MathML has an `alttext` attribute for a text version of the formula, and DAISY's [Best Practices for Authoring MathML in EPUB](https://daisy.github.io/transitiontoepub/best-practices/mathML/mathMLBestPractices.html) of December 2025 tells publishers not to use it, because current software doesn't treat it as a fallback and screen readers end up reading the maths twice. The same document says MathML should be used for maths, and the DAISY announcement on [Inclusive Publishing](https://inclusivepublishing.org/news-and-events/news/best-practices-for-authoring-mathml-in-epub/) gives the reason: browsers and ebook reading systems now widely support it.

## Screen readers that know maths

On Windows and Linux, several screen readers get their maths speech from one library, MathCAT, which turns MathML into speech and braille and lets you move around an expression. The DAISY Consortium [lists](https://daisy.org/mathcat) screen readers that use it, among them JAWS, NVDA, Dolphin ScreenReader, Dolphin SuperNova and Orca, and reading tools such as EasyReader, Thorium Reader and Kurzweil 3000. Its braille output covers codes such as Nemeth and UEB. DAISY also notes that MathCAT depends mainly on one developer. Its board approved a 12-month pilot, from November 2025 to October 2026, to coordinate the development of MathCAT and look at who could look after it in the long term.

## On a Mac in Readwyn

Readwyn, our EPUB reader for the Mac, draws MathML itself and gives each formula to VoiceOver as words built from its structure, “the fraction x plus 1, over 2, end fraction”, or as the publisher's description if the book has one. In a display formula, the VoiceOver cursor moves into its parts: “a plus b numerator”, “2 denominator”. Listen, the app's read-aloud, speaks the same words.
