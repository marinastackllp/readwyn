+++
title = "Why a sideloaded book does not show up on your Kindle"
description = "A Kindle lists a file copied over USB only if it's in a format it reads (not EPUB), has no DRM, and sits in the documents folder. Then eject, and clear the Library's filters."
date = 2026-11-11
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "mobi-azw3", "epub"]
topic = "fixes"
order = 2
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-11T00:00:00Z"
+++

A Kindle lists a book that came over a cable only if three things are true of the file: it's in a format the Kindle reads, which rules out EPUB; it has no DRM; and it sits in the Kindle's `documents` folder. Even then the book appears only after the Kindle has been ejected from the computer. If all of that holds and the book still isn't in the Library, a filter may be hiding it. A book that was there last month and has since gone is a different case: owners have reported Kindles that deleted their sideloaded books after a long spell in airplane mode.

## Eject before you look

Amazon's [user guide for the 10th-generation Paperwhite](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_all_new_paperwhite_v2/v1/en-US/html/kug.html) says the Kindle “is not usable as a reading device while in USB drive mode”, and it leaves that mode when you eject it. Standard Ebooks ends [its cable instructions](https://standardebooks.org/help/how-to-use-our-ebooks#kindle-method-1) with the eject, and only then says that the ebook “should now be visible”. So [eject the Kindle](/blog/eject-kindle-or-kobo-from-mac/) first and check the Library second.

Where you eject depends on the model. If the computer shows your Kindle as a drive, eject it on the computer: for a Mac, the Paperwhite guide gives the Eject button beside the Kindle in a Finder window. A Kindle Scribe or a 2024 model needs a separate application on a Mac, as Amazon's current [help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says, and there's nothing to eject on the computer: a note on that page says to select the Disconnect button on the Kindle's screen, or to unplug the cable. Amazon's [guide for the Kindle Colorsoft](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html), a 2024 model, has the same sentence about USB drive mode, so these models are no exception.

## A file the Kindle reads

The Paperwhite guide says you can add “Kindle-compatible files” to the `documents` folder, and an EPUB isn't one. [The Kindle FAQ of Standard Ebooks](https://standardebooks.org/help/how-to-use-our-ebooks#kindle-epub) has the question “I heard that Kindles support epubs now. Is that true?” Its answer is no: it's “still not possible to use a USB cable to transfer an epub file” to a Kindle. The computer can't tell you this. To it, a connected Kindle is “an external storage drive or volume”, in the guide's words, and a drive doesn't judge the files put on it.

An EPUB reaches a Kindle through Send to Kindle, where [Amazon converts it on the way](/blog/send-epub-to-kindle/). Amazon's USB page names EPUB only among the file types of that wireless service. The other route is to convert the book yourself, and there's a separate post on [putting an EPUB on a Kindle from a Mac with a USB cable](/blog/put-epub-on-kindle-from-mac-usb/).

For the cable, the file to copy is an AZW3 or a MOBI. Amazon's guide gives a list where it describes downloads in the Kindle's own browser: Kindle content (.AZW, .AZW1, .AZW3, and .KFX), “unprotected Mobipocket books” (.MOBI, .PRC), and text files. There's no EPUB on it. Standard Ebooks offers AZW3 files for the purpose. [Project Gutenberg's reading help](https://www.gutenberg.org/help/reading_options.html) points to two downloads, “Kindles (kf8)” and “Older Kindles”, and says to use the Kindle format, “not EPUB”. Which of the two to take depends on the age of the Kindle, and [which format to put on a Kindle over USB](/blog/put-epub-on-kindle-from-mac-usb/#azw3-or-mobi) goes through the cases. PDF and TXT files need no conversion: Amazon's guide says a Kindle reads both “natively”.

Two more things can get in the way of a file in a good format. One is DRM. Amazon tells publishers who preview a book on their own device that a [Kindle “will only recognize transferred files”](https://kdp.amazon.com/en_US/help/topic/G200735130) if they're free of DRM, so a file that still has DRM on it won't appear, however you copy it. The other is an archive. If the download arrived as a ZIP, unpack it on the computer and copy the book file itself. Amazon's USB page says that any “renaming, compressing, or extracting of the file” needs to happen on the computer, not on the Kindle's drive.

## The documents folder

The guide names the place. The Kindle's drive contains a folder called `documents`, and files are added “to this directory”. Amazon's page for publishers makes it a condition: a transferred file has to be “added to the correct folder type”. A book left at the top of the drive, beside the folder, isn't in it.

In the USB File Manager of Amazon's Send to Kindle app for the Mac, the folder to drag into is shown as “Documents”. If the Mac doesn't show your Kindle at all, [that's a separate problem](/blog/kindle-not-showing-up-on-mac/). On Windows, Amazon's page adds a limit that a long file name inside nested folders can reach: “the entire file path shouldn't exceed 256 characters”.

## A filter, or an unfamiliar cover

By default the Library shows everything, in the cloud and on the device. Its filter menu can narrow that by read state (Read or Unread) and by content type, and the guide lists the types: Books, Comics, Samples, Periodicals, Docs, and Collections. The guide doesn't say which of those types a file from a computer gets, and it may not be Books. calibre's manual, for one, [describes an option](https://manual.calibre-ebook.com/generated/en/ebook-convert.html) under which a MOBI file “will be marked as a personal document when sent to the Kindle”. So don't rely on a type filter to find the book. While a filter is active, a toolbar names it, and the X on the filter clears it. Clear every filter before you decide the book isn't there.

Amazon has a page called [Troubleshoot Kindle Content Not Appearing in Your Library](https://www.amazon.com/gp/help/customer/display.html?nodeId=TsdpGRrbNmNohmj2Q9). It's written for store purchases, and its steps about Wi-Fi, syncing, and payment can't help with a file that never went through Amazon. Three of its steps carry over to a book that came by cable, though the page words them for the Kindle app: remove any active filters, search for the title, and sort by Recent “to bring new items to the top”. Its last step is a restart. On the Paperwhite that the guide covers, that means holding the power button for 9 seconds until the Power dialog appears, then tapping Restart.

Search for the title, not the picture. Standard Ebooks supplies a cover thumbnail to copy after the book itself, and warns that without it “your Kindle will use a default cover”. It blames a bug in the Kindle's software.

## A book that was there and has gone

Since October 2023, The eBook Reader has reported on [Kindles that delete sideloaded books](https://blog.the-ebook-reader.com/2023/10/23/kindle-ereaders-deleting-sideloaded-ebooks/). The reports usually describe the same sequence: books go on over USB, the Kindle spends a long stretch in airplane mode, and when Wi-Fi comes back on the books have vanished. Some owners found the books' folders still on the drive with the files gone. “Nobody seems to know what the exact cause is”, Nathan Groezinger wrote in [a follow-up in February 2024](https://blog.the-ebook-reader.com/2024/02/01/beware-of-airplane-mode-on-kindles-if-you-sideload-books/), adding that it “doesn't appear to be a widespread issue”. His [list of Kindle bugs](https://blog.the-ebook-reader.com/2024/12/19/kindle-bugs-list-common-software-issues-and-how-to-fix-them/) from December 2024 gives the workaround: keep the Kindle in airplane mode all the time, or keep it regularly on Wi-Fi, and avoid the long gap in between. The same list notes that the bug seems to affect only books that went on over USB, so a book that can go through Send to Kindle is out of its reach.

Keep the file on your computer whichever you choose. Amazon's guide says files transferred by cable “are not stored in the Cloud”, so there's nothing to download again.

## If the book went through Send to Kindle

A document sent through Send to Kindle goes missing for other reasons, because it travels by way of your Kindle library at Amazon. Here the store steps do apply: the Kindle needs Wi-Fi, and Amazon's troubleshooting page says to open Settings and select “Sync My Kindle” or “Sync and Check for Items”. On the Send to Kindle web page, [Amazon's overview of the service](https://www.amazon.com/gp/help/customer/display.html?nodeId=G5WYD9SAF7PGXRNA) says to turn on “Add to your library”, so that the document can be downloaded to any device linked to your account.

By email, the sender matters. Amazon's [list of Send to Kindle errors](https://www.amazon.com/gp/help/customer/display.html?nodeId=T48rsVm3gY7KeGkKUk) has a code, E014, for a document from an address that isn't on your approved list, and that document isn't delivered. The first codes of the list are for a file in a format that the service doesn't support, and for a file that is invalid or corrupted. As of November 2026, the overview's list of supported file types has no MOBI and no AZW3 on it, and Standard Ebooks warns at the top of its Kindle instructions that its AZW3 files can't go this way.
