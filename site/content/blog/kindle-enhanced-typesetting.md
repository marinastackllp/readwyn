+++
title = "What does “Enhanced typesetting: Enabled” mean on a Kindle book?"
description = "What the “Enhanced typesetting” line on a Kindle book's Amazon page changes on your screen, which Kindles and apps use it, and why some books say “Not Enabled”."
date = 2026-11-03T04:32:13+05:30
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "mobi-azw3", "file-formats", "typography"]
topic = "format-guides"
order = 4
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 8
+++

“Enhanced typesetting: Enabled” on a Kindle book's Amazon page means that Amazon has built a version of the book for the layout engine it introduced in 2015. On a Kindle e-reader from the sixth generation on, a Fire tablet from the third generation on, or a Kindle app, that version hyphenates long words and keeps the gaps between words more even, kerns letter pairs and joins ligatures, sizes drop caps to your font settings, lets you choose left-aligned text instead of justified, and works with Page Flip where the device has it. It's also what Assistive Reader, the read-aloud feature of recent Kindles and the Kindle apps, needs. “Not Enabled” means every reader gets the older KF8 version, which reads normally without those features. Neither you nor the author can switch it: Amazon [turns it on itself](https://kdp.amazon.com/en_US/help/topic/G202087570) “when possible”.

## Where the line appears

On amazon.com a Kindle edition shows the line twice: in the row of facts below the book's description, beside Page Flip and Word Wise, and in the Product details list further down, as “Enhanced typesetting : Enabled”. On 5 December 2026, Neal Stephenson's [Quicksilver](https://www.amazon.com/dp/B000FC1PJI) read “Enabled” on all four lines: “Enhanced typesetting”, Page Flip, Word Wise and X-Ray. The Kindle edition of [Watchmen (2019 Edition)](https://www.amazon.com/dp/B07ST6DPBQ), a comic of 449 pages and 1.3 GB, read “Not Enabled” for all four, and “Guided View: Enabled” instead.

## What changes on the screen

Amazon's [Kindle Publishing Guidelines](https://kindlegen.s3.amazonaws.com/AmazonKindlePublishingGuidelines.pdf) (version 2026.3, appendix A) list what the engine does:

- Hyphenation and justification that leave fewer large gaps between words.
- Kerning of letter pairs, and ligatures.
- Drop caps from the publisher's file, redrawn to fit your font and size.
- Line height that your own setting controls in every book, and margins that don't cause awkward page breaks at large sizes.
- Text colours lightened or darkened as needed to stay readable on a dark, sepia or green page, with their hue kept.
- Pictures kept nearer the size and position that the print page had.
- At a large font size or on a short line, justified text falls back to left alignment, and two columns on a screen turned sideways become one.
- Tables laid out for the screen, with large ones opening in a viewer that pans and zooms, and text in tables you can highlight.
- Equations in MathML.

The same appendix names four features that only such books have: Page Flip, progressive download (you can start reading before the download finishes), high-definition images that zoom and pan better, and the option to switch from full justification to a [ragged right edge](/blog/justified-or-ragged-right/).

On the Kindle itself, two of these are easy to find. In the [Kindle Colorsoft user guide](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html), a tap at the top of the screen or a swipe up from the bottom opens Page Flip, and the alignment choice (justified or left) sits under the Page Display icon (Aa), in the Layout tab. The same guide says Assistive Reader “works with any Kindle book with Enhanced Typesetting” and tells you to check the store page for the line. [Amazon's help page](https://www.amazon.com/gp/help/customer/display.html?nodeId=TdHCSXXqsdhaVKt3Tc) puts Assistive Reader on Kindles from the 11th generation on, the Kindle Scribe and the Kindle Colorsoft, for books in English, Spanish, French, German and Italian. [Another](https://www.amazon.com/gp/help/customer/display.html?nodeId=TqLHvK6eo6O7DJVQoZ) puts it in the Kindle apps for iPhone, iPad, Android, Mac and Fire tablets. So a book marked “Not Enabled” can't be read aloud with it. [Read-aloud on Kindles and Kobos](/blog/text-to-speech-on-e-readers/) covers VoiceView, the screen reader, as well.

## Which Kindles and apps use it

Appendix A of the guidelines, and Amazon's [help page on the feature](https://kdp.amazon.com/en_US/help/topic/GNY87A6WM6EK6YEE), list the readers that get the new layout:

- Kindle e-readers from the sixth generation on ([which Kindle you have](/blog/which-kindle-do-i-have/) tells you yours).
- Fire tablets from the third generation on.
- Kindle for iOS 4.9 or later, and Kindle for Android 4.18.0 or later.
- Kindle for PC and Kindle for Mac 1.1 or later.

These are old versions, so any current Kindle app qualifies, though the guidelines put Page Flip only on some Kindles, Fire tablets and the apps for iOS and Android.

An older device receives the KF8 version of the same book. The two versions are different files: the new layout comes in Amazon's KFX format, KF8 in AZW3 ([what AZW3 and KFX files are](/blog/azw-azw3-and-kfx-files/)). On a Kindle connected by USB, a book with the new layout is a .kfx file. On the Kindle itself, the user guide's advice is to look the book up in the Kindle Store and read its list of features.

## Why a book says “Not Enabled”

Amazon builds the new version when it converts the publisher's file, and its help page on the feature says it is “continuously working” to make more titles compatible. A label of “Not Enabled” means the conversion didn't produce one. The guidelines give the usual reasons.

**The kind of book.** Ordinary reflowable books, the kind whose text you can resize, are the main case. Comics and picture books are fixed-layout books, laid out as pages. Amazon's [short help page for publishers](https://kdp.amazon.com/en_US/help/topic/G202087570) still says the engine applies to reflowable books only, while the guidelines' table of formats has said since revision 2025.1 that the fixed-layout formats support it too, except a comic with “hybrid text” (passages too wide to enlarge panel by panel). The Watchmen comic above is one fixed-layout book without it. The guidelines also say a dictionary doesn't support it.

**What's inside it.** A book with more than 25 SVG images isn't supported, and a book with large tables “might not” be. Appendix B lists the HTML tags and CSS values that the engine supports, and the ones it doesn't.

**The language.** The guidelines list 46 languages, from Afrikaans to Welsh, with Japanese, Simplified Chinese, Arabic, Hebrew and five Indian languages among them. Greek, Polish and Korean aren't on it, and the guidelines add that Kindle Direct Publishing doesn't support Russian or Swahili.

## Books you add yourself

A book that you copy to a Kindle with a USB cable is usually an AZW3, a MOBI or a PDF, not a KFX, so the Kindle lays it out the old way. Amazon's own guidelines warn publishers against testing on a device this way, because sideloading “does not provide an accurate preview of Enhanced Typesetting features.” Assistive Reader doesn't read them either: [The eBook Reader found](https://blog.the-ebook-reader.com/?p=27703) that it doesn't work with sideloaded books, and [Amazon's list](https://www.amazon.com/gp/help/customer/display.html?nodeId=TqLHvK6eo6O7DJVQoZ) covers only books bought, borrowed through Kindle+ (the [new name](https://9to5mac.com/2026/10/22/amazon-unveils-kindle-subscription-a-rebrand-with-more-audiobooks/) of Kindle Unlimited) or Prime Reading, or shared in Family Library.

Send to Kindle is different. Since late September 2023, documents sent that way have arrived as KFX files on many Kindles and apps. [eBookFriendly reported](https://ebookfriendly.com/new-features-added-to-send-to-kindle-2023/) that EPUB, HTML, TXT and RTF files, and Word and PDF files sent with “Make layout adjustable”, gained Page Flip and “some Enhanced Typesetting features”. [The eBook Reader](https://blog.the-ebook-reader.com/?p=25397) saw KFX documents on the Kindle Scribe, the Kindle apps for iOS and Android, and Kindle e-readers from the third Paperwhite on, and suggested downloading older documents again. A document has no store page, so there's no label to check, and [Assistive Reader is greyed out](https://blog.the-ebook-reader.com/?p=27703) for it, with the message that text-to-speech is not available for this book. [Sending an EPUB to a Kindle](/blog/send-epub-to-kindle/) covers that route and its errors.

## If you publish on Kindle Direct Publishing

There's no setting to tick. Amazon enables the engine automatically when the book allows it, as its [help for publishers](https://kdp.amazon.com/en_US/help/topic/G202087570) says. You can see the result before you publish. Open the book in [Kindle Previewer](https://kdp.amazon.com/en_US/help/topic/G202131170), Amazon's free app for Windows and macOS 12 or later, and choose View › Book Information: the “Enhanced Typesetting” line reads “Supported” when a reflowable book qualifies, and the same label appears in the Navigation pane. Previewer can't yet show the new layout for fixed-layout books.

If the line doesn't say “Supported”, the reasons above are the checklist, with appendix B of the guidelines for the tags and values one by one. KDP takes EPUB, Word or KPF files for a reflowable book, and EPUB or KPF for a fixed-layout one ([which file to upload](/blog/kindle-direct-publishing-file-formats/)).

## Where the engine came from

Amazon put the engine into the Kindle app for iPhone and iPad on 27 May 2015, with a new default font, [Bookerly](/blog/bookerly-kindle-font/), and a promise of pages that adapt to “any combination of screen size and font setting”, as [The Next Web reported](https://thenextweb.com/news/buy-the-book). On 17 June, the [press release](https://press.aboutamazon.com/2015/6/amazon-introduces-new-kindle-paperwhite-the-most-popular-kindle-now-even-better-still-only-119) for the third Kindle Paperwhite described hyphenation, kerning and ligatures, with the f and i of “first” drawn as one shape. E-readers got the engine in software 5.6.5 on 10 August 2015: the Voyage, the $79 basic Kindle with a touch screen, and the second and third Paperwhites, for books in seven languages, English, French, Italian, German, Spanish, Portuguese and Dutch ([The eBook Reader](https://blog.the-ebook-reader.com/2015/08/10/major-kindle-5-6-5-update-finally-arrives-with-bookerly-font-and-hyphens/)). The same update brought pop-up footnotes ([when footnotes don't pop up](/blog/footnotes-do-not-pop-up-on-kobo-or-kindle/)).
