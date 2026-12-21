+++
title = "Can you read Kindle books on Linux?"
description = "Yes, in a web browser with Kindle for Web. Amazon makes no Kindle app for Linux, and the browser reader keeps nothing on your disk and can't open every title."
date = 2026-11-20
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "linux", "drm"]
topic = "moving"
order = 10
share = "linux-library"
share_alt = "The library of Readwyn on Linux, with covers in a grid and the window controls at the top right"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-20T13:00:00Z"
+++

Yes, in a web browser. Amazon makes no Kindle app for Linux: its [desktop app page](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=GZSM7D8A85WKPYYD) lists Windows 11 and macOS 10.14 or later, and says that if your operating system isn't supported, you should use Kindle for Web. The same page says that the legacy Kindle app, once called Kindle for PC, isn't supported as of 30 June 2026. Kindle for Web is the reader at [read.amazon.com](https://read.amazon.com/landing), the site that used to be called Kindle Cloud Reader. Sign in with your Amazon account and your Kindle library is there, with nothing to install.

## Which browsers it needs

For a desktop, Amazon's page [What is Kindle for Web?](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=GCQEMKHLBENNKWU2) gives minimum browser versions, not operating systems: Chrome 87, Firefox 78, Safari 11 and Edge 87. So Firefox and Chrome both qualify, and both are made for Linux. Mozilla offers [Firefox for Linux](https://www.firefox.com/en-US/browsers/desktop/linux/) as 64-bit and ARM64 downloads, and Google's [install page for Chrome](https://support.google.com/chrome/answer/95346?co=GENIE.Platform%3DDesktop&hl=en) names 64-bit Ubuntu 18.04 and later, Debian 10 and later, openSUSE 15.5 and later, and Fedora Linux 39 and later.

## What you get in the browser

More than a bare page viewer. The "Aa" icon at the top of an open book holds the [reading settings](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=TT200NNkr2BE4Jnsy9): three fonts, OpenDyslexic among them, 14 sizes, four page colours and a two-column layout, and they follow you from one browser to the next. (The same reader on a Mac, next to Amazon's app, is in [reading Kindle books on a Mac](/blog/read-kindle-books-on-mac/).)

You can [highlight in colour](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=Tm1zM7rcpTQwbUJHNo), and the highlights sync to your other Kindle apps and devices; a Kindle e-reader shows them in grey. Notes, highlights and bookmarks gather in the [Notebook](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=TS3oZMNGd9T0s62hVd), which you open from the menu bar at the top of the reader. New books can be bought from inside the reader through the cart icon, and Amazon's [buying page](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=GR865XCM72BEE8Q3) says a purchase that doesn't show up in the library at once may need a refresh of the browser.

## Where it stops

Kindle for Web is online only. Amazon's page on [removing books](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=GBTSELSZ6Q9LS58Z) from it says the books don't download to the computer, so there is nothing to remove, and so no reading without a connection.

Not every title opens. The same help page that lists the browsers adds that some books can't be read in Kindle for Web, and points you to the Kindle app or a Kindle e-reader for them. On Linux, that means a Kindle, or the app on a phone or tablet.

Nor is there usually a file to keep. Until 26 February 2025, Amazon's website had a "Download & Transfer via USB" option that saved a purchased book to your computer for copying to a Kindle by cable; [Good e-Reader reported the cut-off](https://goodereader.com/blog/kindle/amazon-removing-download-and-transfer-on-the-kindle-feb-26th) at the time. The post on [why that option is gone](/blog/kindle-download-and-transfer-removed/) has the rest of the story, and [whether you own your Kindle books](/blog/do-you-own-your-kindle-books/) covers the licence terms behind it.

There is one exception. Since [20 January 2026](https://kdp.amazon.com/en_US/help/topic/GDDXGH9VR22ACM8U), if you bought a self-published book whose author made it DRM-free, you can download it as EPUB or PDF from "Manage Your Content and Devices". A borrowed copy can't be downloaded, even of a DRM-free title.

## Sending your own files from Linux

The other direction works from a browser too. Amazon's Send to Kindle desktop apps exist only for Mac and Windows, but its [Send to Kindle help page](https://www.amazon.com.au/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) also lists Send to Kindle for Web, which uploads a document of up to 200 MB from your browser, and email to your Send to Kindle address. The same page lists a Send to Kindle extension for Chrome, which sends articles and other web pages to your library. EPUB and PDF are both on its list of file types. Turn on "Add to your library" when you upload, and the document can then be downloaded to any device on your account, a Kindle e-reader included. The EPUB side of this, with the size limits of each route, is in [sending an EPUB to a Kindle](/blog/send-epub-to-kindle/).

## Books from other shops

A book that came without DRM doesn't need Amazon at all, and plenty of shops [sell them that way](/blog/where-to-buy-drm-free-ebooks/). Readwyn, our ebook library app, runs on Linux (x86_64 and arm64). It adds EPUB, MOBI, AZW3 and PDF files and converts the MOBI, AZW3 and PDF ones to EPUB 3; a file with DRM doesn't convert. [An ebook manager for Linux](/blog/ebook-manager-for-linux/) shows what it does there, with the distributions it installs on.
