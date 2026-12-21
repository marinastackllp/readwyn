+++
title = "Can you read maths books on a Kindle or a Kobo?"
description = "Yes, if the book sets its equations in MathML: newer Kindles and Kobo e-readers draw it. Some maths ebooks use pictures of equations or fixed PDF pages instead."
date = 2126-01-01
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["maths", "epub", "kindle", "kobo"]
topic = "format-guides"
order = 20
share = "mac-reader-maths"
share_alt = "A spread of a sample book in the Readwyn reader, with fractions, roots, a matrix, a sum and an integral set in the text"
reviewed = 2026-11-21
review_rounds = 5
go_live_at = "2126-01-01T00:00:00Z"
+++

Yes, as long as the book sets its equations in MathML, the markup that EPUB 3 uses for maths. Amazon's [Kindle Publishing Guidelines](https://kindlegen.s3.amazonaws.com/AmazonKindlePublishingGuidelines.pdf) (version 2026.3) say its newer layout engine, “Enhanced Typesetting”, supports MathML, and they list Kindle e-readers from the sixth generation among the devices that have the engine. Kobo's guide for publishers, [kobolabs/epub-spec](https://github.com/kobolabs/epub-spec#mathml-support), says MathML works on its e-ink readers as well as its apps for iOS, Android and the desktop. The catch is the book. A maths ebook may set each equation as a picture, or come as a PDF with fixed pages that a 6-inch screen can only shrink ([fixed layout and reflowable books](/blog/fixed-layout-vs-reflowable/) explains why).

## What Amazon's guidelines say

Section 11.6 of the guidelines, “MathML Support”, is short: one sentence, two lists and a tip. The supported elements include fractions, square roots and roots with an index, subscripts and superscripts, limits above and below an operator, and tables for matrices. Five elements are unsupported: `maction`, `mglyph`, `mlongdiv`, `msgroup` and `mstack`. The last three belong to the [elementary maths](https://www.w3.org/TR/MathML3/chapter3.html#presm.elementary) part of MathML 3, which lays out long division and stacked addition the way a school exercise book does, so the gap matters most for a school arithmetic book. Amazon's test for an equation uses a web tool: open the page with MathJax, and if the MathML shows correctly there, Amazon says the engine supports it.

The same document asks publishers, in its accessibility section, to use MathML for equations and to avoid images of text. Its list of devices with “Enhanced Typesetting” runs from Kindle e-readers of the sixth generation and Fire tablets of the third to Kindle for iOS 4.9, Kindle for Android 4.18.0, and Kindle for PC and Mac 1.1. Older devices receive a KF8 version of the book, and the guidelines don't say what becomes of the MathML in it. (The [Kindle model guide](/blog/which-kindle-do-i-have/) tells you which generation you have.) On a store page, the line “Enhanced Typesetting: Enabled” shows that a book has the engine, which is the first thing to look for in a maths title ([what the label means](/blog/kindle-enhanced-typesetting/)).

These rules are written for publishers. An EPUB that you send yourself goes through Amazon's conversion on the way to the device ([sending an EPUB to a Kindle](/blog/send-epub-to-kindle/)), and the guidelines don't describe what that conversion does to MathML.

## What Kobo's specification says

Kobo's section on MathML is two sentences long. It names four platforms, iOS, Android, Desktop and eInk, and asks publishers to test their equations on the Android, iOS and desktop apps before they release a book. The same document lists a fifth platform, the Web Reader in a browser, which the MathML section doesn't mention.

One detail matters if you copy books over USB. According to the same specification, a sideloaded file that keeps the plain `.epub` extension opens in Adobe's display engine, while renaming it to `.kepub.epub` makes the Kobo use its own engine, which the specification calls the Kobo WebKit. The specification doesn't say which of the two engines its MathML statement covers, so if the formulas of a sideloaded maths book look wrong, try the other extension. [KEPUB or EPUB](/blog/kepub-or-epub-for-kobo/) has more on the two forms.

## Apple Books, for comparison

Apple's Books app draws MathML too. The change notes of its [Books Asset Guide](https://help.apple.com/itc/booksassetguide/en.lproj/static.html) record that iBooks 3.0 handled EPUB 3 with “presentational MathML”, and the current guide (version 5.3.1, February 2025) puts MathML in the accessibility section of its chapter on EPUB 3 features, as a way to show maths on the page and describe it to assistive technology. “Presentational” is the important word. EPUB 3 itself allows only Presentation MathML, the markup that describes how a formula looks; Content MathML, which describes what it means, may appear only as an annotation inside it ([EPUB 3.3, embedded MathML](https://www.w3.org/TR/epub-33/#sec-xhtml-mathml)).

## Why equations show as pictures or broken text

Pictures are the older way, and some books still use them. Amazon's own rules for images name equations among the “important” images that must reach 300 ppi. A picture of an equation doesn't change with your font size, it can't reflow onto a narrow screen, and a screen reader gets only its alternative text.

EPUB 3 was meant to replace those pictures, and its first version also gave publishers ways to fall back. The [EPUB 3.0.1 content documents](https://idpf.org/epub/301/spec/epub-contentdocs.html#sec-xhtml-mathml-alt) required a reading app with a screen to draw Presentation MathML, a rule that [EPUB Reading Systems 3.3](https://www.w3.org/TR/epub-rs-33/#sec-xhtml-mathml) keeps. Beside the MathML, they described alternatives for apps that couldn't draw it or speak it, among them:

- `alttext` on the `math` element: a short text version of the formula, for speech.
- an XHTML fragment inside the MathML (`annotation-xml`), for a longer text version.
- `altimg`: a fallback image of the formula, with `altimg-width`, `altimg-height` and `altimg-valign` to size it and line it up with the text.
- `epub:switch`: a wrapper that holds the MathML in one case and a picture or text in a default, so that an EPUB 2 reader could show something.

The switch had a weakness for readers. EPUB 3.0.1 says an app should show the first case it supports but is free to choose any of them, so a book with a switch can show you the picture even in an app that draws MathML. EPUB 3.1 removed the element in January 2017 and sent publishers to `altimg` instead ([EPUB 3.1 changes](https://idpf.org/epub/31/spec/epub-changes.html#sec-cdoc-switch)). EPUB 3.2, in May 2019, listed it as deprecated, and EPUB 3.3 still does.

One cause of broken text is an equation that was turned into text before it reached the book. Pandoc, a common converter, has a “plain” way of writing maths that uses Unicode characters where it can and falls back to the TeX source where it can't, so a reader can meet TeX commands in the middle of a line. In its [2.19 release notes](https://pandoc.org/releases.html) (August 2022), pandoc stopped writing MathML into EPUB 3 by default, saying MathML “is not widely supported by readers”. Version 3.11 made MathML the default again in August 2026. [Converting LaTeX to EPUB](/blog/convert-latex-to-epub/) covers the options.

## Checking a book you already have

An EPUB has to declare its MathML. EPUB 3.3 requires the `mathml` property on every item of the package file whose chapter contains it, so you can open the `.opf` file ([what's inside an EPUB](/blog/what-is-an-epub-file/#what-is-inside-the-zip) shows where it is) and look for `mathml` in the `properties` of its items. If a book full of equations has no such item, its maths is almost certainly pictures or text, and no e-reader setting will change that.

On a Mac or on Linux, Readwyn draws the MathML of an EPUB in its reader with the reader font: fractions, scripts, roots, sums and integrals with their limits, and matrices whose brackets grow with them. A formula wider than the page scales down to fit, and a screen reader and Listen speak each one in words built from its structure, or with the publisher's own text for it, such as `alttext`, when the book gives one. How screen readers in general handle maths is the subject of [a separate post](/blog/screen-reader-maths-in-ebooks/).
