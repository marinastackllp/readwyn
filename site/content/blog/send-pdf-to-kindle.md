+++
title = "How to send a PDF to a Kindle, and how to make its text bigger"
description = "Upload a PDF at amazon.com/sendtokindle (200 MB), email it (50 MB) or copy it by USB. Then reflow it with “Convert”, or crop and turn it: how big the text gets on each Kindle."
date = 2026-11-11
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "pdf", "conversion"]
topic = "fixes"
order = 3
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 8
go_live_at = "2026-11-11T00:00:00Z"
+++

Upload the PDF at [amazon.com/sendtokindle](https://www.amazon.com/sendtokindle) (amazon.co.uk/sendtokindle in the UK, up to 200 MB), email it to your Kindle's own Send to Kindle address (up to 50 MB), share it from a Kindle app, or copy it into the Kindle's `documents` folder with a USB cable. Sent as it is, the PDF keeps its pages, and the Kindle shrinks each page to fit the screen. On a 6-inch Kindle, 10-point type on an A4 page comes out at about the size of 4-point print, and there's no font size to turn up. To read it at a size you choose, have Amazon convert it (put “Convert” in the subject line of the email) or turn it into an EPUB yourself. If the layout has to stay, crop the margins before you send it and read it with the Kindle on its side: together, those nearly double the size of the text.

## Ways to send it

| Route | What you do | Limit |
|---|---|---|
| [The web page](https://www.amazon.com/sendtokindle) | Sign in, upload, choose the devices | [200 MB a file](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) |
| [Email](https://www.amazon.com/sendtokindle/email) | Attach the PDF and send it to the Kindle's address from an approved address | [50 MB and 25 attachments in one email](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=G7NECT4B4ZWHQ8WV) |
| Kindle app for [iPhone and iPad](https://www.amazon.com/sendtokindle/ios) or [Android](https://www.amazon.com/sendtokindle/android) | Open the PDF, tap Share, choose Kindle | None given |
| [Mac](https://www.amazon.com/sendtokindle/mac) or [Windows](https://www.amazon.com/sendtokindle/pc) app | Right-click the PDF in Finder and choose Send to Kindle (Share > Send to Kindle with the Kindle app for Mac), or Send to > Kindle in Explorer | None given |
| USB cable | Copy the PDF into the `documents` folder | The free space on the Kindle |

The email address is under Manage Your Content & Devices > Preferences > Personal Document Settings, where each Kindle and each Kindle app has its own. The same settings hold the Approved Personal Document E-mail List: only those addresses, up to 15, can send. On the web page, turn on “Add to your library”, so that every device on the account can download the PDF.

On a Mac, a Kindle Scribe or a Kindle from 2024 on needs Amazon's Send to Kindle app for the cable (Tools > USB File Manager, [Amazon's page on USB transfers](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu)). On Windows, every Kindle shows up in File Explorer. [Why your Kindle does not show up on a Mac](/blog/kindle-not-showing-up-on-mac/) covers older models and the cases where nothing shows up.

A sent PDF goes into your library, unless personal document archiving is off, so every Kindle and Kindle app on the account can download it. Your place and notes are another matter. Amazon's [Kindle user guide](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) promises that sync only for documents “archived in Kindle format” and counts PDF among the formats a Kindle reads “natively”, so a PDF sent with “Convert” has the promise and one kept as a PDF doesn't: check on a second device before you rely on it. A copied PDF never syncs ([more on sideloaded books and sync](/blog/does-kindle-sync-sideloaded-books/)). Since software 5.19.3 ([its notes, quoted by The eBook Reader](https://blog.the-ebook-reader.com/2026/03/27/kindle-software-update-5-19-3-released-with-improved-pdf-support/)), a copied PDF takes highlights and notes on that one Kindle, except on the 2021 Paperwhite and the 2022 Kindle, which are still on 5.19.2 ([Amazon's list](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=GKMQC26VQQMM8XSW)). A PDF copied before the update may not open until you copy it again.

## What “Convert” does

Put the word “Convert” in the subject line of the email, and Amazon converts the PDF into a Kindle document whose text reflows: you get the font, size and spacing settings of a book instead of a shrunken page. Without the word, the PDF is delivered as it is, as [The eBook Reader's guide to the feature](https://blog.the-ebook-reader.com/2017/03/23/heres-how-to-use-amazons-kindle-pdf-reflow-feature/) explains. Amazon's [email page](https://www.amazon.com/sendtokindle/email) no longer mentions the word, but it still worked for Saikat Basu at [MakeUseOf in May 2026](https://www.makeuseof.com/kindle-hidden-email-address-delivers-any-document/). No current Amazon page offers the conversion on the other routes.

Whether the result is readable depends on the PDF:

- **It needs a text layer.** The conversion works on the text, so a scan, which is a picture of each page, doesn't reflow. To check, open the PDF in Preview and drag across a sentence: if the words highlight, there's text.
- **One column of prose converts best.** Basu had “mixed results”: PDFs in several columns sometimes came out scrambled, and heavy charts and tables lost their formatting. To keep the original pages beside the reflowed text, send it twice, with and without “Convert” ([Techlicious](https://www.techlicious.com/tip/turn-pdfs-into-epub-ebooks-for-your-kindle/)).
- **Some content stops the reflow.** Amazon's [page of Send to Kindle errors](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=T48rsVm3gY7KeGkKUk) names large tables, tables with drop caps or mixed text direction, audio, video and SVG images, mathematical equations, images with linear gradients (colours that blend into each other), footnotes inside footnotes, and documents of more than 8,000 pages. Such a document comes with error E013 or E016: delivered, but with a text size that can't be changed and, on a Scribe, no handwriting.
- **The language must be on Amazon's list.** The [conversion tips](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=TWXpUGw76dtEg2VD9P) list the languages that convert. English, most Western European languages, Russian, Arabic, Chinese (Simplified) and five Indic languages are on it. Japanese, Korean, Chinese (Traditional), Greek, Hebrew, Polish and Turkish are not.

To control the result yourself, convert the PDF to an EPUB and send that. [Turning a PDF into a reflowable EPUB](/blog/convert-pdf-to-epub-without-calibre/) covers the tools and the PDFs that fail, and [sending an EPUB to a Kindle](/blog/send-epub-to-kindle/) covers the delivery. Readwyn, the ebook app for Mac and Linux that this blog belongs to, is one of those tools: it converts a PDF to EPUB 3 when you add it to the library.

## How small the text gets

A Kindle fits the whole page into the screen, margins included. The table gives the size of 10-point type on an A4 page when the page fills the screen upright, or its width sideways. “Cropped” takes 25 mm off each side. Sizes and pixels come from [Wikipedia's table of Kindle models](https://en.wikipedia.org/wiki/Amazon_Kindle), all at 300 pixels an inch.

| Kindle | Upright | Upright, cropped | Sideways | Sideways, cropped |
|---|---|---|---|---|
| 6-inch Kindle (2022 to 2026) | 4.1 pt | 5.0 pt | 5.8 pt | 7.7 pt |
| 6.8-inch Paperwhite (2021) | 4.7 pt | 5.6 pt | 6.6 pt | 8.7 pt |
| 7-inch Paperwhite or Colorsoft (2024 to 2026) | 4.8 pt | 5.8 pt | 6.8 pt | 8.9 to 9.0 pt |
| 10.2-inch Scribe (2022, 2024) | 7.1 pt | 8.5 pt | 10.0 pt | 13.1 pt |

A US Letter page gives nearly the same numbers.

## Reading a PDF that stays a PDF

Crop the margins before you send the file. On a Mac, Preview does it: Apple's [steps for cropping a PDF](https://support.apple.com/en-gb/guide/preview/prvw11567/mac) are to show the Markup toolbar, click Rectangular Selection, select the part of the page to keep, and click Crop. Edit > Undo Crop takes it back. Apple's guide doesn't say how to give every page the same crop, so for a long document use a tool that does.

[k2pdfopt](https://www.willus.com/k2pdfopt/) is free, open source, and runs on Windows, Linux and the Mac. Its [options](https://www.willus.com/k2pdfopt/help/options.shtml) include `-mode tm`, which trims the margins of every page and sizes each page to what's left, and `-mode fw`, which fits the text to the width of the reader's screen and lays the output out sideways. Its default output re-flows the text, scans included, for the 560 × 735 screen of the Kindle 2, so for a current 6-inch Kindle add `-w 1072 -h 1448 -dpi 300`. The output is still a PDF, so send it without “Convert”.

On the Kindle, turn the screen sideways (the 2021 Paperwhite turns one way only), double-tap a block of text to zoom into it, or pinch and drag. Contrast, in the text adjustment window, darkens faint text and images with it. A tap on a link in a PDF rarely works, so go to a page by its number or the table of contents ([The eBook Reader's PDF review of the 2021 Paperwhite](https://blog.the-ebook-reader.com/2021/11/11/kindle-paperwhite-5-pdf-review-video/)).

## On a Kindle Scribe

On the 11-inch screen of the Scribes of 2025 and 2026 ([TechCrunch](https://techcrunch.com/2025/12/04/amazon-unveils-new-kindle-scribe-and-kindle-scribe-colorsoft)), each Scribe figure of the table is about 8% larger.

Through Send to Kindle, the Scribe writes on the page of a PDF sent after 11 November 2022, and a converted PDF gets handwritten sticky notes and Active Canvas instead ([Amazon's table of note types](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=TNtSm13k3txFI4EvDV)). The 5.19.3 release notes say a copied PDF takes handwriting too (Amazon's table still says it doesn't), and such notes stay on that Scribe. To keep them elsewhere, send the PDF and [export the notes](/blog/export-kindle-scribe-notes/).

A Scribe from 2025 on can also import a PDF under 200 MB from Google Drive or Microsoft OneDrive, and send an annotated copy back ([Amazon's import page](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=TjrMJmg3DZpAQLwVuN), [cloud drive FAQ](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=TIh9JOMGAKr7bY4zqu)).

## When the PDF doesn't arrive

Check these in order. Amazon's [page of Send to Kindle errors](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=T48rsVm3gY7KeGkKUk) explains each code, and [the post on sending an EPUB](/blog/send-epub-to-kindle/) has all of them in one table.

1. **The sender.** A PDF from an address that isn't on the approved list isn't delivered. Amazon tells the account holder (error E014), but only once for each sender, so a second try from that address fails without a word.
2. **A verification email.** Amazon can ask you by email to confirm the request, and you have 48 hours to do it. Its [page on two-factor authentication](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=G98WYFZBRHWGZACA) says a Send to Kindle address that is hard to guess avoids the step.
3. **The size.** Over 50 MB, an email fails with E007. Your mail service can stop you sooner: Gmail's limit is 25 MB, and it turns a larger file into a Google Drive link ([Google's help](https://support.google.com/mail/answer/6584)), so Amazon gets a link and no PDF. Upload on the web page instead (200 MB), and use the cable above that. Preview can also make a PDF smaller: File > Export, then Reduce File Size in the Quartz Filter menu, at some cost in quality ([Apple's steps](https://support.apple.com/en-gb/guide/preview/prvw1509/mac)).
4. **A password.** A PDF with a password or other security settings fails with E005. Amazon's cure: open it in a PDF reader, choose File > Save As, and untick the security settings.
5. **The Kindle.** Amazon's [page on missing content](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=TsdpGRrbNmNohmj2Q9) says to check that Wi-Fi is on and Airplane Mode is off, then sync: Settings > Sync My Kindle (or Sync and Check for Items). Amazon keeps trying to deliver an emailed PDF for up to 60 days ([the email page](https://www.amazon.co.uk/gp/help/customer/display.html?nodeId=G7NECT4B4ZWHQ8WV)). In a Kindle app, set the library to All, since a filter can hide the document.
6. **An old Kindle.** Since 20 May 2026, a Kindle released before 2013 takes documents over USB only ([The eBook Reader](https://blog.the-ebook-reader.com/2026/04/08/amazon-ending-support-for-all-kindles-released-before-2013/)). [Why your old Kindle can't reach the store](/blog/old-kindle-end-of-support/) lists the models.
7. **A copied PDF.** If a PDF that you copied doesn't show up in the library, see [why a sideloaded book does not show up](/blog/sideloaded-book-not-showing-on-kindle/).
