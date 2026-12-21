+++
title = "How many pixels per inch does an e-reader need?"
description = "Is 300 ppi enough on an e-reader? What 167, 212 and 300 ppi change for small type and for Chinese and Japanese text, with the specs of current models."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["hardware", "typography"]
topic = "screens"
order = 7
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-02
review_rounds = 5
+++

In September 2022 Amazon took its cheapest Kindle from 167 to 300 pixels per inch, [the same density as the Paperwhite](https://www.engadget.com/amazon-kindle-2022-upgrade-300-ppi-display-usb-c-16-gb-storage-130030447.html). That jump matters because at 300 ppi, held a foot from your eyes, a screen sits at about the limit of 20/20 vision, so you won't pick out single pixels in the letters. Below that density, each pixel is bigger than normal sight can resolve at that distance: about 1.35 times too big at 212 ppi, and 1.7 times at 167 ppi.

The arithmetic behind "enough" comes from an argument about a phone. When Apple launched the iPhone 4 in June 2010, it said the screen's [326 pixels per inch](https://www.apple.com/newsroom/2010/06/07Apple-Presents-iPhone-4/) were too dense for the eye to tell apart at a normal distance. Raymond Soneira of DisplayMate disagreed and put the limit [near 477](https://www.engadget.com/2010/06/10/iphone-4s-retina-display-claim-put-under-the-math-microscope). The astronomer Phil Plait then [worked it through](https://www.discovermagazine.com/the-sciences/resolving-the-iphone-resolution): 20/20 vision resolves about 1 arcminute, which at 12 inches comes to roughly 286 ppi, and perfect eyes resolve about 0.6 arcminutes, or roughly 477 ppi. Apple and Soneira were both right, for different eyes. A 300 ppi e-reader at that distance is a little past the 20/20 threshold; bring it closer, or have better than average sight, and the pixels come back within reach.

In practice, density decides how many pixels draw each character. Type at 10 point has an em of 3.5 mm. That's about 23 pixels tall at 167 ppi, 29 at 212 ppi (the density of the [first Kindle Paperwhite in 2012](https://press.aboutamazon.com/2012/9/introducing-the-new-kindle-paperwhite-the-most-advanced-e-reader-ever-constructed)), and 42 at 300 ppi, which is also the density Amazon's print service asks of the images on a paperback cover ([a minimum of 300 DPI](https://kdp.amazon.com/en_US/help/topic/G201953020)). In Latin text, fewer pixels mainly blunt the curves and serifs. Chinese and Japanese suffer more, because each character fills the whole em square with strokes: 鬱, which Unihan glosses as dense, thick or moody, has [29 strokes in Unicode's Unihan database](https://www.unicode.org/cgi-bin/GetUnihanData.pl?codepoint=9B31). Squeeze 29 strokes into a square 23 pixels across and the parallel strokes in its busiest parts end up barely a pixel apart, so some of them run together. At 42 pixels there's nearly twice the room. For more on how e-readers set those scripts, see [vertical text in ebooks](/blog/vertical-text-in-ebooks/).

On 1 November 2026 Kobo's US site listed the 6-inch [Clara BW at 1448 by 1072 pixels](https://ereader.kobo.com/en-us/products/kobo-clara-bw), which works out to 300 ppi, and the 10.3-inch [Elipsa 2E at only 227 ppi](https://ereader.kobo.com/en-us/products/kobo-elipsa-2e). Colour screens carry two figures: the [Libra Colour](https://ereader.kobo.com/en-us/products/kobo-libra-colour), with an E Ink Kaleido 3 panel, is 300 ppi for black-and-white content and 150 ppi for colour, so a colour picture on it is drawn at half the density of the text around it (the colour filter that halves it is described in [Carta, Pearl and Kaleido](/blog/e-ink-carta-pearl-kaleido/)).
