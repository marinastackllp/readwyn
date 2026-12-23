+++
title = "How to read old Palm ebooks (.pdb, .prc) and Open eBook files today"
description = "A .pdb ebook can be PalmDOC, Mobipocket, eReader, Plucker or another Palm format. How to tell which, what opens each today, and why to keep the original."
date = 2026-10-31
updated = 2026-12-23
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["file-formats", "conversion", "history", "mobi-azw3"]
topic = "formats"
order = 15
share = "mac-reader"
share_alt = "A two-page spread of Middlemarch in the Readwyn reader"
reviewed = 2026-12-05
review_rounds = 5
+++

Most ebooks from the Palm years still open, but not as they are in the apps that come with a Mac or a Kobo. Convert them to EPUB with calibre, which reads PalmDOC, Mobipocket, eReader, Plucker and zTXT files, or try KOReader, an e-reader app that lists PDB among its formats. An unprotected Mobipocket `.prc` goes straight onto a Kindle. An Open eBook book is HTML with a package file, so a web browser shows its text and it converts to EPUB with almost nothing lost. When the converted EPUB looks right, keep the old file next to it anyway.

## Find out what the file is

At least seven ebook formats used `.pdb`, and several of them `.prc` too. Both are Palm OS databases, and the [MobileRead wiki's page on PDB](https://wiki.mobileread.com/wiki/PDB) explains that what counted on a Palm was not the extension but an eight-letter code at byte 60 of the file: four letters for the type of data and four for the program that opens it.

On a Mac, open Terminal, type `file` and a space, drag the book onto the window, and press Return. The `file` command that ships with macOS (version 5.41 on the Mac this was written on) knows the Palm codes and names the format in plain words. For one of the old Palm books in Readwyn's test set it prints:

```
AportisDoc/PalmDOC E-book "IVANHOE", 1141175 bytes uncompressed
```

The name in quotes is the database name, which is the nearest thing a PalmDOC file has to a title. To see the code itself, run `head -c 68 Ivanhoe.pdb | tail -c 8`, which prints `TEXtREAd`.

| Code at byte 60 | Format | What `file` prints |
|---|---|---|
| `TEXtREAd` | PalmDOC | AportisDoc/PalmDOC E-book |
| `BOOKMOBI` | Mobipocket (MOBI) | Mobipocket E-book |
| `PNRdPPrs` | eReader (once Peanut Reader, then Palm Reader) | PeanutPress PalmOS document |
| `DataPlkr` | Plucker | Plucker PalmOS document |
| `ToGoToGo`, `SDocSilX` | iSilo, iSilo 3 | iSilo PalmOS document, iSiloX E-book |
| `zTXTGPlm` | zTXT (Weasel Reader) | A GutenPalm zTXT e-book |
| `TEXtTlDc` | TealDoc | TealDoc PalmOS document |

The codes come from the MobileRead wiki, which also lists a second eReader code, `DataPPrs`. The right-hand column is what `file` printed for each code. For `DataPPrs` it prints only "data", so check the code with the `head` command above before you give up on such a file. If `file` names neither an e-book nor a PalmOS document, the file may not be a book at all. The Protein Data Bank offers molecule structures as [`.pdb` downloads](https://www.rcsb.org/docs/programmatic-access/file-download-services), and Visual Studio writes [program database files](https://learn.microsoft.com/en-us/visualstudio/debugger/specify-symbol-dot-pdb-and-source-files-in-the-visual-studio-debugger) with the same extension.

An Open eBook (OEB) book is not a Palm file. It is a set of HTML files plus a package file ending in `.opf`, either loose in a folder or zipped. `unzip -l Book.zip` in Terminal lists the files. If the list has an `.opf` file but no `META-INF/container.xml`, it isn't an EPUB. `unzip -p Book.zip "*.opf" | head` shows the start of the package file, where an OEB book usually names its version, for example `DTD OEB 1.0.1 Package`. Trust that line over the name of the download: the IDPF's own sample of Wuthering Heights was offered as "OEBPS 1.2", and its package file says 1.0.1. A `.lit` file is a different story again: [What was Microsoft Reader, and can you still open a .lit file?](/blog/microsoft-reader-lit-files/) covers it.

## The formats behind the codes

**PalmDOC** is compressed plain text, sometimes with a list of named bookmarks at the end. That Ivanhoe file comes from a 2002 CD of free Palm books, [250 of the World's Greatest eBooks for the Palm](https://archive.org/details/250_of_the_Worlds_Greatest_eBooks_for_the_Palm_Michael_Schneider_2002). The [MobileRead wiki](https://wiki.mobileread.com/wiki/PalmDOC) calls MOBI a superset of PalmDOC, so a MOBI reader can often open a PalmDOC file.

**Mobipocket** books use `BOOKMOBI` and the `.prc` extension. The [wiki's PRC page](https://wiki.mobileread.com/wiki/PRC) says the Mobipocket reader for Palm OS stored its books as `.prc`. The same page says eReader books and some PalmDOC books used `.prc` too. Of the 13 `.prc` files in Readwyn's tests, ten are Mobipocket books and three are PalmDOC (one from that 2002 CD and two from MobileRead), so the extension alone settles nothing.

**eReader** books came from Peanut Press, which Palm bought and sold to Motricity, and then from Fictionwise, according to the [MobileRead wiki's eReader page](https://wiki.mobileread.com/wiki/EReader). Bought titles were locked with a key based on the buyer's credit card number, and Fictionwise named its files `-ER.PDB`. Barnes & Noble, which owned Fictionwise by then, [stopped sales at Fictionwise and eReader.com](https://techcrunch.com/2012/11/16/barnes-noble-is-shutting-down-e-book-pioneers-fictionwise-com-ereader-com-and-ebookwise) on 4 December 2012, so a locked eReader book can't be bought again.

**Open eBook** came out in versions from 1999 to 2002, according to the [Library of Congress](https://www.loc.gov/preservation/digital/formats/fdd/fdd000171.shtml), and EPUB 2 replaced it in 2007 ([Was EPUB created in 2007?](/blog/history-of-epub/) has the story).

## What opens them today

**On a Mac**, Apple's Books app is no help: [Apple's guide to importing](https://support.apple.com/guide/books/import-books-audiobooks-or-pdfs-ibkseed72068/mac) names PDFs, audiobooks and "many EPUB books", and no Palm format. The usual route is calibre, which is free, also [runs on Windows and Linux](https://calibre-ebook.com/download), and, in version 9.20, needs macOS 14 Sonoma or later on a Mac; the same [download page](https://calibre-ebook.com/download_osx) offers version 7.26 for older Macs. Add the book in calibre's window and use "Convert books", or run its converter in Terminal, at the path that the [calibre manual](https://manual.calibre-ebook.com/generated/en/cli-index.html) gives:

```
/Applications/calibre.app/Contents/MacOS/ebook-convert Book.pdb Book.epub
```

calibre's [FAQ](https://manual.calibre-ebook.com/faq.html) says it reads PRC files with "TextRead and MOBIBook headers" (PalmDOC and Mobipocket), and names eReader, Plucker, PML (the markup that eReader books were written in) and zTXT among the PDB kinds. PalmDOC isn't in that PDB list, but calibre 9.20 converted a PalmDOC `.pdb` from that 2002 CD with the extension unchanged. A copy-protected eReader or Mobipocket book is out of reach: [calibre's DRM page](https://manual.calibre-ebook.com/drm.html) says it doesn't open protected files.

iSilo and TealDoc aren't in calibre's list. iSilo's own [Mac app](https://apps.apple.com/us/app/isilo/id960070612?mt=12) is still in the Mac App Store at $9.99 and reads iSilo and Palm Doc files, but its last update was version 6.20.5 in December 2015, and reviews from 2021 on that page say its navigation stopped working on Big Sur and on M1 Macs. No current reader for TealDoc turned up. The other way in is a Palm itself, emulated: [CloudpilotEmu](https://cloudpilot-emu.github.io) runs Palm OS in a web browser or as an iOS app and installs `.prc` and `.pdb` files directly, but you supply the Palm's ROM. Install the old reader program and then the book.

calibre's FAQ doesn't list OEB among its inputs, but calibre 9.20 converted the IDPF's zipped Wuthering Heights with `ebook-convert Book.zip Book.epub`, and the `.opf` file of the unzipped folder works the same way. To read the book without converting it, unzip the package and open the main `.html` file in Safari or another browser: in that sample the whole novel is one file, `wuthering.html`.

Online converters such as [Convertio](https://convertio.co/formats/pdb/) take a PDB file and give back an EPUB. The book leaves your Mac to get there, and Convertio says it deletes the converted file within 24 hours.

**On a Kindle**, Amazon's [guide for the 2018 Paperwhite](https://d1ergij2b6wmg5.cloudfront.net/kug/kindle_all_new_paperwhite_v2/v1/en-US/html/kug.html) names "unprotected Mobipocket books (.MOBI, .PRC)" among the files it downloads and reads. Amazon names only Mobipocket books, so convert a PalmDOC or eReader file first. Copy the file over USB, since Send to Kindle stopped taking `.prc` files by [20 December 2023](https://blog.the-ebook-reader.com/2023/09/25/send-to-kindle-losing-mobi-support-probably-for-real-this-time/). The 2024 Kindles and the Scribe connect over MTP, which a Mac [doesn't speak without extra software](https://blog.the-ebook-reader.com/2024/11/01/how-to-connect-kindles-to-macs-to-transfer-connect-via-usb/): Amazon's Send to Kindle app for Mac has a USB File Manager under Tools. [Putting a book on a Kindle with a USB cable](/blog/put-epub-on-kindle-from-mac-usb/) and [How to open a MOBI file on a Mac](/blog/open-mobi-file-on-mac/) have the details.

**On a Kobo**, [Kobo's list of formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) has EPUB, PDF, MOBI, TXT, HTML, RTF, five image formats, and the CBZ and CBR comic formats. MOBI is on it, but PDB and PRC aren't, so convert to EPUB.

**KOReader**, a free reader that runs on Kindle, Kobo, PocketBook, Android and desktop Linux, puts [PDB on its list of formats](https://koreader.rocks/). Its list doesn't say which of the Palm kinds it handles, so try your file before relying on it.

## What a conversion keeps and loses

An OEB book converts to EPUB with almost nothing lost, since both are HTML and CSS with a package file listing them. A Mobipocket book has HTML inside too, so it keeps its italics, links and pictures.

PalmDOC is the hard case, because plain text has no markup to say where a paragraph or a chapter starts. A converter has to guess. calibre's [list of conversion options](https://manual.calibre-ebook.com/generated/en/ebook-convert.html) gives a PDB file one input option of its own, the text encoding. Its "Heuristic processing", disabled by default, can unwrap hard line breaks and mark up chapter headings that have no markup. A PalmDOC file has real chapters only if its maker added bookmarks, and none of the eight plain-text books from that 2002 CD that Readwyn tests with has a single one.

Whatever the result, keep the original. The Digital Preservation Coalition's handbook warns that [moving data to a new format](https://dpconline.org/handbook/organisational-activities/preservation-action) "can introduce errors and loss of information", and calls it good practice "always to retain the original file format as deposited". A better converter can only start from the original, and a protected eReader book exists only as the file it was sold as.

## Readwyn's way

Readwyn, an ebook app for the Mac, converts PalmDOC (`.pdb` or `.prc`), Mobipocket books from MOBI 1 to MOBI 6, and zipped OEB 1.0, 1.0.1 and 1.2 packages to EPUB 3 the moment you add them, and keeps a copy of your file as the book's original, leaving yours where it was. Click "Add books" or drag the files onto the window. A loose OEB folder needs zipping first: Control-click it in Finder and choose Compress. Old books in a calibre library convert the same way when you [import the library](/blog/import-calibre-library/).

{{<plate screen="book-details" alt="The Details tab of Middlemarch: the original MOBI file, the EPUB 3 converted from the MOBI on 3 Oct 2026, and the KEPUB on a Kobo Clara 2E" caption="The original file and the EPUB 3 made from it" />}}

The conversion loses no character and adds none. Images and fonts stay identical to the byte, `epubcheck` finds no errors, and an OEB book keeps every file path, so a highlight points to the same words in both files. A PalmDOC book becomes paragraphs at its blank lines, or, if fewer than one line in 50 is blank or each line is already a whole paragraph, one paragraph for each line. Each bookmark becomes an entry in the table of contents and, where it falls at the start of a paragraph, the start of a chapter. With no bookmarks, the table of contents has one entry, the title.

That title is the Palm database name, so Ivanhoe arrives as "IVANHOE", and a PalmDOC file carries no author. "Edit details…" (Cmd+E) in the book's "…" menu fixes both. With Readwyn installed, pressing Space on a PalmDOC or Mobipocket file in Finder shows its title and first lines before you add it.

Readwyn's tests convert ten real PalmDOC books and one real OEB book, a 2003 IDPF sample of Wuthering Heights, and two spreads of each were captured in the reader and checked. Two of the PalmDOC books, `.prc` files from MobileRead, turned out to hold HTML instead of plain text, and the first converter showed their tags as words on the page. The next version reads them as HTML, which is the case for keeping originals in small.

Readwyn doesn't read eReader, Plucker, iSilo, zTXT or TealDoc files, whatever the extension. Chosen with "Add books", such a file fails with "not an EPUB, MOBI, PDF, OEB, or comic file". Dropped on the window, it is marked "Skipped". A file with DRM keeps only its original. A file that fails to convert does too, and a later version of the converter tries it again. "Send to device" puts the EPUB 3 on a Kobo, as a KEPUB unless you turn that off, and makes a MOBI file from it for a Kindle that connects as a USB drive.
