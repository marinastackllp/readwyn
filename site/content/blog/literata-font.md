+++
title = "Literata, the font Google commissioned for ebooks"
description = "Literata is the serif TypeTogether drew for Google Play Books in 2015, designed for phone and tablet screens, and free as a variable font with optical sizes since Literata 3."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["typography", "history"]
topic = "typography"
order = 8
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-02
review_rounds = 5
+++

Literata is a serif typeface that the foundry TypeTogether designed for Google Play Books. It shipped in version 3.4.5 of the Play Books app on 6 May 2015, replacing Droid Serif as the default reading font, and Google announced it twelve days later as “perfect for long reads on all devices” ([9to5Google, 18 May 2015](https://9to5google.com/2015/05/18/google-play-books-default-font-replace-droid-serif/)). In December 2018 the family went open source as a variable font, and in July 2020 it gained an optical size axis. Anyone can download it free from [Google Fonts](https://fonts.google.com/specimen/Literata).

## The brief

Google's creative brief is dated 1 March 2014, and TypeTogether published it with its sketches in a [process document](https://github.com/googlefonts/literata/blob/main/Documentation/v2/specimen_material/Process%20and%20development%20of%20Literata.pdf) that now sits in the font's repository. It asked for a face for continuous reading on high resolution phones and tablets, a look that would set Play Books apart from other ebook apps, and a family that would sit well beside Google's Roboto. The target reader was described in some detail: someone who reads on a phone in short bursts during the day and moves to a tablet for longer sessions in the evening. The same family had to hold up on everything from electronic ink to LED screens with different rendering engines.

TypeTogether's [history of the project](https://www.typetogether.com/literata-font) puts the commission in context: Apple had already added better fonts to iBooks (TypeTogether's own Athelas among them), and Amazon had commissioned a new face for its Kindles. The Kindle's font, Bookerly, has [a post of its own](/blog/bookerly-kindle-font/).

## How it was drawn for screens

The designers turned the brief into five rules in April 2014: exaggerated details such as serifs and terminals that stay recognisable at small sizes, open apertures that don't fill in when the pixels spread (the document calls this "pixel gain"), low contrast without thin strokes, wider letters with loose spacing, and a large x-height with short ascenders and descenders. Their wish list also floated Georgia as a benchmark and complained that Caecilia and Droid Serif looked too even and mechanical.

The first round of sketches had six designs of only eight letters each, laid out on a scale from old style to modern. TypeTogether dropped the two most extreme before showing Google the rest. Google's feedback pushed the design towards a hybrid: a Scotch Roman with old style features, slanted stress, and letters of varied width, which the team expected to give the page a less mechanical texture.

For the italic, TypeTogether offered three options in June 2014, and the one that went ahead was upright: italic letter shapes with no slant. The aim was to sidestep the limits of the square pixel grid, and the wish list had already asked for horizontal and vertical strokes, which the grid draws most cleanly. Looking back, TypeTogether says the darkish regular weight and the generous letter spacing both tested well on backlit screens, and that the upright italic fixed many pixelation problems.

Despite that rule of a large x-height, 9to5Google found Literata's x-height lower than that of Droid Serif, the font it replaced, and its ascenders taller. The first release had two weights, regular and bold, each with an italic, for Latin, Greek and Cyrillic.

## Literata 3 and its optical sizes

Variable fonts, an extension of OpenType that puts a whole range of styles into one file, were announced by Adobe, Apple, Google and Microsoft near the end of 2016. Dave Crossland of Google Fonts had imagined Literata growing into a much larger family, and TypeTogether [redesigned it for the new format](https://www.typetogether.com/literata-font), a project it dates to January 2020. Starting from the regular, it sketched a headline style with more contrast, slightly narrower letters and tighter spacing, then a caption style that went the other way, with sturdier, flatter serifs. It drew the four extremes of the design space first, to fix the ends of both axes, and then added three of the four corner masters, because interpolating from the extremes alone gives kinks, wrong modulation and uneven stroke thickness at the corners of the design space.

The [notes for version 3](https://github.com/googlefonts/literata/blob/main/Documentation/WhatsNew-in-v3.md) say the family grew from 8 styles to 50, spread over four optical size series. The repository's static files carry the series in their names: plain `Literata`, then `Literata7pt`, `Literata36pt` and `Literata72pt`. Google Fonts serves two variable files instead, one roman and one italic, and its [metadata for the family](https://github.com/google/fonts/blob/main/ofl/literata/METADATA.pb) gives the weight axis as 200 to 900 and the optical size axis as 7 to 72. On a web page a browser picks the optical size by itself: [MDN](https://developer.mozilla.org/en-US/docs/Web/CSS/font-optical-sizing) says optical sizing is on by default for any font with an `opsz` axis.

Version 3 made Bold and SemiBold heavier, so a design moved from version 2 comes out darker. To get the colour of version 2 back, the notes recommend weight axis positions of 450 for Medium, 505 for SemiBold and 580 for Bold.

## Versions and dates

The [releases on GitHub](https://github.com/googlefonts/literata/releases) give this timeline:

- 7 December 2018, version 2.100: the first public release, with variable fonts and TrueType files.
- 12 June 2019, versions 2.200 and 2.201.
- 29 July 2020, version 3.002: the optical size axis arrives.
- 5 to 19 May 2023, versions 3.101 to 3.103: among the fixes, kerning for fractions and interpolation. As of November 2026, 3.103 is still the latest release.

In 2021 the family won gold at the Indigo Awards and was a Modern Cyrillic winner, the repository's [README](https://github.com/googlefonts/literata) says. The [Google Fonts description](https://github.com/google/fonts/blob/main/ofl/literata/DESCRIPTION.en_us.html) adds that the family exists in two versions, one for print and one for ebooks, and that Google Fonts serves the print version. The files are under the [SIL Open Font License 1.1](https://openfontlicense.org/open-font-license-official-text/), which is why they can go into an app, an ebook or the `fonts` folder of [a Kobo or a Kindle](/blog/add-fonts-to-kobo-and-kindle/) without asking anyone's permission.

## Where you'll meet it

Readwyn sets book text in Literata, and it's one of six font tiles in the reader's Text panel, with Georgia, Palatino, Charter, Avenir and Helvetica. The text you're reading on this page is Literata too.
