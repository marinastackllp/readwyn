+++
title = "Which file should you upload to Kindle Direct Publishing?"
description = "KDP recommends DOCX, EPUB or KPF for ebooks and no longer takes MOBI. Which one suits a novel, a picture book or a PDF, and how to check the file first."
date = 2026-11-03T04:32:13+05:30
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["kindle", "publishing"]
topic = "making"
order = 3
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-11-02
review_rounds = 5
+++

A Word file (DOC or DOCX), an EPUB, or a KPF made in Kindle Create: those are the formats that Amazon's [list of recommended formats](https://kdp.amazon.com/en_US/help/topic/G200634390) still takes. The table keeps a fourth row for MOBI, but all it holds now is a notice that MOBI is no longer accepted for fixed-layout books. Kindle Direct Publishing stopped taking it for reflowable books on 1 August 2021 and for fixed-layout books on 18 March 2025, as KDP's [MOBI FAQ](https://kdp.amazon.com/en_US/help/topic/GULSQMHU5MNH4EZM) records.

For a novel, a memoir or any other book that is mostly text, upload a clean EPUB if you have one, the DOCX if you wrote in Word and kept the formatting plain, or a KPF if you'd rather let Amazon's own app do the layout. A comic or a picture book has a fixed page layout, and for those the FAQ takes an EPUB or a KPF. [Kindle Create](https://kdp.amazon.com/en_US/help/topic/G79CTKR8BX79E96L) will build a comic eBook from the PDF of a comic.

## Amazon converts every upload

The file you upload is not the file a buyer downloads. According to the same FAQ, KDP processes an EPUB the way it processed a MOBI, and each reader gets a file built for what their device can do. The end of MOBI doesn't change how royalties are calculated, the same page adds.

Books already on sale from a MOBI stay on sale, since the rule covers only new books and revisions. But if all you have of your own book is an old MOBI and you want to fix a typo, you need a new file. Readwyn converts a MOBI to EPUB 3 when you add it to a library, keeps the original beside it, and `epubcheck` reports no errors on the result. Open that EPUB in Kindle Previewer before you upload it, as you would any other.

## Word files

The formats page says most Word files convert well and warns that some with complex formatting don't. KDP's [eBook Manuscript Formatting Guide](https://kdp.amazon.com/en_US/help/topic/G200645680) names the traps. Tab indents don't carry over, so it asks for a first-line indent of 0.2 inches (5 mm) set in the Normal style. Chapter titles take Heading 1. Leave out page numbers, headers, footers and the cover image, which KDP adds from the cover you supply at title setup. Footnotes turn into endnotes on upload, and a Word file that already went to print as a paperback has to be reformatted for the ebook. [Making an EPUB from Word](/blog/make-an-epub-from-word/) covers the other route.

## EPUB

KDP takes both [EPUB 2 and EPUB 3](/blog/what-is-an-epub-file/#epub-2-or-epub-3): the FAQ says it accepts either if the file follows the Kindle Publishing Guidelines, and it names five programs whose exports work (Vellum, Scrivener, Sigil, Reedsy and Jutoh). A few of the guidelines go further than the EPUB specification. A [reflowable book](https://kdp.amazon.com/en_US/help/topic/GPNJPYK298J8TRRV) must use a single column, must not use the CSS `position` property for alignment, and needs `dc:title` and `dc:language` in its OPF file. The [cover guidelines](https://kdp.amazon.com/en_US/help/topic/GPST5EKFJ6MX5UPK) want the cover image declared in the OPF, with no extra HTML cover page, which can show the cover twice or make the conversion fail.

## KPF and Kindle Create

Kindle Create, Amazon's app for Windows and Mac, makes KPF files (for reflowable books the MOBI FAQ names Kindle Previewer as well), and the formats page calls KPF the go-to way to avoid formatting problems. Kindle Create [imports](https://kdp.amazon.com/en_US/help/topic/G79CTKR8BX79E96L) DOC and DOCX files from Word, Pages or Google Docs, and PDFs for comics and Print Replica books. Alongside the KPF it saves a KCB project, and the [Print Replica help page](https://kdp.amazon.com/en_US/help/topic/GMUKXSTBCN6F2TGM) tells you to back up the folder that holds it: the KPF is only for publishing, and the KCB is what you open to make an update. Kindle Create can also export a reflowable book as an EPUB, but [Getting Started with Kindle Create](https://kdp.amazon.com/en_US/help/topic/GUGQ4WDZ92F733GC) lists publishing outside Kindle as unsupported and says that EPUB leaves out some Kindle features, such as image bleeds and chapter start images.

## PDF and the other formats

KDP also accepts HTML (as ZIP, HTM or HTML), RTF, plain text and PDF, though PDF only for books in English, French, German, Italian, Portuguese, Spanish, Catalan, Galician and Basque. Kindle Create turns the PDF of a book with many images and complex formatting into a Print Replica book, and Amazon's [format comparison](https://kdp.amazon.com/en_US/help/topic/G42HENP2VHSN8VW8) says Print Replica doesn't work on Kindle e-readers, doesn't let readers resize text and doesn't support screen readers. Amazon advises it only for a book that must keep its exact print layout.

One of KDP's own pages hasn't caught up. On 1 November 2026 its [supported languages page](https://kdp.amazon.com/en_US/help/topic/G200673300) still listed .mobi among the upload formats for languages that can't use PDF.

## Checking the file before you publish

[Kindle Previewer](https://kdp.amazon.com/en_US/help/topic/G202131170) is free and opens .epub, .htm, .html, .xhtml, .opf, .kpf, .doc and .docx files, with Word support limited to English. On a Mac it needs macOS 12 or later. Under View › Book Information, the “Enhanced Typesetting” line reads “Supported” when a reflowable book qualifies for [Amazon's newer layout engine](/blog/kindle-enhanced-typesetting/). The Online Previewer inside KDP does the same basic job with fewer options.

To read the converted book on your own Kindle, the FAQ gives a roundabout route: download the HTML of the converted book from the previewer as a ZIP file, rename it from .zip to .epub and [email it to your Kindle](/blog/send-epub-to-kindle/). Amazon warns that a personal file sent this way won't look exactly like the copy a buyer receives.
