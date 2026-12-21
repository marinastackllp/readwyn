+++
title = "How to send an EPUB to a Kindle, and what to do when it fails"
description = "Upload a DRM-free EPUB at amazon.com/sendtokindle (200 MB), email it (50 MB), or share it from a Kindle app. Amazon converts it. Each error code and its fix."
date = 2026-11-03T04:32:13+05:30
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "epub", "mobi-azw3"]
topic = "using-e-readers"
order = 21
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 8
+++

Sign in at [amazon.com/sendtokindle](https://www.amazon.com/sendtokindle) (or the same address on your own Amazon site, such as amazon.co.uk/sendtokindle), upload the EPUB, and pick your Kindle. That's the quickest way, and it takes files of up to 200 MB. You can also email the EPUB to your Kindle's own @kindle.com address, or share it from a Kindle app or from the Send to Kindle app on a computer. Every route goes through Amazon's Send to Kindle service, which converts the EPUB into a Kindle format and puts it in your library, and the Kindle downloads it the next time it's online. The EPUB has to be free of DRM, and the Kindle has to be one released in 2013 or later. For an older Kindle, or for a copy over a cable, see [putting an EPUB on a Kindle from a Mac with a USB cable](/blog/put-epub-on-kindle-from-mac-usb/).

## The routes

Amazon's page for each of these routes lists EPUB among the file types it takes, as of December 2026.

| Route | What you do | Limit |
|---|---|---|
| [The web page](https://www.amazon.com/sendtokindle) | Sign in, upload, choose the devices | 200 MB per file |
| [Email](https://www.amazon.com/sendtokindle/email) | Attach the EPUB and send it to your Send to Kindle address | 25 attachments and 50 MB in one email |
| Kindle app for [iPhone and iPad](https://www.amazon.com/sendtokindle/ios) or [Android](https://www.amazon.com/sendtokindle/android) | Open the file, tap Share, choose Kindle | None given |
| [Kindle app for Mac](https://www.amazon.com/sendtokindle/mac) | Tick “Send to Kindle” in System Settings > Privacy & Security > Extensions > Sharing, then right-click the file in Finder and choose Share > Send to Kindle | None given |
| [Send to Kindle app for Mac](https://www.amazon.com/sendtokindle/mac) | Right-click the file in Finder and choose Send to Kindle, or drop it on the app | None given |
| [Send to Kindle app for Windows](https://www.amazon.com/sendtokindle/pc) | Right-click the file in Explorer and choose Send to > Kindle, or drop it on the app | None given |

The limits come from Amazon's [overview of the service](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) and its [page on the email address](https://www.amazon.com/gp/help/customer/display.html?nodeId=G7NECT4B4ZWHQ8WV). The overview also says to turn on “Add to your library” when you upload on the web, so that every Kindle and Kindle app on the account can download the book later. Amazon's [Chrome extension](https://www.amazon.com/sendtokindle/chrome) is no help here: it sends web pages, and its list of file types is HTM and HTML.

Older guides, such as [Expert Reviews' guide from 2016](https://www.expertreviews.co.uk/tablets/ereaders/1404378/how-to-read-epub-files-on-your-kindle-1), still say to convert an EPUB to MOBI first. You no longer need to: Amazon added EPUB to email in the spring of 2022 ([The eBook Reader](https://blog.the-ebook-reader.com/2022/04/29/kindle-ereaders-now-support-epubs-sent-by-email/)), and to the other routes by December 2022.

## Setting up the email route

Your Send to Kindle address is under Manage Your Content and Devices > Preferences > Personal Document Settings, in “Send to Kindle Email Settings”. Each Kindle and each Kindle app on the account has an address of its own, so an EPUB sent to your phone's address isn't delivered to your Kindle. If personal document archiving is on, which it is unless you turned it off (see the last section), the book is still in your library, and the Kindle can download it from there. On the Kindle itself, [The eBook Reader found the address](https://blog.the-ebook-reader.com/2022/04/29/kindle-ereaders-now-support-epubs-sent-by-email/) under Settings > Your Account > Send-to-Kindle Email.

Only senders on the Approved Personal Document E-mail List in the same settings can send, up to 15 of them. Add the address you'll send from with “Add a new e-mail address”, as Amazon's [page on approved addresses](https://www.amazon.com/gp/help/customer/display.html?nodeId=GX9XLEVV8G4DB28H) describes. Since April 2025 an entry has to be a complete address: Amazon stopped accepting entries such as “@example.com” that approved a whole domain, [The eBook Reader reported](https://blog.the-ebook-reader.com/2025/03/18/amazon-making-a-change-to-send-to-kindle-emails/).

Amazon's [email page](https://www.amazon.com/sendtokindle/email) says you don't need a subject line. You may get an email back that asks you to verify the request. Amazon's [page on two-factor authentication](https://www.amazon.com/gp/help/customer/display.html?nodeId=G98WYFZBRHWGZACA) for the library says you then have 48 hours to confirm, and that you can avoid the step by making your Send to Kindle address hard to guess: one that you don't use for anything else, with upper-case letters, lower-case letters and numbers, and nothing personal in it. You change the address with the Edit button beside the device in the same settings ([Amazon's steps](https://www.amazon.com/gp/help/customer/display.html?nodeId=G7V489F2ZZU9JJGE)).

The 50 MB cap is the total of one email. Amazon's [page on the email address](https://www.amazon.com/gp/help/customer/display.html?nodeId=G7NECT4B4ZWHQ8WV) says you can go over it by zipping the files, because the service opens a ZIP and converts what's inside. Its [page of error codes](https://www.amazon.com/gp/help/customer/display.html?nodeId=T48rsVm3gY7KeGkKUk) is stricter: each attachment must be under 50 MB before compression, and the files inside a ZIP count towards the 25. A ZIP saves little anyway, because an EPUB is already a ZIP archive ([EPUB 3.3](https://www.w3.org/TR/epub-33/)). Zipping four EPUBs of 1.3 to 2.9 MB from Readwyn's test books made them between 0.7% and 2% smaller. For a book or a batch near 50 MB, upload on the web page instead. Your own mail service can stop you sooner. Gmail's limit is 25 MB, and it turns a larger file into a Google Drive link, so Amazon receives a link and no book ([Google's help](https://support.google.com/mail/answer/6584)). Amazon keeps trying to deliver an emailed document for up to 60 days, so a Kindle that is offline gets it if it reconnects within that time.

## When the book doesn't arrive

If nothing turns up and no error comes back, check these in order:

1. The sender. A file from an address that isn't on the approved list isn't delivered. Amazon tells the account holder about it (error E014), but only once for each unapproved sender, so a second try from the same address fails without a word.
2. A verification email waiting in your inbox, as above.
3. The Kindle. Amazon's [page on missing content](https://www.amazon.com/gp/help/customer/display.html?nodeId=TsdpGRrbNmNohmj2Q9) says to check that Wi-Fi is on and Airplane Mode is off, then sync: Settings > Sync My Kindle (or Sync and Check for Items, depending on the software). In a Kindle app, a filter can hide the book, and the same page says to set the library to All.
4. The model. Amazon [ended support on 20 May 2026](https://blog.the-ebook-reader.com/2026/04/08/amazon-ending-support-for-all-kindles-released-before-2013/) for every Kindle e-reader released in 2012 or earlier, from the first Kindle to the first Paperwhite, and Send to Kindle went with it. Amazon's help page for those models says documents reach them only by USB, as [The eBook Reader quoted it](https://blog.the-ebook-reader.com/2026/04/13/send-to-kindle-wont-work-on-unsupported-kindles-amazon-phasing-out-older-formats/), so [the cable route](/blog/put-epub-on-kindle-from-mac-usb/) is the one left. [Which Kindle do I have?](/blog/which-kindle-do-i-have/) tells the models apart, and [why your old Kindle can't reach the store](/blog/old-kindle-end-of-support/) has the full list.

## Error codes and what to do about each

When the service refuses a file, the email from Amazon gives a code. Amazon's [troubleshooting page](https://www.amazon.com/gp/help/customer/display.html?nodeId=T48rsVm3gY7KeGkKUk) explains each one, and for an EPUB they come down to this:

| Code | What it means | What to do |
|---|---|---|
| E001, E002, E003 | The format isn't supported, or the file is corrupt or invalid | Check the extension and that the EPUB opens on your computer (below) |
| E004, E005 | The file is password-protected or encrypted | An EPUB with DRM is encrypted and can't go through (below) |
| E006 | More than 25 attachments | Split the books over several emails |
| E007 | An attachment of 50 MB or more | Use the web page, which takes 200 MB |
| E008 | More than 15 recipients | Send to fewer addresses at once |
| E009 | No attachment found | Attach the file and send again |
| E010, E011, E012 | You've sent too much. E010 is a warning, E011 a final warning while Amazon reviews your use, and E012 a suspension during which nothing is delivered | Send less often after E010; stop sending after E011 or E012 and wait for the review, since the service is for personal, non-commercial use |
| E013, E016 | Delivered, but without reflow, so the text size can't be changed and a Kindle Scribe can't take handwriting in it | Remove what the converter can't handle (below) and send again |
| E999 | An internal error or maintenance at Amazon | Wait 15 to 30 minutes and send again |

**DRM (E004 and E005).** An EPUB locked with DRM won't go through. [The eBook Reader](https://blog.the-ebook-reader.com/2022/04/29/kindle-ereaders-now-support-epubs-sent-by-email/) warned from the start that EPUBs with Adobe's DRM won't work, and Amazon's page says the service can't process any encrypted file. There's [a quick way to tell whether an EPUB has DRM](/blog/tell-if-epub-has-drm/). If what you downloaded is a small .acsm file, that's [a licence ticket for Adobe's software](/blog/what-is-an-acsm-file/), not the book. A library book usually reaches a Kindle another way: [library ebooks on a Kobo or a Kindle](/blog/library-ebooks-on-kobo-and-kindle/) covers it. Books from [DRM-free shops](/blog/where-to-buy-drm-free-ebooks/) don't have this problem.

**A MOBI or AZW3 file (E001 to E003).** Send to Kindle stopped taking .mobi, .azw and .prc files by email, in the Kindle apps and in the desktop apps by 20 December 2023, [The eBook Reader reported](https://blog.the-ebook-reader.com/2023/09/25/send-to-kindle-losing-mobi-support-probably-for-real-this-time/), and AZW3 isn't on the list either. Such a file has to become an EPUB first: [opening and converting a MOBI file on a Mac](/blog/open-mobi-file-on-mac/) and [what AZW3 and KFX files are](/blog/azw-azw3-and-kfx-files/) cover that. Readwyn, the Mac ebook app of this blog, makes an EPUB 3 from each MOBI or AZW3 file without DRM when you add it to the library, and EPUBCheck reports no errors on that EPUB. On the book's Details tab, “Files” lists that EPUB as “For reading”, with a button that shows it in Finder, ready to upload.

**An EPUB that Amazon calls invalid (E001 to E003).** [Amazon Kindle EPUB Fix](https://kindle-epub-fix.netlify.app/), a free page that repairs a file inside your browser without uploading it, calls the service “pretty strict” about the EPUB format and lists the faults it fixes: a missing or invalid language in the book's metadata, a table of contents that links to the body element of a chapter by its id (which, the page says, makes Amazon reject the EPUB), and image tags with no source. Its list was last extended in January 2023, so it describes Amazon's converter as it was then. A language can fail for a second reason. Amazon's [conversion tips](https://www.amazon.com/gp/help/customer/display.html?nodeId=TWXpUGw76dtEg2VD9P) list the languages it converts: they run from Afrikaans to Welsh, with Chinese (Simplified), Arabic, Russian and five Indic languages among them, but in December 2026 there is no Japanese, Korean, Chinese (Traditional), Polish, Greek, Hebrew or Turkish. For other faults, [EPUBCheck](/blog/check-epub-with-epubcheck/) shows whether the file itself is broken, and there's a post on [what can be repaired in a corrupt EPUB](/blog/repair-corrupt-epub/).

**A book that arrives with fixed text (E013 and E016).** Amazon names what stops the conversion from making a reflowable book: large tables, tables with drop caps or mixed text direction, audio, video and SVG images, mathematical equations, images with linear gradients (colours that blend into each other), footnotes inside footnotes, and documents of more than 8,000 pages. Remove what you can and send the book again.

**Garbled punctuation.** If apostrophes come out as “â€™”, the EPUB probably doesn't declare its character encoding. Amazon's converter then reads the text as ISO-8859-1 rather than UTF-8, according to [The eBook Reader](https://blog.the-ebook-reader.com/2022/05/06/how-to-fix-formatting-issues-on-epubs-sent-to-kindles/) and the Amazon Kindle EPUB Fix page, which adds the missing UTF-8 declaration.

## What arrives on the Kindle

The book arrives as a personal document, not a store book, and it's no longer an EPUB. The eBook Reader's 2022 test file came out as an AZW3. Amazon's pages for the email, app and desktop routes name reading progress, notes, highlights and bookmarks among the features, on a Kindle and in the Kindle apps. A sent document syncs its last page read, notes and highlights between them, and a file copied over USB doesn't ([more on syncing sideloaded books](/blog/does-kindle-sync-sideloaded-books/)). Amazon's [table of note types](https://www.amazon.com/gp/help/customer/display.html?nodeId=TNtSm13k3txFI4EvDV) gives highlights and typed notes on every Kindle e-reader, and handwritten sticky notes and Active Canvas on a Kindle Scribe, though not in EPUB comics, manga or children's books. The same table says Kindle for Web doesn't open personal documents.

A book sent before 11 November 2022 doesn't get the newer Kindle features, and the conversion tips say to send it again. For a book sent later that still lacks them, the tips suggest removing the download on the Kindle and downloading it once more.

Amazon keeps a copy of each document in your library unless you turn that off: Manage Your Content and Devices > Preferences > Personal Document Settings > Personal Document Archiving > Edit Archive Settings, then untick “Enable personal document archiving to my Kindle library” and select Update ([Amazon's steps](https://www.amazon.com/gp/help/customer/display.html?nodeId=G6N7P2TFA2YTH5YW)). A PDF follows the same routes with other rules: [sending a PDF to a Kindle](/blog/send-pdf-to-kindle/).
