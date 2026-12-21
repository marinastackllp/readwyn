+++
title = "How to move your books from an old Kindle to a new Kindle"
description = "Register the new Kindle to the same Amazon account and download your books from the cloud. Files you copied to the old Kindle by cable have to be copied again by hand."
date = 2026-11-11
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "sync", "hardware"]
topic = "using-e-readers"
order = 4
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-11T00:00:00Z"
+++

Nothing passes from one Kindle to the other. Register the new Kindle to the Amazon account that the old one is on, and the books you bought from the Kindle Store are in its library, ready to download from Amazon's cloud. Amazon's [user guide for the Kindle Colorsoft](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_colorsoft/v1/en-US/html/kug.html) has a section called "Transferring content from another Kindle", and it sorts your content by where it came from. Store purchases are in the cloud. Documents you emailed to the Kindle are there too, if Personal Document Archiving was on. Whatever was "transferred directly to your previous Kindle" over a cable "will need to be transferred manually", through a computer. Readwyn, the ebook library app for Mac and Linux that this blog belongs to, can copy the reading progress, highlights and notes of those cable-loaded books into its own library, if they are MOBI or AZW3 files and the library has the same books. It reads only a Kindle that the computer mounts as a drive. Amazon's [help page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says the Kindle Scribe and the Kindles released in 2024 need a separate application on a Mac, and that models released earlier than 2024 (the Scribe excepted) don't. Those earlier models are the ones Readwyn works with.

## Sync the old Kindle first

Your place in each book, your notes and highlights, and your collections reach Amazon when the Kindle syncs, so sync the old one while it's still in your hands. [Amazon's steps](https://www.amazon.com/gp/help/customer/display.html?nodeId=GDCAMDFMC2LZP6BR) are short: connect the Kindle to the internet, swipe down from the home screen to open the Quick Actions (or select Menu), and choose the Sync icon or "Sync and Check for Items".

Sync is on by default, [Amazon's page on the setting](https://www.amazon.com/gp/help/customer/display.html?nodeId=GGFEXXS8Z7DPJSTN) says. The Colorsoft guide calls the setting Whispersync for Books and describes it as the "automatic backup of your annotations, most recent page read, furthest page read, and collections". If you turned it off at some point, read that page before you turn it back on. It warns that notes, highlights and bookmarks made while Sync was off "may be lost when turning this setting back on".

One group of Kindles can't do this any more. [Amazon's page on the Kindles released in 2012 or earlier](https://www.amazon.com/gp/help/customer/display.html?nodeId=TRXsYxKJr4WTdsVs2P) says that after 20 May 2026 they "will no longer be able to connect to Amazon Services", which leaves one of them nothing to sync with. The books you bought stay on the account: the same page says that your Kindle library is accessible on any Kindle released after 2012. For what is only on the old Kindle, the cable is the way out (see the files you copied by cable, below).

## Register the new Kindle and download

Setup asks for a language and then offers "Set up on this Kindle" or "Set up with your phone", which registers the Kindle through the Kindle app on an iOS or Android device. A Kindle that you bought online with your own Amazon account, the guide says, "is already registered to you". Your Amazon user name in the upper left corner of the Home screen confirms it. If that corner says "My Kindle" or has a previous owner's name, as a second-hand Kindle might, open the Quick Actions menu and tap All Settings, then Your Account, then Register/Deregister Device.

After that the library lists everything on the account. By default it shows what's in the cloud and what's on the device together, and a downloaded book has a check mark: in the lower left corner of its cover in the grid view, and on the right side of the screen in the list view. To download a book, tap Your Library and tap the book. If the list shows only downloaded books, open the filter menu at the top left and deselect the Downloaded filter first. A browser gives a second route. Amazon's page on [sending books to a Kindle](https://www.amazon.com/gp/help/customer/display.html?nodeId=GGLBJ4VR79NSB26W) has you open the Content tab of Manage Your Content and Devices, select Books, choose "Deliver or Remove from Device", pick the new Kindle from the list of your devices, and confirm with "Make Changes".

The rest follows the account. Whispersync, in the guide's words, "synchronizes your last page read, notes, highlights, and bookmarks". Collections are stored in the cloud and "synced between other devices and reading apps" that are registered to the same Amazon account. Two choices may not come with them: how collections show in the library, and which ones you marked as favourites. The guide covers both in one passage and closes it with the note that "this setting is device-specific", so check both on the new Kindle.

Documents that reached the old Kindle through Send to Kindle come down from the library as bought books do, as long as archiving was on. [Does a Kindle sync sideloaded books?](/blog/does-kindle-sync-sideloaded-books/) has the setting, and what syncs for such a document.

## The files you copied by cable

Amazon's cloud never held these, so the account can't bring them back. If the originals are still on your computer, copy those to the new Kindle. If the old Kindle has the only copies, the job has two steps: connect the old Kindle and copy the files out of its documents folder to the computer, then connect the new one and copy them into its documents folder.

How a Kindle connects depends on the computer and on the Kindle. On Windows, Amazon's [help page](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) says, a Kindle appears as an external storage drive. On a Mac, only a Scribe or a 2024 model needs a separate application, whether it's the old Kindle or the new one. Amazon's own Send to Kindle app will do: connect the Kindle, open the app, and choose Tools > USB File Manager. That tool moves files by drag and drop only, and the help page adds that "USB transfers of more than 2,000 files at a time are not supported", so a very full documents folder goes across in batches. [Why your Kindle does not show up on a Mac](/blog/kindle-not-showing-up-on-mac/) has the steps. Which of your files a current Kindle opens is a matter of format, and [putting a book on a Kindle with a USB cable](/blog/put-epub-on-kindle-from-mac-usb/#azw3-or-mobi) goes through that.

Two things are easy to forget. Fonts that you installed yourself are files as well: the guide has you connect the Kindle to a computer and points to the Readme in its fonts folder, so the new Kindle [needs them copied again](/blog/add-fonts-to-kobo-and-kindle/). And what you marked in these books has no copy at Amazon. The guide offers syncing of notes, highlights, bookmarks and the last page read only for personal documents "archived in Kindle format", and a file that came over the cable isn't archived at all. Its highlights stay on the old Kindle, in a file beside the book and in the running list that the guide calls My Clippings. Copy `My Clippings.txt` from the documents folder to your computer along with the books ([where Kindle highlights are kept](/blog/export-kindle-highlights/)). If the books are also in a Readwyn library and the old Kindle mounts as a drive, connect it once more before you put it away: “Device → Readwyn” on [the Sync screen](/blog/sync-kindle-with-mac-without-calibre/) brings the reading progress, highlights and notes of its MOBI and AZW3 books into the library, for each book that is on both. They stay in the library: Readwyn writes none of them to a Kindle on firmware 5 or later, and that is every Paperwhite and every basic Kindle from 2014 on.

## The old Kindle afterwards

It can stay registered and keep working beside the new one: the guide says you can synchronise your Kindle books with the other supported devices you own. If it's going to someone else, Amazon [recommends a factory reset](https://www.amazon.com/gp/help/customer/display.html?nodeId=GP383NNSU4NSHP7C) before gifting or selling, "to remove all content and user settings from the device". The guide's note on the reset is the reason to do the cable copy first: "you must back up any personal documents that you'd like to keep". Amazon's [page on deregistering a device](https://www.amazon.com/gp/help/customer/display.html?nodeId=201357520) says to do both, deregistering first and resetting second. Deregistering costs you nothing that the account holds: it "removes content from your device but not your Amazon account". The files you copied by cable aren't on the account, so copy them off before you deregister, not only before the reset.

A Kindle released in 2012 or earlier is the exception here too. The Amazon page that recommends the reset now tells you not to deregister or reset one of them, and [its page on these Kindles](https://www.amazon.com/gp/help/customer/display.html?nodeId=TRXsYxKJr4WTdsVs2P) gives the reason: after either, you can't register the Kindle again "or use the device in any way". The books already downloaded to such a Kindle still open while it stays registered ([why an old Kindle can't reach the store](/blog/old-kindle-end-of-support/)), so leave it as it is and it stays a working reader.
