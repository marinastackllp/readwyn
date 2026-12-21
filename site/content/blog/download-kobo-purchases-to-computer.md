+++
title = "How to download your Kobo purchases to a computer"
description = "Sign in at kobo.com, open My Books, click the Actions icon, then Download and Download file. A DRM-free book comes as an EPUB or PDF, a protected one usually as an ACSM file."
date = 2026-11-20
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "drm", "epub"]
topic = "moving"
order = 5
share = "mac-book-details"
share_alt = "The Details tab of Middlemarch, with the original MOBI, the converted EPUB 3, and the KEPUB on a Kobo Clara 2E"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-20T13:00:00Z"
+++

You download a Kobo book from the website, not from the e-reader. Sign in at kobo.com, click “My Account” (beside the Profile icon at the top right), then “My Books”. Click the Actions icon beside the book's title or cover, then “Download”, then “Download file”. Those are the steps on Kobo's [download help page](https://help.kobo.com/hc/en-us/articles/360019527954-Download-books-from-your-Kobo-account-to-export-to-another-device-or-app), and they work on a phone or a tablet too, where “My Account” sits behind the Menu icon at the top left. What lands in your Downloads folder depends on the book: an EPUB or a PDF if it's sold without DRM, and usually a small `.acsm` file if it isn't.

The same page says “Most books are protected by Digital Rights Management (DRM)”, so expect more ACSM files than EPUBs. It also has one regional exception: customers in Japan can't download their books as DRM files at all.

## If you get an EPUB or a PDF

If the book is DRM-free, that file is the whole book, and nothing ties it to an account. Kobo's page says a DRM-free file can go straight onto another device, with no extra software. It also warns that "not all manufacturers support the EPUB file format". For a Kindle, the post on [moving from a Kobo to a Kindle](/blog/moving-from-kobo-to-kindle/) covers that route.

The file ending isn't proof, though. Kobo's [Adobe Digital Editions page](https://help.kobo.com/hc/en-us/articles/360017814074-Add-eBooks-with-Adobe-Digital-Editions) says a protected book only "usually" downloads as an `.acsm` file, and a locked EPUB looks like any other `.epub`. An EPUB with encrypted files has to describe them in `META-INF/encryption.xml`, under the [EPUB 3.3 specification](https://www.w3.org/TR/epub-33/#sec-container-metainf-encryption.xml). The same file also names fonts that are only obfuscated, and the specification says obfuscation "is not encryption". Readwyn, the ebook library app this blog belongs to, reads that file for you: in its “Library health” panel, the check “DRM” under Files lists each EPUB whose `encryption.xml` names an encryption algorithm other than font obfuscation.

## If you get an ACSM file

An ACSM file holds no text. It's [a download ticket](/blog/what-is-an-acsm-file/) that Adobe Digital Editions (ADE) takes to the shop's server to fetch the protected book. Kobo's [file formats page](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) puts it plainly: "EPUB or PDF books with an ACSM file extension are protected by Digital Rights Management (DRM)."

To turn the ticket into a book on your computer, Kobo's [page on Adobe Digital Editions](https://help.kobo.com/hc/en-us/articles/360017814074-Add-eBooks-with-Adobe-Digital-Editions) gives these steps:

1. Install ADE, which is free, for Windows or Mac.
2. Create a ByteBooks ID on the [ByteBooks transition page](https://dtsbytebooks.com/transition-help). ADE used to take an Adobe ID. If you have one, Kobo says to use the same email address, or you may have to download your books again.
3. In ADE, choose “Help” and then “Authorize Computer”, and sign in with the ByteBooks ID and its password.
4. Open the ACSM file in ADE, which downloads the protected EPUB or PDF.

The change of ID is recent. In June 2026 [The eBook Reader](https://blog.the-ebook-reader.com/2026/06/10/changes-coming-to-adobe-digital-editions-bytebooks-account-required/) reported that Adobe had handed its ebook platform to Wipro Engineering and that ADE would start asking for a ByteBooks account. Kobo's ADE page says you can keep reading with an ADE that's already authorised until it asks you to sign in again, and that the error `E_ADEPT_RESET_PW_REQUIRED` means you still need to switch.

The book you end up with is still protected. It opens in ADE, and on a device that you authorise with the same ID: for a Kobo, connect it by USB, find it under “Devices” in ADE, choose “Authorize Device” from its gear menu, and drag the book across. It won't open in an app that doesn't support Adobe's DRM. Whether you may remove that DRM is a legal question, and [it has its own post](/blog/is-removing-drm-legal/).

You don't need any of this to read a Kobo purchase on a Kobo. The download page says books from the Kobo Store appear in the e-reader's library after a sync.

## What doesn't come down as a file

Audiobooks don't. Kobo's [audiobooks overview](https://help.kobo.com/hc/en-us/articles/360018108653-Audiobooks-overview-How-to-listen-to-audiobooks) says you listen in the Kobo app for Android or iOS, or on some Kobo e-readers over Bluetooth, and that "Audiobooks are not available on the Kobo Desktop app."

Kobo Desktop doesn't give you files either. Its [page on managing books](https://help.kobo.com/hc/en-us/articles/360041964213-Manage-books-on-the-Kobo-Desktop-app) describes a “Download” button that puts books onto a connected e-reader, and says nothing of a copy on the computer. The app has limits of its own: Kobo's [overview of it](https://help.kobo.com/hc/en-us/articles/360017707874-About-the-Kobo-Desktop-app) says it's "no longer available for users in Europe", doesn't run on Linux, and doesn't work with the Kobo Libra Colour, Clara Colour or Clara BW.

If you want to read on a computer and don't need the file, [Kobo Web Reader](https://help.kobo.com/hc/en-us/articles/4408228476567-About-Kobo-Web-Reader) works in Chrome, Edge, Firefox and Safari. A book that supports it shows a “Read Now” button in “My Books”. In Japan it's limited to fixed-layout books such as comics and manga.
