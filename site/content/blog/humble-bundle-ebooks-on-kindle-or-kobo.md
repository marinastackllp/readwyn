+++
title = "How to read Humble Bundle ebooks on a Kindle or a Kobo"
description = "Download the DRM-free EPUB from your Humble download page. Copy it to a Kobo by USB; send it to a Kindle through Amazon's Send to Kindle, which converts it."
date = 2026-11-20
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "kobo", "drm", "epub"]
topic = "moving"
order = 7
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-20T13:00:00Z"
+++

A Humble Bundle book bundle usually gives you DRM-free files to download: EPUB, PDF, or MOBI for books, and CBZ for comics, depending on the bundle. For a Kobo, download the EPUB and copy it across with a USB cable. For a Kindle, download the EPUB and send it through Amazon's Send to Kindle, because Humble's own "send to Kindle" button is missing from most bundles now. A few bundles are different: they hold codes that you redeem in a Kobo account, and the books go to that account, not to your computer.

## Where the files are

After you pay, Humble emails a link to the bundle's download page from noreply@humblebundle.com, and its help page on [finding missing orders](https://support.humblebundle.com/hc/en-us/articles/202340394-Finding-Missing-Orders) says that usually takes under five minutes. If the email is lost, the Purchases tab of your Humble account lists every order, and a click on one opens its download page ([Humble Library Management](https://support.humblebundle.com/hc/en-us/articles/204307008-Humble-Library-Management)). The books sit in the DRM-free part of that page, towards the bottom, and Humble's [DRM-free download help](https://support.humblebundle.com/hc/en-us/articles/204277138-How-to-Download-DRM-Free-Content) notes that you may have to pick a platform before they show.

Each book has a button for each format it comes in, and the formats differ from bundle to bundle. Take the EPUB for either e-reader if there is one. Humble's [page on reading devices](https://support.humblebundle.com/hc/en-us/articles/202712300-Viewing-Your-eBook-Files-On-Your-Reading-Device) points out that a PDF can't change its font size or typeface.

## On a Kobo

Humble's help pages give no steps for a Kobo, but Kobo's do. Its page on [adding non-protected PDF and ePub files](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) goes like this:

1. Connect the Kobo to the computer and tap Connect in the "Computer detected" window on the e-reader.
2. Open the drive named KOBOeReader and drag the EPUB files into it.
3. Eject the drive and unplug the cable. The Kobo shows "Importing content".
4. Find the books under My Books on the Home screen.

A book added this way stays on that one Kobo. Kobo's page says it won't show on your other e-readers or in the Kobo apps, even after a sync. If a file doesn't appear in My Books, [why an EPUB doesn't show up on a Kobo](/blog/epub-not-showing-on-kobo/) goes through the causes in order, and [Kobo's file formats](/blog/kobo-file-formats/) covers the MOBI and CBZ files that some bundles add. A Kobo opens a DRM-free MOBI as it is, and CBZ comics too, according to Kobo's [format list](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support).

Readwyn, the Mac library app this blog belongs to, can do the copying for you: drop the files on its window, and a MOBI converts to EPUB 3 as it comes in, with the original kept beside it. “Send to device” in the “…” menu of a book then copies it to a plugged-in Kobo, as a `.kepub.epub` file unless you turn that conversion off ([sending books to a Kobo](/blog/send-books-to-kobo-from-mac/) has the details).

## On a Kindle

Humble used to email books to Kindles itself. Its older [Kindle help page](https://support.humblebundle.com/hc/en-us/articles/202712310-Loading-Your-Books-To-Your-Kindle-Or-Kindle-Reader) describes the setup: add kindle@humblebundle.com to the approved senders of your Amazon account, type your Kindle's @kindle.com address on the download page, tick the books, and press "Send Email". Even then it worked only for some files, since anything over about 13 MB couldn't go by email. Humble's reading devices page now says the option "is not available on most book bundles", and that its support staff can't switch it on.

What Humble suggests instead is Amazon's own Send to Kindle. Its page recommends downloading the files to a phone or tablet with the Kindle app and using the app's built-in "Send to Kindle", which it says works on iPhone, iPad, and Android. The same page notes that Send to Kindle has taken EPUB since 2022. Amazon converts the EPUB on the way, and the email and web routes work just as well from a Mac: [how to send an EPUB to a Kindle](/blog/send-epub-to-kindle/) gives each route with its size limit. For the email route, the sender has to be on the Approved Personal Document Email List, which Amazon keeps under Manage Your Content and Devices › Preferences › Personal Document Settings ([Amazon's help page](https://www.amazon.com/gp/help/customer/display.html?nodeId=GX9XLEVV8G4DB28H)).

A cable is the other way, and the EPUB is the wrong file for it. Standard Ebooks' [help page](https://standardebooks.org/help/how-to-use-our-ebooks) puts it plainly: "Kindle devices still do not natively support epub files", and a USB cable can't transfer one. If the bundle offers MOBI, that file opens when it's copied into the Kindle's `documents` folder; [which format to put on a Kindle over USB](/blog/put-epub-on-kindle-from-mac-usb/#azw3-or-mobi) explains why AZW3 is better still. Humble's own USB steps were written for the Kindle Fire tablets, with their "Books" folder, so don't follow them for an e-ink Kindle. On a Mac, the Kindle Scribe and the Kindles released in 2024 don't show up as a drive at all, and [Amazon's help page](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) points to its Send to Kindle app for them; for any other Kindle that doesn't show up, [why a Kindle doesn't show up on a Mac](/blog/kindle-not-showing-up-on-mac/) goes through the causes.

Comic bundles are a poor fit for older e-ink Kindles. Humble's [comics help page](https://support.humblebundle.com/hc/en-us/articles/202844690-View-Comics-On-Your-Device-Or-Computer) lists the e-ink Kindles it doesn't support for comics, from the first Kindle up to the Kindle 5 and the Kindle Paperwhite. A Kobo reads the CBZ files directly ([CBZ comics on a Kobo](/blog/put-cbz-comics-on-kobo/)).

## Bundles that come as Kobo codes

Some bundles don't contain files. The Terry Pratchett bundle, for one, gives you a code for a Kobo redemption page, and Humble's [instructions for it](https://support.humblebundle.com/hc/en-us/articles/46566028831643-Kobo-Redemption-Terry-Pratchett-bundle) set an expiry date of 17 February 2027. You sign in to a Kobo account, choose the titles, enter the code, and the books land in My Account › My Books on kobo.com.

Read the selection screen carefully. Humble's [Kobo redemption page](https://support.humblebundle.com/hc/en-us/articles/15811065155099-Kobo-Key-Redemption-Instructions-Troubleshooting) warns that the code works once, and that a title you don't tick isn't added later. If you see "Sorry, but this promotion is currently not available", it says to sign in to Kobo first and try the link again.

Once the books are in the account, a Kobo e-reader fetches them on its next sync: on the Home screen, tap the sync icon and then "Sync now", which [Kobo says](https://help.kobo.com/hc/en-us/articles/360017513334-Sync-your-Kobo-eReader-over-Wi-Fi) downloads recently bought books. A Kindle is harder. Kobo's [download help page](https://help.kobo.com/hc/en-us/articles/360019527954-Download-books-from-your-Kobo-account-to-export-to-another-device-or-app) says most of its books carry DRM. Only a book without it downloads as a plain EPUB from the Actions icon beside it in My Books ([downloading Kobo purchases](/blog/download-kobo-purchases-to-computer/) has the steps), and that EPUB can then go through Send to Kindle like any other.
