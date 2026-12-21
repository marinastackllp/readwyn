+++
title = "Is colour e-ink any good for reading?"
description = "Colour e-ink helps with comics, covers, and coloured highlights, but it shows colour at half the sharpness and makes plain text a little greyer."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["e-ink", "comics", "hardware"]
topic = "screens"
order = 4
share = "mac-comic-spread"
share_alt = "A comic in the page reader of Readwyn, with a double-page spread across the window"
reviewed = 2026-11-02
review_rounds = 5
+++

Partly. Colour e-ink is good for comics, picture books, maps, covers, and highlights you can tell apart by colour, but it costs something on plain text. The colour layer in the Kobo and Kindle colour models sits over an ordinary black-and-white screen, so the page comes out a shade darker and text loses a little contrast. Colour itself is shown at half the sharpness of text, and it looks muted next to a tablet. If you mostly read novels, a black-and-white e-reader still gives you the cleaner page.

## How Kaleido makes colour

The colour readers from Kobo and Amazon use E Ink's Kaleido 3. E Ink's [launch announcement of April 2022](https://www.eink.com/news/detail/e_ink_launches_e%20ink%20kaleido_3_the_next_generation_of_print_color_epaper_technology) describes it as a colour filter array laid over its Carta black-and-white ink film. The ink underneath is the same [black-and-white particles](/blog/how-e-ink-works/) as on a monochrome reader; the filter tints what you see.

That design is why there are two resolutions. E Ink's figures for Kaleido 3 are 300 pixels per inch for black and white and 150 for colour, with 16 levels of grey and 4,096 colours. The company says it raised colour saturation by 30 per cent over Kaleido Plus, whose colour resolution was 100 ppi ([E Ink's Kaleido 3 page](https://www.eink.com/brand/detail/Kaleido3)). Halving the resolution in each direction means one colour dot covers the area of four black-and-white pixels. Black text is drawn at the full 300 ppi; a coloured illustration gets a quarter as many dots. The Carta ink under the filter has [version numbers of its own](/blog/e-ink-carta-pearl-kaleido/).

Kobo's first colour readers, the Libra Colour and the Clara Colour, both use Kaleido 3; [Display Daily reported](https://displaydaily.com/?p=380743) pre-orders opening in April 2024, with shipping from 30 April. Amazon announced its first colour model, the [Kindle Colorsoft Signature Edition](https://www.aboutamazon.com/news/devices/kindle-color-specs-price-announce), on 16 October 2024 ([MacRumors](https://www.macrumors.com/2024/10/16/amazon-kindle-color-display/)). Amazon's page talks of an oxide backplane and a light guide with micro-deflectors but names no panel. [Engadget's review](https://www.engadget.com/mobile/tablets/kindle-colorsoft-review-the-missing-link-in-amazons-ereader-lineup-131529685.html) says the screen is based on Kaleido 3 with Amazon's own changes to the stack, and lists the same 300 and 150 ppi figures.

## What the colour layer does to text

The filter is always there, even on a page with no colour on it. When Kobo launched its colour models, it told [Good e-Reader](https://goodereader.com/blog/electronic-readers/everything-you-need-to-know-about-the-new-kobo-e-readers) that Kaleido 3 makes the grey background darker, and suggested keeping the front light at about 10 per cent.

Engadget's reviewer, after reading black-and-white text on the Colorsoft beside an older Paperwhite, put a slight loss of sharpness and contrast among the cons and gave the Paperwhite a small lead. On a long novel, though, it's a cost with nothing on the other side of the scale, because the book has no colour to show.

## Where colour earns its place

Covers are the first thing you notice: the library and the store show in colour instead of grey. Highlights are the second. The Colorsoft lets you highlight in yellow, orange, blue, or pink and search your highlights by colour, according to [Amazon's announcement](https://www.aboutamazon.com/news/devices/kindle-color-specs-price-announce). On the Kobo Libra Colour that Readwyn's Kobo research used, the four colours are yellow, pink, blue, and green, stored in the device's database as the numbers 0 to 3. Readwyn keeps that colour when it syncs highlights in either direction (more in [what Kobo highlight colours mean](/blog/kobo-highlight-colours/)).

Then there are books that were printed in colour: comics, graphic novels, children's books, cookbooks, charts, and maps. Engadget's verdict was that the Colorsoft suits readers who mostly read comics and graphic novels, and that for standard reading the Paperwhite is the better buy. On a 6 or 7 inch screen a full comic page is also small, and a [double-page spread](/blog/double-page-spreads-in-comics/) is smaller still.

Don't expect a tablet's colours. A long [review of the Libra Colour](https://myereader.substack.com/p/kobo-libra-colour-review-e-ink-colour) on the My eReader blog calls them muted and less saturated than on an LCD tablet. The Colorsoft also has two colour styles, Standard and Vivid; [Amazon's user guide](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) says Vivid makes colours punchier and can lose detail in places. In an informal poll for Engadget's original review, everyone at the site preferred the Kobo's screen, and the reviewer thought its slightly warmer tone made the colours look a little more saturated. On a replacement Colorsoft that Amazon sent at the end of 2024, she found the difference in warmth much smaller.

## Gallery 3, the slower alternative

E Ink makes a second kind of colour screen that puts colour into the ink itself. [Gallery 3](https://www.eink.com/news/detail/E%20Ink_Launches_E%20Ink_Gallery_3_Color_ePaper_for_Sustainable_Digital_Reading), announced on 25 April 2022, uses four particles (cyan, magenta, yellow, and white) and can show colour at every pixel, at 300 ppi. There's [no filter over the page](https://www.eink.com/tech/detail/How_it_works): E Ink puts all the coloured particles in every pixel.

The price is speed. E Ink's own figures for Gallery 3 are 350 ms for a black-and-white page update, 500 ms in its fast colour mode, 750 to 1,000 ms in standard colour, and 1,500 ms for its best colour. It also works only between 0 and 50 °C. One device built on it is the reMarkable Paper Pro, a tablet for writing notes; in September 2024 [E Ink described](https://blog.eink.com/new-remarkable-paper-pro) its 11.8 inch Gallery 3 screen as 2160 by 1620 pixels, which works out at 229 ppi rather than 300.

## What colour costs

On Kobo's US store in November 2026, the [Clara Colour](https://ereader.kobo.com/en-us/products/kobo-clara-colour) is $179.99 and the [Clara BW](https://ereader.kobo.com/en-us/products/kobo-clara-bw), with a black-and-white Carta 1300 screen, is $159.99. The gap was also $20 at launch, when Display Daily listed the two at $149.99 and $129.99. The Kindle Colorsoft Signature Edition went on pre-order at $279.99 in October 2024.
