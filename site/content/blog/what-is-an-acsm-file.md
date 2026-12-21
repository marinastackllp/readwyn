+++
title = "What is an ACSM file, and why won't it open as a book?"
description = "An ACSM file is an Adobe download ticket for an ebook: what is inside it, why an old one stops working, and how Adobe Digital Editions turns it into a book."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["drm", "epub", "libraries"]
topic = "ownership"
order = 3
share = "mac-reader-apps"
share_alt = "Settings › Other devices › Reader apps in Readwyn, with the OPDS address and three reader apps"
reviewed = 2026-11-02
review_rounds = 5
+++

An ACSM file is a download ticket for an ebook, and none of the book's text is in it. The letters stand for Adobe Content Server Message ([FileInfo](https://www.fileinfo.com/extension/acsm)), and the file is a short piece of XML that tells Adobe Digital Editions (ADE) where to fetch your ebook. That's why Apple Books or a PDF viewer finds nothing to show when you open it. Some e-readers can use the file themselves: [PocketBook's manual](https://support.pocketbook-int.com/fw/970/u/6.8.2909/manual/ww/User_Manual_InkPad_Lite_EN.pdf) says you copy it to the reader, open it, sign in with your Adobe account, and the reader downloads the book.

Open one in a text editor and you can read all of it. Datalogics prints a sample in its [knowledge base article on expired links](https://kb.datalogics.com/article/e_adept_request_expired-ebook-download-error-from-ade-or-other-e-readers-73.html): 28 lines of XML, wrapped in a `fulfillmentToken` element. It gives the address of the shop's fulfilment server, an order number and an expiry time, then the title, author and publisher in Dublin Core fields. A format line follows (`application/epub+zip` in the sample), then a list of permissions (display, excerpt, print, play) and an `hmac` check value on the last line before the closing tag. That format line tells you whether you bought an EPUB or a PDF before anything has downloaded.

ADE takes the order to that server and gets back the actual book, a rights-protected EPUB or PDF that belongs to the ID you authorised ADE with. [Kobo's help page](https://help.kobo.com/hc/en-us/articles/360017814074) sets out the steps for its readers: in ADE choose Help, then "Authorize Computer"; connect the Kobo by USB, find it under Devices and choose "Authorize Device" from the gear menu beside it; then drag the book across. Adobe's [Digital Editions FAQ](https://www.adobe.com/solutions/ebook/digital-editions/faq.html) says one ID can activate up to six computers and devices. You can also authorise a computer anonymously, but then every book you get afterwards belongs to that computer alone. Libraries and shops that use [Readium LCP](/blog/what-is-readium-lcp/) instead send a different small file, an `.lcpl` licence, and ADE plays no part in opening it.

The expiry time is why an ACSM file that worked last month can fail today. Each shop sets its own link expiry on the server, 60 minutes by default when it is first set up as a distributor; the shop in the Datalogics sample had chosen 20 days. After that the server refuses the order and ADE shows `E_ADEPT_REQUEST_EXPIRED`. Your purchase is still there; only the ticket has run out. Download a fresh ACSM from your account on the shop or library site. For the same reason, an old ACSM file kept as a backup won't get you the book back.

In Google Play Books you [export a book](https://support.google.com/googleplay/answer/179863?hl=en) with Download EPUB or Download PDF, and what arrives may be an ACSM file instead (the help page spells it "ASCM"). Some publishers block the export entirely, and rented books can't be exported.

You may never see an ACSM file at all. [Kobo says](https://help.kobo.com/hc/en-us/articles/360017814074) most books from its own store don't need ADE, and that many newer Kobo readers borrow library books directly. A shop that sells [DRM-free ebooks](/blog/where-to-buy-drm-free-ebooks/) sends a plain EPUB.

Adobe no longer develops the system itself: its [Content Server page](https://www.adobe.com/solutions/ebook/content-server.html) says that in July 2025 support and development of Content Server, the Reader Mobile SDK and ADE moved to Wipro Engineering (formerly HARMAN Digital Transformation Solutions). From [1 June 2026](https://support.google.com/googleplay/answer/179863?hl=en), ADE signs in with a ByteBooks ID and no longer accepts an Adobe ID. Google and Kobo both tell you to create the ByteBooks ID with the same email address as your Adobe ID so that your existing books stay linked. Kobo warns that a different address may mean downloading them again from the shop or library, and that the error `E_ADEPT_RESET_PW_REQUIRED` means you haven't switched yet. A computer or Kobo that ADE already authorised keeps working until ADE asks you to sign in again.

The current build is ADE 4.5.12, which [Adobe's download page](https://www.adobe.com/solutions/ebook/digital-editions/download.html) offered for Windows and Mac as of November 2026, with links to apps for iOS and Android and no Linux version.
