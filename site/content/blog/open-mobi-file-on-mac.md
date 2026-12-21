+++
title = "How to open a MOBI file on a Mac, or convert it to EPUB"
description = "Apple Books won't import a MOBI, and Send to Kindle refuses one. The Mac apps that still open or convert a MOBI, what a KF8 combo file is, and what to do when one won't open."
date = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["mobi-azw3", "conversion", "reading", "epub"]
topic = "formats"
order = 26
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-12-05
review_rounds = 5
+++

Apple Books, the reader that comes with macOS, doesn't import MOBI files, and Amazon's Send to Kindle service has refused them since December 2023. To read a MOBI on a Mac you need a third-party app that opens the format: Readwyn, calibre's E-book viewer and FBReader all do. To read it in Books, on a Kobo, or anywhere else that wants EPUB, convert it first; Readwyn converts a MOBI to EPUB 3 when you add it to a library, and calibre and online converters do the job too. A MOBI with DRM is another matter: it stays with the app or device it was sold for.

## Why Books and Amazon's apps won't help

Apple's guide to [importing into Books on a Mac](https://support.apple.com/guide/books/import-books-audiobooks-or-pdfs-ibkseed72068/mac) gives examples of what the app takes from outside its store: PDFs, MP3 audiobooks, Audible audiobooks and "many EPUB books". MOBI isn't mentioned, and the BookShelves app's [guide to MOBI on a Mac](https://getbookshelves.app/guides/how-to-read-mobi-azw-on-mac/) says plainly that MOBI and AZW files don't open in Books or Preview. Apple's page puts AZW, Amazon's own variant of the format, among the files that "can only be opened in the associated third-party app".

Amazon's Kindle app for Mac doesn't help either, whatever older guides say. Its [App Store listing](https://apps.apple.com/us/app/kindle/id302584613) describes one way in for your own files: you send documents and PDFs to it. That is Send to Kindle, and Amazon stopped taking `.mobi`, `.azw` and `.prc` files there by 20 December 2023, by email, in the Kindle apps for iOS and Android, and in the Send to Kindle apps for Mac and Windows, according to [The eBook Reader's report of Amazon's notice](https://blog.the-ebook-reader.com/2023/09/25/send-to-kindle-losing-mobi-support-probably-for-real-this-time). Amazon's [page on USB transfers](https://www.amazon.com/gp/help/customer/display.html?nodeId=TCUBEdEkbIhK07ysFu) gives the types that Send to Kindle takes now: PDF, DOC, DOCX, TXT, RTF, HTM, HTML, PNG, GIF, JPG, JPEG, BMP and EPUB. Amazon's own Kindle Previewer, which some guides suggest, is no way round this either: its [KDP page](https://kdp.amazon.com/en_US/help/topic/G202131170) lists the files it opens as .epub, .htm, .html, .xhtml, .opf, .kpf, .doc and .docx.

Two things still work on Amazon's side. MOBI documents that were in a Kindle library before the cut-off stayed there, and a Kindle e-reader still opens a MOBI copied to it over USB, as The eBook Reader notes in its report. [How to send an EPUB to a Kindle](/blog/send-epub-to-kindle/) covers what Send to Kindle takes today.

## Opening a MOBI in Readwyn

Install Readwyn and double-click the `.mobi` file in Finder. Readwyn registers itself with macOS as the default viewer for a type it calls "Kindle book": files ending in `.mobi`, `.azw`, `.azw3` and `.prc`. On a Mac with no other app for these files, the double click goes to Readwyn. The file doesn't need to be in a library first.

While the file loads, a message says “Opening the book…”. Readwyn copies the file into its cache folder and converts the copy to EPUB 3, the same conversion it runs when a MOBI is added to a library, and the reader shows that EPUB. The file on your disk isn't touched, and if it sits on a USB stick you can unplug the stick once the book is open. Readwyn deletes its copy when you close the reader.

What you see next depends on whether one of your libraries already has that exact file, byte for byte:

| The file is | What happens |
|---|---|
| In the library that's open | The book opens where you left off, with no message. |
| In another library | Readwyn switches to that library, opens the book where you left off, and says “Opened from your Classics library.” (with that library's name). |
| In no library | The book opens at its first page, marked “Not in your library”. |

Another edition of the same book, even with the same title, has other bytes, so it counts as a book in no library.

A book in no library is read privately, and the footer says so: “Your place is not saved until you add this book”. No position, bookmark or highlight is kept, so the file opens at its first page every time; Find, Contents and dictionary lookup still work. When you want to keep the book, click the add button in the top bar, such as “Add to Home library”. If the file looks like a book you already have, Readwyn first asks: “Add to that book”, “Add as a new book” or “Skip”. As a new book, it stays on the same page and keeps your place from then on; “Add to that book” reopens that book where you left off.

## Other apps that open a MOBI on a Mac

calibre, the ebook manager, is [free and open source](https://calibre-ebook.com/about). Its [FAQ](https://manual.calibre-ebook.com/faq.html) lists MOBI, AZW and AZW3 among its input formats and says that MOBI books "can be of two types Mobi6 and KF8. calibre fully supports both". To read one, add the file, select it and click View, which opens calibre's [E-book viewer](https://manual.calibre-ebook.com/viewer.html). The viewer also runs on its own: pin it to the Dock while it's open and start it from there.

[FBReader for macOS](https://fbreader.org/macos) lists `mobi` in its table of supported formats, and you can install it from the Mac App Store. AZW3 isn't on that list.

BookShelves, another reader in the Mac App Store (free, with a paid Pro upgrade for iCloud sync), says in its guide that it reads MOBI, PRC, AZW and AZW3 files by converting them to EPUB as it imports them, and that it can't import a file with DRM.

## Converting a MOBI to EPUB

### In Readwyn

Drop the MOBI on Readwyn's window, or use “Add books”, and it comes in as one book with two files: the MOBI, untouched, and an EPUB 3 made from it. Afterwards a message says “Added 1 book to Home library.” MOBIs in a calibre library convert the same way when you [import the library](/blog/import-calibre-library/).

To get at the EPUB, open the book and go to the Details tab. Under “Files”, “Original” is the MOBI with its name and size, and “For reading” is the EPUB 3, marked “Converted from the MOBI”, with its size and the date it was made. Both rows have “Show in Finder”. Readwyn keeps its own copy of each file, so copy the EPUB out of that folder rather than moving it.

{{<plate screen="book-details" alt="The Details tab of Middlemarch: the original MOBI file of 2.1 MB, the EPUB 3 converted from the MOBI, and the KEPUB on a Kobo" caption="The original MOBI and the EPUB 3 made from it" />}}

### In calibre

Add the MOBI to calibre and use Convert books: EPUB is among the output formats that calibre's FAQ lists. On the command line, calibre's [`ebook-convert`](https://manual.calibre-ebook.com/generated/en/ebook-convert.html) takes `ebook-convert input_file output_file [options]` and picks the output format from the extension of the output file. On a Mac the command lives [inside the app](https://manual.calibre-ebook.com/generated/en/cli-index.html), so type its full path: `/Applications/calibre.app/Contents/MacOS/ebook-convert book.mobi book.epub`.

### Online

Converter sites take an upload and hand back an EPUB. [Zamzar's MOBI to EPUB page](https://www.zamzar.com/convert/mobi-to-epub/) is one, and it says free converted files stay on its servers for at most 24 hours. That means a copy of your book can sit on someone else's server for up to a day, which matters more for a manuscript than for a public-domain novel.

### Where the EPUB goes next

- **Apple Books.** In Books, choose File > Import and pick the EPUB, or drag it into the library, as Apple's import guide describes.
- **A Kobo.** Kobo's [list of supported formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) includes MOBI as well as EPUB, so a DRM-free MOBI can go onto a Kobo as it is ([which formats a Kobo reads](/blog/kobo-file-formats/)). Readwyn's “Send to device” sends the converted EPUB, not the MOBI, and with “Convert EPUB to KEPUB when sending” switched on, as it is by default, the book arrives as a KEPUB ([KEPUB or EPUB](/blog/kepub-or-epub-for-kobo/)).
- **A Kindle.** A Kindle opens the MOBI over USB without any conversion, though the first two Kindles and the Kindle DX don't read KF8. Readwyn's “Send to device” doesn't copy the original: it writes a MOBI 6 from the converted EPUB, which every Kindle reads, and MOBI 6 drops most CSS on the way. To keep a KF8 book's styling on a newer Kindle, copy the original file instead. On a Mac, Amazon's page on USB transfers says that a Kindle Scribe or a Kindle released in 2024 needs a separate app for the copy, such as Amazon's Send to Kindle for Mac ([putting a book on a Kindle from a Mac with a USB cable](/blog/put-epub-on-kindle-from-mac-usb/)). For Send to Kindle by email or upload, you need the EPUB.

## What is inside a MOBI file

MOBI comes from Mobipocket, a company founded in Paris in 2000 that Amazon bought in 2005, according to [Wikipedia's article on Mobipocket](https://en.wikipedia.org/wiki/Mobipocket). The [MobileRead wiki's MOBI page](https://wiki.mobileread.com/wiki/MOBI) describes the text as a variant of HTML 3.2, with "no CSS in MOBI".

A `.mobi` file you find today holds one of three things:

- **A MOBI 6 book** (or an older MOBI 4 or 5). The old format, numbered by the version field in its header. It has the plain markup above.
- **A KF8 book.** Kindle Format 8, which [TechCrunch reported](https://techcrunch.com/2011/10/20/amazon-throws-a-minor-curveball-with-html5-kindle-8-format) on 20 October 2011, brought many HTML5 tags and CSS properties to Kindle books. MobileRead's [KF8 page](https://wiki.mobileread.com/wiki/KF8) calls it "basically a compiled ePub", and adds embedded fonts. A standalone KF8 file can end in `.azw3` or `.mobi` ([what AZW, AZW3 and KFX files are](/blog/azw-azw3-and-kfx-files/)).
- **A combo file.** One file with the same book in it twice: a MOBI 6 copy and a KF8 copy, separated by a record named `BOUNDARY`. Amazon's KindleGen wrote these "for backwards compatibility using older Amazon Kindle readers", as the KF8 page puts it, and gave them the `.mobi` extension although they hold "both a MOBI format, sometimes called KF7, and a KF8 format" (the MOBI page).

The extension doesn't tell you which of the three you have. Project Gutenberg shows it: on the page of [A Tale of Two Cities](https://www.gutenberg.org/ebooks/98), the "Kindles (kf8)" download is a standalone KF8 file named `pg98-images-kf8.mobi`, and "Older Kindles" gives a MOBI 6, also ending in `.mobi`. Its plain `.mobi` files of a few years ago were combo files: the 10 that Readwyn's tests use, archived between 2017 and 2022, all are. If you're downloading from Gutenberg anyway, take the EPUB3 file and skip the conversion.

You don't need to know which kind you have. Readwyn takes `.mobi`, `.azw`, `.azw3` and `.prc` files the same way and goes by the version field in the header. From a combo file it converts the KF8 part, which has the richer formatting, and if that part is damaged it converts the MOBI 6 part instead and notes that it did.

## What a conversion keeps, and what it can't bring back

A conversion can only carry over what is in the file. A book that exists only as MOBI 6 has no CSS and no embedded fonts, so the EPUB made from it looks as plain as the MOBI did: headings, paragraphs, bold, italics, images and links, without the styling of a modern ebook. That is why the KF8 half of a combo file is the better source. Anything the tool that made the MOBI dropped is gone from the file, and no converter can put it back.

Readwyn's conversion keeps the text to the character, every link and table-of-contents entry at the same place, and every image and font byte for byte, with the cover marked as the cover, the metadata of the MOBI header carried over, and an NCX beside the EPUB 3 table of contents; `epubcheck`, the EPUB validator, reports no errors. The checks run on 50 real MOBI 4, MOBI 5, MOBI 6, AZW3 and combo files from Project Gutenberg, MobileRead and archived copies of Mobipocket's free-book pages, on each half of each combo file, and on 10 EPUBs turned into MOBI 6, AZW3 and combo files by three other tools and brought back.

## When a MOBI won't open

**Check first with Quick Look.** Select the file in Finder and press Space. With Readwyn installed, Quick Look shows the cover, the title and author, the format, the length in words and the first lines of the text. A file with DRM still shows the cover, title and author from its header, but no length and no first lines, because its text can't be read. A damaged file gets the plain system preview instead: an icon, the name, the size and the date. [Preview EPUB files in Finder with Quick Look](/blog/preview-epub-in-finder-quick-look/) covers the preview, MOBI included.

**DRM.** A MOBI or AZW bought from a store usually has DRM. On Mobipocket and Amazon files, the [MobileRead wiki](https://wiki.mobileread.com/wiki/MOBI) says, DRM ties the book to the reading device. Amazon tells authors on its [publishing help page](https://kdp.amazon.com/en_US/help/topic/GDDXGH9VR22ACM8U) that "applying DRM limits reader access to Kindle apps and devices only". Readwyn doesn't open or convert a file with DRM. A double click on one gives the same message as a damaged file (below), and a MOBI with DRM added to a library keeps just the MOBI and shows up in Library health under “Did not convert”. The way to read a Kindle Store book on a Mac is Amazon's own app ([reading Kindle books on a Mac](/blog/read-kindle-books-on-mac/)). The exception is a self-published book whose author has confirmed it as DRM-free: since 20 January 2026, a verified buyer can download it as an EPUB or a PDF from Manage Your Content and Devices, as the same KDP page says. Whether you may strip the lock yourself depends on where you live: [Is it legal to remove DRM?](/blog/is-removing-drm-legal/) covers the law.

**A damaged file.** A file that was cut short in a download, or isn't a book at all under its `.mobi` name, may not convert. Download it again from the same source, and try another source if the copy is the same. On a double click you get “Readwyn can’t open “name”. The file is damaged, or it isn’t a book.”, and whatever was on screen stays as it was. When you add a damaged file to a library, the book keeps just the MOBI, Readwyn records why the conversion failed, and a later version of the converter tries the file again. Library health in the sidebar lists such a book under Checks, “Did not convert”, with the reason.

**Another app opens it.** If an app you installed earlier has taken over MOBI files, Apple's page on [choosing an app to open a file](https://support.apple.com/guide/mac-help/choose-an-app-to-open-a-file-on-mac-mh35597/mac) gives both fixes. For one file, Control-click it and choose Open With. For every MOBI, select one, choose File > Get Info, open "Open with", pick the app and click Change All.
