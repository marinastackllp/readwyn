+++
title = "How to turn a PDF into a reflowable EPUB, with or without calibre"
description = "A PDF reflows as an EPUB only if it has a text layer. The routes through calibre, Word, Google Docs and Readwyn, the PDFs that fail, and a test on 50 PDFs."
date = 2026-10-31
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["pdf", "conversion", "epub", "calibre"]
topic = "formats"
order = 13
share = "mac-book-details"
share_alt = "The Details tab of a book, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 5
+++

A PDF turns into an EPUB that reflows only if it has a text layer: if you can select a sentence in it, it has one. Then a converter has to rebuild the book from the positions of the letters. calibre's `ebook-convert` is one, and Readwyn, the ebook library app for the Mac and Linux that this blog belongs to, is another, with no calibre installed. Without either, Word or Google Docs can open the PDF as a document for an EPUB tool. On 50 Project Gutenberg PDFs, Readwyn matched or beat `ebook-convert --enable-heuristics` on word error rate for 47. A scan needs OCR first, and a page of formulas or a heavily designed layout may never read well as reflowing text.

## Why a PDF won't reflow

An EPUB keeps its text as paragraphs and headings in web pages ([what an EPUB file is](/blog/what-is-an-epub-file/)), and the reading app lays them out at the size you choose. A PDF keeps the finished page instead: each run of letters is drawn at a position, in a font, at a size. calibre's manual calls PDF “a fixed page size and text placement format”, where it's hard to tell where one paragraph ends and the next begins ([Convert PDF documents](https://manual.calibre-ebook.com/conversion.html#convert-pdf-documents)).

Each part of a printed page can trip a converter up. A [2012 Publishers Weekly article on PDF conversion](https://www.publishersweekly.com/pw/by-topic/digital/content-and-e-books/article/52920-content-services-2012-converting-pdfs-into-e-books.html) describes most of these:

- **Lines and paragraphs.** A PDF has no mark for the end of a paragraph. Joined wrongly, every line becomes a paragraph, or whole pages run together.
- **Running headers, footers and page numbers.** They're text like any other, and left in, they turn up mid-sentence every page or so.
- **Hyphens.** A word broken at the end of a line has a hyphen that has to go, unless the word really has one, and software often can't tell the two apart.
- **Spaces.** A PDF doesn't reliably keep the boundaries between words, so a converter guesses, and a wrong guess splits a word or glues two together.
- **Columns.** Two columns have to be read one after the other, not straight across the page.
- **Footnotes.** A note sits at the foot of the page, often mid-sentence. Microsoft's page on [opening PDFs in Word](https://support.microsoft.com/en-gb/word/opening-pdfs-in-word) lists “Footnotes that span more than one page” among the things that may not convert well.
- **Tables.** The same Microsoft page says a PDF stores a table “as a set of lines” with no tie to the text in its cells.

## Which PDFs convert well, and which never will

The best candidate is a book typeset from digital text in one column: a novel, an essay, a history, a report.

Look for a better source first. An EPUB from the publisher or from Project Gutenberg needs no conversion. If you have the Word or typesetting file that the PDF was made from, convert that: Publishers Weekly called such files “preferable starting points for e-book conversion”.

Four kinds of PDF won't give you a good ebook as they are:

**Scans.** Each page is a picture, and calibre's manual says that scanned books “have no text to extract” ([Converting PDF pages into images](https://manual.calibre-ebook.com/conversion.html#converting-pdf-pages-into-images)). OCR can add a text layer first. OCRmyPDF, a tool built on the Tesseract engine, does exactly that, but its [documentation](https://ocrmypdf.readthedocs.io/en/latest/introduction.html) warns that Tesseract “does not divide text into paragraphs or headings” and that a poor scan gives poor OCR. The other way is to keep the page images and cut them up to fit a small screen, which is what k2pdfopt and KOReader do (below).

**Maths.** A PDF says where each symbol of a formula is drawn, not which ones form a fraction or a superscript, and that structure is what an EPUB 3 records when it holds maths as MathML. If you have the LaTeX source, pandoc can write the formulas as MathML ([convert LaTeX to EPUB](/blog/convert-latex-to-epub/)).

**Complex layouts.** Magazines, cookbooks, textbooks with sidebars, picture books. Adobe's own page on [converting PDF to EPUB](https://www.adobe.com/uk/acrobat/resources/convert-pdf-to-epub.html) says reflowing text suits graphic-heavy content such as magazines and cookbooks badly. These read better as pages ([fixed layout or reflowable](/blog/fixed-layout-vs-reflowable/)).

**DRM.** Kobo's [list of file formats](https://help.kobo.com/hc/en-us/articles/360017763713-File-formats-your-Kobo-eReader-and-Kobo-Books-app-support) explains that an EPUB or PDF that comes as an `.acsm` file is protected by DRM. Removing DRM is a legal question that depends on where you live ([is removing DRM legal?](/blog/is-removing-drm-legal/)).

## Reading a PDF on a device without converting it

**Kobo.** Kobo's help page on [PDFs on a Kobo eReader](https://help.kobo.com/hc/en-us/articles/360017513414-Turn-pages-magnify-and-rotate-PDFs-using-your-Kobo-eReader) says you can't change the text size or style, select text, highlight, or look up words in a PDF.

**Kindle.** A Kindle shows PDFs as pages too. Amazon reflows one if the email that sends it has “Convert” in its subject, but the reflowed copy goes to your Kindle, and you get no EPUB. [How to send a PDF to a Kindle](/blog/send-pdf-to-kindle/) has the routes and the catches.

**A phone or tablet.** Adobe's Acrobat Reader app has Liquid Mode, which reflows a PDF on iOS 14 or later and Android 5.0 or later. You can change the font size and the spacing, the PDF itself doesn't change, and no EPUB comes out ([Adobe's page on Liquid Mode](https://www.adobe.com/acrobat/hub/what-is-adobe-liquid-mode.html)).

**KOReader.** This reading app for e-ink devices runs on Kindle, Kobo, PocketBook and others, and its [README](https://github.com/koreader/koreader) says that “Scanned PDF/DjVu documents can also be reflowed” with its built-in copy of k2pdfopt. On a Kindle, its [installation guide](https://github.com/koreader/koreader/wiki/Installation-on-Kindle-devices) says it needs a jailbreak. k2pdfopt also runs on a computer: [its manual](https://manpages.debian.org/trixie/k2pdfopt/k2pdfopt.1.en.html) says it cuts pages, “especially two-column ones”, into regions and lays them out again without margins, as a PDF for your screen size, not an EPUB.

## Converting a PDF to EPUB

**calibre.** Add the PDF, select it, click “Convert books”, choose EPUB as the format to convert to, and tick “Enable heuristic processing” in the Heuristic processing section, which lets calibre unwrap lines and remove the hyphens at line ends. On the command line, `ebook-convert book.pdf book.epub --enable-heuristics` does the same. The [`ebook-convert` reference](https://manual.calibre-ebook.com/generated/en/ebook-convert.html) recommends the `calibre` PDF engine because it removes headers and footers automatically. The `images` engine turns every page into a picture instead, for a scan or a layout that shouldn't change. If lines stay broken, lower the “Line un-wrapping factor” under PDF Input (`--unwrap-factor`, 0.45 by default). Headers and footers that stay in can go with `--pdf-header-regex` and `--pdf-footer-regex`, which remove a matching first or last line of each page (calibre engine only), or with the Search and replace panel.

**Word, then an EPUB tool.** pandoc writes EPUB but can't read PDF, and its [FAQ](https://pandoc.org/faqs.html) suggests opening the PDF in Word or Google Docs first. Microsoft says Word's conversion “works best with files that are mostly text” and lists PDF bookmarks among the things that may not convert well, so expect to rebuild the table of contents. From the Word file, [making the EPUB](/blog/make-an-epub-from-word/) is a separate step. In Google Drive, right-click the PDF and choose Open with › Google Docs. Google's [help page](https://support.google.com/drive/answer/176692) says the file should be 2 MB or smaller, and that lists, tables, columns, footnotes and endnotes may not be detected. Drive also reads photos of text (at least 10 pixels high, right side up), so a short scan can get its words without installing anything.

**Online converters.** Some, such as [Zamzar](https://blog.zamzar.com/2024/09/28/convert-your-pdf-to-epub-without-losing-the-page-formatting/), have a “Fixed Layout” option that keeps the pages as they are, and the result then doesn't reflow. Any of them means uploading the book to someone else's server, which matters for a private document.

Whichever route you take, open the EPUB and check the table of contents, the first page of a few chapters, and the pages that had notes or tables, since those are where a conversion goes wrong first. calibre's [e-book editor](https://manual.calibre-ebook.com/edit.html) can fix an EPUB in place, and its Tools › Check book looks for problems that could stop the book working on an e-reader.

## Converting with Readwyn

Drop PDFs on Readwyn's window, or pick them with “Add books”. Each is converted to EPUB 3 as it's added, with no calibre, poppler or other program to install. PDFs that already sit in a calibre library are converted during the import ([how to import your calibre library into Readwyn](/blog/import-calibre-library/)). The PDF stays in the library, untouched: in the book's Details tab, “Files” lists it as “Original” and the EPUB 3 as “For reading”, each with “Show in Finder” (“Show in folder” on Linux).

{{<plate screen="book-details" alt="The Details tab of Middlemarch: the original MOBI file and the EPUB 3 converted from it, each with Show in Finder, and the KEPUB copy on a Kobo" caption="The Files rows of the Details tab. Here the original is a MOBI, and a PDF shows the same way." />}}

The converter:

- joins lines into paragraphs across page breaks and columns, and reads a page set in two columns one column at a time;
- drops running headers, running footers and page numbers, but keeps a page number in brackets (a transcriber's mark for a page of the printed edition) where the page broke;
- rejoins a word hyphenated at the end of a line, and keeps the hyphen only where the rest of the book shows that it's a real one;
- moves a footnote at the bottom of a page to the end of the paragraph that the page break interrupted, so it doesn't land mid-sentence;
- keeps italic, bold, superscripts and subscripts;
- finds headings from their size, their weight and the PDF's outline, and builds the table of contents from the outline, or from the headings if there's no outline;
- turns rows of text set more than two ems apart into a table, but keeps a contents or index line that ends in a page number as a paragraph;
- keeps an ordinary JPEG byte for byte and every other image with the same pixels, apart from JPEG 2000 and JBIG2 images, which are left out while the rest of the book converts. A JPEG with a transparency mask, such as a cut-out photo, becomes a PNG so that its background stays transparent.

A scan with no text layer doesn't convert, because there's no OCR. The book then keeps the PDF alone, and its book screen shows “Open” instead of “Read”, which hands the PDF to its default app.

“Read” opens the EPUB in Readwyn's reader, where it behaves like any other EPUB: change the font or size in the Text panel and the pages reflow.

For an e-reader, “Send to device” sends the converted book, not the PDF. A Kobo gets the EPUB 3, or a KEPUB if “Convert EPUB to KEPUB when sending” is on ([KEPUB or EPUB](/blog/kepub-or-epub-for-kobo/)). A Kindle that mounts as a disk gets a MOBI in its `documents` folder ([put an EPUB on a Kindle over USB](/blog/put-epub-on-kindle-from-mac-usb/)). For any other Kindle, take the EPUB from “Show in Finder” and upload it, since [Send to Kindle accepts EPUB](/blog/send-epub-to-kindle/).

## Tested on 50 PDFs

A PDF has no exact text to compare with, so each conversion is scored against a reference: the EPUB 3 of the same Project Gutenberg ebook. The 50 PDFs are in 12 languages, Greek among them, and run from 20 to 2,164 pages. All were made from digital text, by tools such as pdfTeX, OpenOffice and Acrobat Distiller, so the test says nothing about scans with an OCR layer.

The baseline is calibre 9.15.0's `ebook-convert --enable-heuristics`, run once with `--pdf-engine calibre` and once with `--pdf-engine pdftohtml`. For each book, whichever run had the lower word error rate counts. Each run has a time limit of 5 minutes.

The main score is the word error rate: wrong, missing and extra words as a share of the reference's words, so at 1 % about one word in a hundred differs. The other measures run from 0 to 1, where 1 means that the paragraph breaks, headings, table-of-contents entries or images all match the reference. Each mean in the table counts only the books that have that feature.

One book skews the total: Novo dicionário da língua portuguesa, a Portuguese dictionary of 2,164 pages. Both calibre runs went over the limit on it, so its baseline is an EPUB with no text. The second line of the table leaves it out.

| Measure | Readwyn | Baseline |
|---|---|---|
| Total word error rate | 9.15 % | 36.81 % |
| Total word error rate without the dictionary | 8.68 % | 10.37 % |
| Mean paragraph-break F1 (50 books) | 0.753 | 0.587 |
| Mean heading recall (42 books) | 0.912 | 0.145 |
| Mean table-of-contents coverage (28 books) | 0.990 | 0.727 |
| Mean image coverage (25 books) | 1.000 | 0.859 |

On the three books where calibre did better, Readwyn's word error rate was higher by 0.14 percentage points at most. `epubcheck` reports no errors for any of the 50 EPUB 3 files.

Readwyn's word error rate was under 1 % on 14 of the 50 books, under 5 % on 28 and under 10 % on 36. Five books came out at 20 % or more, and two of those are mathematics: Condensation of Determinants at 44.53 % and a German work on Riemann's theory of algebraic functions at 30.16 %. Books with formulas can score well too, but the measure counts words, not whether a formula still reads as one.

Readwyn was faster on all 50 books (the same Mac, one conversion at a time, Readwyn's release build): 49 took under a tenth of a second, and the dictionary took 0.45 s. Mother's Remedies, 1,150 pages, took 0.06 s against 115.6 s for the baseline.
