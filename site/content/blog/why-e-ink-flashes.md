+++
title = "Why does an e-ink screen flash when you turn the page?"
description = "Why a Kindle or Kobo flashes black between pages, what ghosting is, how the flashing changed after 2011, and where the page refresh settings are."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["e-ink", "hardware", "kobo", "kindle"]
topic = "screens"
order = 2
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-11-02
review_rounds = 5
+++

The black flash is a full refresh. An e-ink screen makes its image from real pigment particles, and a fast update straight from one page to the next leaves some of them a little out of place, so a faint grey trace of the old page, called ghosting, shows through the new one. A full refresh drives every pixel through black and white and puts the particles back where they belong. Your reader does one every few pages, more often on pages with pictures, and on every page if you turn on the setting for it.

## Why the old page lingers

E Ink's engineers described the trade-off in a [US patent filed in May 2003 and granted in March 2007](https://patents.google.com/patent/US7193625B2/en). One way to change a pixel, which the patent calls a slideshow waveform, first drives it to black and only then to its new shade. That keeps the electrical charge balanced, but a change can take up to twice the time the ink needs to switch. The other way goes straight from one grey to the next with no black or white flash. The patent also says where ghosts come from. The ink has a memory, as a [bistable screen](/blog/how-e-ink-works/) must: the result of a pulse depends on the states the pixel was in before, as well as the one it's in now, and that memory can lead to ghosting.

Amazon's [user guide for the Kindle Colorsoft](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) puts it more plainly. The particles have to move physically, and the occasional flash of the whole screen is the Kindle refreshing where the ink sits, so that text and images stay sharp. Kobo says much the same in its [help page on notebooks](https://help.kobo.com/hc/en-us/articles/360062226733-Use-your-Kobo-eReader-as-a-notebook): if erased writing is still faintly visible, the “Refresh page” command flashes the screen black and white to clear it.

## From every page to every few

Early e-readers refreshed the entire screen on every turn. By 2011 the Kindle 4, like the Nook Touch and the Kobo Touch before it, redrew only the text on most turns; the Kindle flashed black once every six, and its page turns got faster and smoother for it. Not every owner liked the change, and at the start of October 2011 Amazon's firmware 4.0.1 for the Kindle 4 added a switch, on the third page of the settings menu, that brought the flash back to every page ([The eBook Reader, 2 October 2011](https://blog.the-ebook-reader.com/2011/10/02/firmware-update-for-kindle-4-adds-page-refresh-setting/)). It was only on or off. The Kobo Touch already let its owners pick how often the full refresh came.

Two years later the ink itself changed. On 4 September 2013 [E Ink announced Carta](https://www.eink.com/news/detail/E-Ink-Introduces-Carta-the-Next-Generation-of-Electronic-Ink-Display-Technology), an ink tuned for reading that could use its Regal waveforms, which the company said greatly reduce the need for full refreshes after a few page turns. Amazon chose Carta for that year's Kindle Paperwhite, the first e-reader to use it. Carta also brought more contrast, and E Ink has since put out [several numbered versions](/blog/e-ink-carta-pearl-kaleido/) of it.

## The settings on a Kindle and a Kobo

A Kindle's default is to keep full refreshes to a minimum. On the Kindle Voyage, [Amazon's guide](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_voyage/v1/en-US/html/kug.html) puts the switch at Quick Actions, All Settings, Reading Options, Page Refresh. On the Colorsoft, Amazon's first [colour Kindle](/blog/colour-e-ink-for-reading/), it sits under All Settings, Home and Library, Reading options, Page refresh. With it on, the screen refreshes on every turn. Comics have a separate Page Refresh On/Off switch in the menu you open while reading. The Colorsoft guide also warns that you'll see the flash more often on images, and on colour images in particular.

Kobo's [accessibility statement](https://help.kobo.com/hc/en-us/articles/32868920931991-Accessibility-Features-Design-Support) says its screens are designed to keep flashing down and refresh only when needed, partly to lower the risk of photosensitive reactions. Kobo's help centre has no page on the page-turn setting that I could find; owners document it. In a [MobileRead thread from May 2024](https://www.mobileread.com/forums/showthread.php?p=4421778), one owner gives the path as Settings, Reading settings, “Refresh the screen every”, and a Libra Colour owner lists the choices as 1 to 10 pages or every chapter. A [later thread, from September 2025](https://www.mobileread.com/forums/showthread.php?t=370077), began with a Libra 2 owner asking what the “Page refresh” setting was for. One reply came from a reader who sets it to every page, because text grows paler over a run of partial refreshes. Another owner had raised the interval in the configuration file so far that the menu read “None selected”, and noted that opening the cover and turning the first page gives a full refresh anyway.
