+++
title = "How to move your books from an old Kobo to a new Kobo"
description = "Sign the new Kobo in to the same Kobo account and your Kobo Store books come with it. Files you copied to the old Kobo by cable have to be copied across by hand."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "hardware", "sync"]
topic = "using-e-readers"
order = 12
share = "mac-sync"
share_alt = "The Sync screen of a Kobo Clara 2E in Readwyn, with the two directions and their changes"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

Your Kobo Store books belong to your Kobo account, not to the eReader, so the move is mostly a sign-in. Sync the old Kobo one last time, then sign the new one in to the same account, and your purchases appear in its library. Kobo's page on [exporting books](https://help.kobo.com/hc/en-us/articles/360019527954-Download-books-from-your-Kobo-account-to-export-to-another-device-or-app) says store purchases sync to Kobo eReaders and apps on their own, so there is nothing to export. What the account doesn't hold is anything you put on the old Kobo with a cable: EPUBs and PDFs from your computer, fonts, and the highlights you made in those books. Those you copy across yourself.

## Sync the old Kobo first

On the old Kobo's Home screen, tap the Sync icon at the top, then “Sync now”. Kobo's page on [syncing over Wi-Fi](https://help.kobo.com/hc/en-us/articles/360017513334-Sync-your-Kobo-eReader-over-Wi-Fi) says a sync “updates any bookmarks or annotations that you've made to your eBooks”, so this is the step that puts your latest place and notes in store books where the new Kobo can find them.

In September 2026 Kobo said it had rebuilt its bookmark and progress sync, and the fix wasn't automatic. Nathan Groezinger [wrote at The eBook Reader](https://blog.the-ebook-reader.com/2026/09/11/sync-issues-with-kobo-ereaders-and-apps-finally-fixed/) that each eReader needs Settings, Device information, Repair your Kobo account, and that you have to do it on every Kobo device or app you want to keep in step. If the old Kobo hasn't had that since, run it before the last sync.

## Sign in on the new Kobo

Setup asks for a language and a Wi-Fi network, installs any update (Kobo says that can take up to 20 minutes), and then asks you to sign in. Kobo's [setup page](https://help.kobo.com/hc/en-us/articles/360017439594-Set-up-your-Kobo-eReader-over-Wi-Fi) says that if you already have Kobo books, you'll see them being added to the eReader at this point.

If the library comes up empty, the usual cause is a different account. Kobo's page on [checking the account](https://help.kobo.com/hc/en-us/articles/360017765893-Verify-that-you-sign-in-to-the-correct-Kobo-account) has you tap More, then Settings, then Accounts, where the address under “Kobo” is the one signed in. It should match the address on your Kobo purchase receipts. A book you once archived on kobo.com won't show either: [restore it](https://help.kobo.com/hc/en-us/articles/360017765873-Move-items-out-of-your-account-archive) from the Archive tab of My Books on the website with “Restore to Library”, and it appears after the next sync.

Not every book is downloaded at once. Kobo's page on [downloading all your books](https://help.kobo.com/hc/en-us/articles/360017605034-Download-all-your-books-onto-your-Kobo-eReader) says the eReader downloads your five most recent purchased or opened books. The rest wait online: Kobo's page on [the download icon](https://help.kobo.com/hc/en-us/articles/360017513294) says they show a download icon on the cover, or the word “Download” beside the title in list view. Tap one to fetch it. To fetch them all, open My Books, tap the More icon (the three dots in the grey bar), and tap “Download all”. Do that before a trip if you'll read without Wi-Fi.

Collections you make show on both your eReader and the Kobo Books app, according to Kobo's page on [organising books](https://help.kobo.com/hc/en-us/articles/360033887953-Organize-your-eBooks-on-your-Kobo-eReader), though “there may be a delay” before a new one appears on the other.

Notebooks, on the models that take a Kobo Stylus (the Sage, Elipsa, Elipsa 2E and Libra Colour), sync with your Kobo account by default, so a new eReader on the same account can open them ([Kobo's notebook page](https://help.kobo.com/hc/en-us/articles/360062226733-Use-your-Kobo-eReader-as-a-notebook)). The same page also gives a cable route between a Sage and an Elipsa: copy the files ending in `.nebo` off the old eReader, then onto the new one.

## What you copied by cable

Kobo's page on [adding EPUB and PDF files from a computer](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) is clear about these: “Your content will only appear on the device that you used to import the content.” No sync moves them, as [does a Kobo sync sideloaded books?](/blog/does-kobo-sync-sideloaded-books/) explains. If the originals are still on your computer, copy them to the new Kobo. If the old Kobo has the only copies, connect it with a USB cable, tap Connect when it shows “Computer detected”, and copy the files from the KOBOeReader drive to a folder on the computer. Then eject it, connect the new Kobo, and copy them on. If the drive doesn't appear on a Mac, see [why a Kobo doesn't show up on a Mac](/blog/kobo-not-showing-up-on-mac/).

Two more things live only on the device:

- **Fonts.** Kobo reads your own .ttf and .otf files from a folder named `fonts` on the KOBOeReader drive ([Kobo's page](https://help.kobo.com/hc/en-us/articles/13009477876631-Load-fonts-onto-your-Kobo-eReader)). Copy the folder across, or [add them again](/blog/add-fonts-to-kobo-and-kindle/).
- **Dropbox and Google Drive.** You link these from the eReader itself, with a code that it shows, so link the new Kobo the same way. Kobo names a change of eReader as one reason to [sign the old one out of Dropbox](https://help.kobo.com/hc/en-us/articles/360033882694-Turn-off-Dropbox-sharing-on-your-eReader). Only the Forma, Sage, Elipsa, Elipsa 2E and Libra Colour have the feature ([setting up Dropbox or Google Drive on a Kobo](/blog/send-books-to-kobo-with-dropbox-or-google-drive/)).

In six countries (Australia, Canada, Ireland, Great Britain, New Zealand and Spain), Kobo sells a subscription called Kobo Stack. [Its page](https://help.kobo.com/hc/en-us/articles/38802863972503-About-Kobo-Stack-features-supported-devices-and-how-to-sign-up) lists up to 50 GB of storage for your own PDF and EPUB files, 200 MB each at most, and names three eReaders, the Libra Colour, Clara Colour and Clara BW, on software 6.0 or later. Kobo's [Kobo Cloud page](https://help.kobo.com/hc/en-us/articles/42850160943511-Kobo-Cloud-upload-eBooks-and-documents-with-Kobo-Stack) says uploaded titles are available on Kobo apps and supported Kobo devices after syncing. If both your Kobos are on that list, an upload is one way to move your own files without a cable.

## Highlights in your own books

Copying a book across doesn't copy what you marked in it. A Kobo keeps your place, highlights and notes for a sideloaded book in its own database on the eReader, and no sync carries them. Readwyn, the ebook library app for Mac and Linux that this blog belongs to, can move them for books that are also in your Readwyn library. Connect the old Kobo and apply “Device → Readwyn” on the Sync screen, which brings the progress, highlights and notes of each book on both sides into the library. Then send the books to the new Kobo with “Send to device”, eject it so it adds them, connect it again, and apply “Readwyn → Device” ([how the two directions work](/blog/sync-reading-progress-kobo-and-mac/)).

## The old Kobo afterwards

It can stay signed in and keep working beside the new one. If it's going to someone else, a factory reset deletes the books you added from your computer and any bookmarks and annotations since the last sync ([Kobo's reset page](https://help.kobo.com/hc/en-us/articles/360017605114-Reset-your-Kobo-eReader)), so copy those off first. [Before you sell a Kindle or a Kobo](/blog/before-you-sell-a-kindle-or-kobo/) has the steps and the rest of that list.
