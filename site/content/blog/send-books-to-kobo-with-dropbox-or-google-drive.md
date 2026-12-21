+++
title = "How to send books to a Kobo with Dropbox or Google Drive"
description = "Link the account from the Kobo with a code, put DRM-free files in the Rakuten Kobo folder, and sync. Only the Forma, Sage, Elipsa, Elipsa 2E and Libra Colour can do it."
date = 2026-11-13
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kobo", "hardware", "epub"]
topic = "using-e-readers"
order = 8
share = "mac-book-details"
share_alt = "The Details tab of Middlemarch, with the original MOBI, the converted EPUB 3, and the KEPUB on a Kobo Clara 2E"
reviewed = 2026-11-11
review_rounds = 5
go_live_at = "2026-11-13T13:00:00Z"
+++

You link the cloud account from the Kobo itself: the Kobo shows a code, you type that code into a page on kobo.com from a computer or a phone, and a folder called “Rakuten Kobo” appears in the account. Any DRM-free EPUB or PDF that you put in that folder shows up on the Kobo after a sync over Wi-Fi. Five models can do this, according to Kobo's help pages for [Dropbox](https://help.kobo.com/hc/en-us/articles/360033830114-Add-books-to-your-eReader-using-Dropbox) and [Google Drive](https://help.kobo.com/hc/en-us/articles/15335985512983-Add-books-to-your-eReader-using-Google-Drive): the Kobo Forma, Sage, Elipsa, Elipsa 2E and Libra Colour. A Clara or a Libra 2 isn't on either list.

## What the Kobo needs

Each service has a minimum software version. Dropbox needs 4.18 or later and Google Drive needs 4.37 or later. The Kobo shows its version beside “Software version” under More › Settings › Device information ([Kobo's page](https://help.kobo.com/hc/en-us/articles/360024773213-Find-your-eReader-s-software-version)), and [which Kobo do I have](/blog/which-kobo-do-i-have/) covers the model number if you aren't sure which one you have.

The Kobo has to be on Wi-Fi for the linking and for every transfer. A free Dropbox account links to three devices, and Kobo's page says the Kobo account doesn't count towards that limit.

## Dropbox

1. On the Kobo, tap More › Settings › Accounts, and under Dropbox tap “Get Started”. The Kobo shows a code.
2. On a computer or a phone, go to `kobo.com/dropbox`, type the code, click “Link with Dropbox”, sign in, and click “Allow”.
3. In the Dropbox app or on the website, put your files in Apps › Rakuten Kobo.
4. On the Kobo, tap Sync on the Home screen, then “Sync now”.

The files are listed under More › My Dropbox. Tap “Refresh” if a new one isn't there yet, and tap a file to download it and open it.

## Google Drive

1. On the Kobo, tap More on the Home screen, then “My Google Drive”, then “Get Started”. Note the code.
2. On a computer or a phone, go to `kobo.com/googledrive`, type the code and click “Continue”. Click “Continue” again on the screen that asks you to approve the data sharing, sign in to Google, click “Allow”, and then “Go to Google Drive”.
3. Upload your files to the “Rakuten Kobo” folder, which appears in your Drive on its own once the accounts are linked. A file elsewhere in the Drive doesn't reach the Kobo.
4. Sync the Kobo from the Sync icon on the Home screen.

More › My Google Drive lists the folder. Tapping a file copies it to My Books, and the Menu icon there has “Refresh” and “Download all”, so a whole folder can come across in one go.

## What can go through the folder

Both pages name DRM-free EPUB and PDF files and point to Kobo's [list of supported formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) for the rest: MOBI, CBZ and CBR comics, plain text, HTML, RTF, and images. A file with DRM can't take this route: for those, Kobo sends you to Adobe Digital Editions instead. A book bought in the Kobo Store needs neither, only a sync.

If a file sits in the folder and never appears on the Kobo, look at its name first. Both pages ask you to avoid these characters in file names: `|`, `"`, `:`, `?`, `<` and `>`. Then check that the file is in the “Rakuten Kobo” folder and not one level above it, and that the Kobo was on Wi-Fi when it synced. For a book that is on the Kobo but still missing from My Books, [an EPUB that doesn't show up on your Kobo](/blog/epub-not-showing-on-kobo/) goes through the other checks: the filters of My Books, DRM, and the device you look on.

## Unlinking

For Dropbox, [Kobo's sign-out page](https://help.kobo.com/hc/en-us/articles/360033882694-Turn-off-Dropbox-sharing-on-your-eReader) lists two separate steps. On the Kobo, go back to More › Settings › Accounts, where you linked it, and tap “Sign out” under Dropbox, then “Sign out” again to confirm. In Dropbox, go to `dropbox.com/account/connected_apps`, choose Rakuten Kobo and click “Disconnect”. Kobo suggests the second step when you change e-readers or lose one. For Google Drive, the unlink happens in Google's [Drive settings](https://drive.google.com/drive/settings): under “Manage Apps”, find Kobo, open “Options”, and click “Disconnect from Drive”.

Either way, the books already on the Kobo stay there. Unlinking stops only new downloads.

## The other Kobos

Every other Kobo, a Clara or a Libra 2 among them, takes your own files over a USB cable: connect it, tap “Connect”, drag the files onto the drive called KOBOeReader, and eject, as Kobo's [page on adding files with a computer](https://help.kobo.com/hc/en-us/articles/360024775093-Add-non-protected-PDF-and-ePub-files-to-your-Kobo-eReader-using-your-computer) describes. On a Mac, Readwyn can do the copying: [“Send to device”](/blog/send-books-to-kobo-from-mac/) puts a book on a plugged-in Kobo, converted to KEPUB unless you turn that off.
