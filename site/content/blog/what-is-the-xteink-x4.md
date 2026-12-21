+++
title = "What is the Xteink X4?"
description = "The Xteink X4 is a 4.3 inch E Ink reader, about the size of a phone's back, that sticks on with magnets and turns pages with buttons. It reads EPUB from a microSD card."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["hardware", "e-ink"]
topic = "screens"
order = 14
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

The Xteink X4 is a very small E Ink e-reader made by Xteink, a Chinese hardware company. Its screen is 4.3 inches, it has buttons instead of a touchscreen, and its back is magnetic, so it clips onto an iPhone or a recent Pixel and rides around on the back of your phone. The first version cost $69 when it went on sale at the end of 2025. It reads EPUB and plain text files, copied onto its microSD card or sent over Wi-Fi. That original is no longer sold: since mid 2026 the name has meant the X4 Classic, which replaced it, and the X4 Pro, which adds a touchscreen and a front light.

## The original X4

heise reported the device on [9 December 2025](https://heise.de/-11109221), with deliveries from 24 December. These are heise's figures, with the image formats that [Notebookcheck](https://www.notebookcheck.net/Xteink-X4-Compact-e-reader-attaches-to-iPhones-thanks-to-MagSafe-and-can-display-more-than-just-e-books.1177199.0.html) adds:

| | Xteink X4 (2025) |
|---|---|
| Screen | 4.3 inch, black and white, 800 by 480 pixels, 220 ppi |
| Size | 114 by 69 by 5.9 mm |
| Weight | 74 g |
| Controls | Buttons only, no touch, no light |
| Storage | 32 GB microSD card included |
| Battery | 650 mAh, up to 14 days at 1 to 3 hours of reading a day |
| Files | EPUB and TXT, plus JPG and BMP images |
| Charging | USB-C |

Inside is an ESP32 microcontroller rather than the processor of a phone or tablet. It runs Xteink's own software, which installs no apps. The magnets hold it to phones that have them, and for phones that don't, Xteink offers stick-on magnetic strips. Notebookcheck also noted that it can show boarding passes, membership cards and QR codes, which suits a screen that stays on your phone all day.

At 220 ppi the text is less sharp than on the 300 ppi screens of a Kindle or a Kobo Libra 2. Digital Trends, which gave it an Editors' Choice award in its [June 2026 review](https://www.digitaltrends.com/phones/xteink-x4-review/), spotted a few jagged edges on fine text and faint pixelation in stylised fonts, but found the resolution more than enough for a screen this small. Why that density matters for small type is in [how many pixels per inch an e-reader needs](/blog/e-reader-pixels-per-inch/).

## What it is like to use

The same review lists the rough edges. The stock software offers a file browser, a list of recent books and a settings page. Text comes in two sizes, small and medium, with three choices of line spacing and no control of the margins. Justified text can't be turned off, illustrations in books often don't appear, and the buttons carry no labels, so the reviewer called learning them "steep (read: maddening)". There is no front light either, so in a dark room you need a lamp or a clip-on light.

Getting books onto it takes one of two routes, both of which Digital Trends describes: copy EPUB files onto the microSD card from a computer, or type the reader's local IP address into a browser on a computer or phone and drop the files over the network. The card slot is recessed so deep that you need a fingernail or a SIM pin, and that reviewer preferred the wireless route. TechCrunch's reviewer of the later X4 Pro [found the card easier](https://techcrunch.com/2026/07/21/the-xteink-x4-pro-could-be-the-tiny-e-reader-of-your-dreams/). That article is clear about what won't work: Kindle books can't be read on Xteink devices, and library ebooks, which come as protected EPUB files, can't be added. A plain EPUB without DRM is what it wants; [where to buy DRM-free ebooks](/blog/where-to-buy-drm-free-ebooks/) lists the shops that sell them.

TechCrunch describes the X3 and X4 as having gone viral on social media, with a cult following. Owners who want more than the stock software can swap it for CrossPoint, an open-source firmware. By May 2026 Xteink had [blocked such firmware](https://liliputing.com/?p=199704) on X3 and X4 units sold through Chinese retailers such as Taobao, though it says the units sold on its own website are not affected. Digital Trends put the install at about 20 minutes, flashed from a web browser, and said it adds margin controls, more fonts, labels for the buttons on screen, and better wireless transfer, and that it plays well with calibre.

## The X4 Classic and the X4 Pro

Xteink has moved on from the first X4. In September 2026 Notebookcheck reported that the original was [discontinued shortly after the X4 Pro appeared](https://www.notebookcheck.net/1392365.html) in July, and that a replacement, the X4 Classic, was on sale at $79 with a 920 mAh battery and a weight of 68 g. Notebookcheck lists EPUB, PDF, MOBI and TXT for the Classic, and an accelerometer that turns the page when you flick the device.

The X4 Pro is the one that answers the main complaints. TechCrunch's review gives it a 4.26 inch touchscreen and a front light whose colour can be warmed (how such a light works is in [front light and warm light](/blog/front-light-and-warm-light/)), in a body 5.95 mm thick that weighs 72 g. It charges from a magnetic pogo connector rather than USB-C, and pages turn with a tap at the side of the screen or with the side buttons.

On 11 November 2026, [Xteink's own shop](https://www.xteink.com/) listed three readers, all at sale prices below their list prices:

- X4 Pro: $99 (list price $129), touchscreen and buttons, front light, 1,100 mAh, about 72 g.
- X4 Classic (also called the X4 V2): from $79 (list price $109), buttons, no light, 920 mAh, about 68 g.
- X3: $69 (list price $79), a smaller 3.7 inch screen, buttons, 650 mAh, about 58 g.

All three have a magnetic back and 16 GB of storage that a microSD card can take to 256 GB. So if someone says "Xteink X4" today, they may mean the discontinued original, the Classic that replaced it, or the Pro. None of them has the page of a 6 or 7 inch e-reader ([screen sizes compared](/blog/e-reader-screen-size/)): the whole original X4 measured 114 by 69 mm, small enough, as heise put it, to sit on the back of a current smartphone.
