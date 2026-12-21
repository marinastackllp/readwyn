+++
title = "How to check an EPUB for errors with EPUBCheck"
description = "EPUBCheck 5.4.0 finds the faults that make stores reject an EPUB. How to run it on a Mac, Windows or Linux without knowing Java, read its report and fix common errors."
date = 2026-11-03T04:32:13+05:30
updated = 2026-12-05
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["epub", "publishing"]
topic = "making"
order = 2
share = "mac-book-details"
share_alt = "The Details tab of a book in Readwyn, with its original file and the EPUB 3 converted from it"
reviewed = 2026-12-05
review_rounds = 8
+++

Run EPUBCheck, the free checker that the W3C publishes and the [DAISY Consortium maintains](https://github.com/w3c/epubcheck). The current version is 5.4.0, released on [15 September 2026](https://github.com/w3c/epubcheck/releases/tag/v5.4.0). On a Mac with Homebrew, type `brew install epubcheck` and then `epubcheck book.epub` in Terminal. On Windows or Linux, install Java, unzip `epubcheck-5.4.0.zip` from the project's [releases page](https://github.com/w3c/epubcheck/releases), and, in that folder, type `java -jar epubcheck.jar` followed by the path of the book. A clean book prints `No errors or warnings detected.` and then `Messages: 0 fatals / 0 errors / 0 warnings / 0 infos`. Anything else comes as a list of lines, each with a code, the file inside the book and a line number.

## Installing it when you have never used Java

EPUBCheck is a Java program, so it needs a Java runtime: version 8 or newer since the 5.0 series, as the [release notes](https://www.w3.org/publishing/epubcheck/releases/) say. It has no installer of its own. The zip, about 33 MB, unpacks to a folder `epubcheck-5.4.0` that holds `epubcheck.jar` and a `lib` folder, and the [installation guide](https://www.w3.org/publishing/epubcheck/docs/installation/) says the two must stay together, so move the whole folder, never the jar alone. Type `java -version` to see whether you already have Java.

**Mac.** A Mac comes without Java: typing `java` answers "Unable to locate a Java Runtime." The shortest route is [Homebrew](https://formulae.brew.sh/formula/epubcheck), whose `epubcheck` formula is at 5.4.0 and pulls in OpenJDK as a dependency, so you never install Java yourself, and you get an `epubcheck` command that works in any folder: wherever this post says `java -jar epubcheck.jar`, type `epubcheck` instead. Without Homebrew, install the free Temurin build of Java from [Adoptium](https://adoptium.net/temurin/releases/), unzip EPUBCheck into Downloads, and run it with full paths:

```
java -jar ~/Downloads/epubcheck-5.4.0/epubcheck.jar ~/Desktop/book.epub
```

**Windows.** Install Temurin from [Adoptium](https://adoptium.net/temurin/releases/). Its MSI installer [adds Java to the PATH](https://adoptium.net/installation/windows/) by default. Unzip EPUBCheck with Explorer's Extract All and its default folder, then open Command Prompt (type `cmd` in the Start menu; PowerShell does not expand `%USERPROFILE%`) and run:

```
java -jar "%USERPROFILE%\Downloads\epubcheck-5.4.0\epubcheck-5.4.0\epubcheck.jar" "%USERPROFILE%\Desktop\book.epub"
```

The folder name appears twice because the zip holds its own `epubcheck-5.4.0` folder, and Extract All puts it inside a new folder of the same name. If OneDrive backs up your Desktop, the book is in the Desktop folder inside your [OneDrive folder](https://support.microsoft.com/en-us/office/back-up-your-documents-pictures-and-desktop-folders-with-onedrive-d61a7930-a6fb-4b95-b28a-6552e77c3057), usually `%USERPROFILE%\OneDrive\Desktop`.

**Linux.** `apt-get install epubcheck` works, but it gives you an old version. Every current [Debian](https://tracker.debian.org/pkg/epubcheck) and [Ubuntu](https://packages.ubuntu.com/search?keywords=epubcheck&searchon=names&exact=1) release ships 4.2.6, from June 2021. Install Java with `sudo apt install default-jre-headless` (OpenJDK 21 on [Debian stable](https://packages.debian.org/stable/default-jre-headless)), fetch the current zip as the installation guide shows, and run it:

```
curl -SL https://github.com/w3c/epubcheck/releases/download/v5.4.0/epubcheck-5.4.0.zip -o epubcheck.zip
unzip epubcheck.zip
java -jar epubcheck-5.4.0/epubcheck.jar ~/book.epub
```

There is no updater: you upgrade by replacing the folder with a newer zip.

## Without a command line

The project's [apps and tools page](https://www.w3.org/publishing/epubcheck/docs/apps-and-tools/) lists programs that run EPUBCheck for you. Check which version each one runs: third parties make them.

- [pagina EPUB-Checker](https://www.pagina.gmbh/produkte/epub-checker/) for Windows, macOS and Linux: you drag the EPUB onto its window and it starts. Its latest release, [2.0.10](https://github.com/paginagmbh/EPUB-Checker/releases), runs EPUBCheck 5.1.0 from July 2023, not 5.4.0, and its page lists Java as a requirement.
- [epubcheck.net](https://epubcheck.net), a website you upload the book to (up to 4 GB). It doesn't say which version it runs.
- [epubcheck-standalone](https://jlarmstrongiv.github.io/epubcheck-standalone/), EPUBCheck compiled to JavaScript. Its [project page](https://github.com/jlarmstrongiv/epubcheck-standalone) says the book never leaves your device; the apps page calls it experimental.
- EPUBCheck plugins for Sigil and calibre, if you edit books in either.

## Reading the report

The project's [guide to running it](https://www.w3.org/publishing/epubcheck/docs/running/) takes apart a line like this one:

```
ERROR(RSC-001): ./book.epub(-1,-1): File "EPUB/missing.xhtml" could not be found.
```

First comes the severity, then the code in brackets, then the file, then the line and column (-1,-1 means no single place, as for a file that isn't there), then the message. The [messages reference](https://www.w3.org/publishing/epubcheck/docs/messages/) defines the five severities. A fatal error stops EPUBCheck from processing that content further. An error is "a failure to match an EPUB conformance requirement", and that is what stores reject. A warning is a deviation from recommended practice. Info and usage messages are notes, and usage notes stay hidden unless you add `-u`.

Add `-e` to see only errors and fatal errors. To keep a long report, send it to a file with `java -jar epubcheck.jar book.epub > report.txt 2>&1`; this works in Terminal and in Command Prompt. EPUBCheck exits with 1 if it finds an error and 0 if not, and `--failonwarnings` makes warnings count too, which matters if a script checks your books.

A long report rarely means many faults. The Tamil novel *Ponniyin Selvan*, a CC0 EPUB from [FreeTamilEbooks.com](https://freetamilebooks.com/) that sits in the test corpus of Readwyn, gets 2 fatal errors and 302 errors from EPUBCheck 5.4.0. They come from four faults: one template line, two unclosed `div` elements, a missing font and a bad link.

- 294 of the errors are one `RSC-005`, `element "center" not allowed here`, at line 13 of 293 chapters (one chapter has a second). One template made them all, and one search and replace across the chapters fixes them.
- The 2 fatal errors are `RSC-016`: in two chapters a `div` is never closed (`The element type "div" must be terminated by the matching end-tag`).
- Six `RSC-012` errors, "Fragment identifier is not defined", point the table of contents at anchors in one of those two chapters. The anchors are there, from line 151 on, but EPUBCheck stopped reading that chapter at the fatal error on line 144. Close the `div` and the six errors go, but seven new `RSC-005` lines appear: that chapter has seven more `center` elements, from line 320 on, that EPUBCheck never reached.
- Two `RSC-007` errors: the stylesheet loads a font that isn't in the book, and a link written `href="pandoc.org"`, without `https://`, is read as a file inside the book.

So fix the fatal errors first, then work through the rest by code, and run the check again after each round. To edit the files, unzip a copy of the book, change them in a text editor (or open the book in Sigil), and repack it as the [repair post](/blog/repair-corrupt-epub/#packaging-faults-and-how-to-repack) shows; `java -jar epubcheck.jar --mode exp folder/` checks the unzipped folder, and with `--save` added, EPUBCheck packs it into an EPUB itself if it finds no errors ([DAISY knowledge base](https://kb.daisy.org/publishing/docs/epub/validation/epubcheck.html)). A pass says nothing about the words: EPUBCheck's [introduction](https://www.w3.org/publishing/epubcheck/docs/getting-started/) says it won't catch typos or the wrong picture.

## Common codes and their fixes

EPUBCheck prints codes with a hyphen (`RSC-005`); the messages reference writes some of them with an underscore (`RSC_005`).

- **`RSC-016`** (fatal): the file isn't well-formed XHTML, usually a tag left open or closed in the wrong order. Go to the line and column it gives.
- **`RSC-005`**: the file breaks the schema, and the text after "Error while parsing file:" says how. An old HTML tag such as `center` becomes `<div class="center">` with `text-align: center` in the stylesheet.
- **`HTM-011`** "Entity is undeclared": usually `&nbsp;` or another HTML entity. XML [predefines](https://www.w3.org/TR/xml/#sec-predefined-ent) only `&amp;`, `&lt;`, `&gt;`, `&apos;` and `&quot;`, so write the number instead (`&#160;` for a non-breaking space).
- **`RSC-007`**, **`RSC-008`** and **`RSC-001`**: a referenced file is missing, or isn't listed in the manifest. A web link without `https://` causes `RSC-007` too. [Repairing a corrupt EPUB](/blog/repair-corrupt-epub/) covers the manifest fixes.
- **`RSC-012`**: a link to an `#anchor` that no element carries. Correct the `id` or the link, or fix a fatal error in the target file first.
- **`OPF-014`** "The property … should be declared in the OPF file": despite "should", this is an error. A page that runs a script, contains MathML or SVG, or uses a remote resource needs `scripted`, `mathml`, `svg` or `remote-resources` in the `properties` of its manifest item, which the [EPUB 3.3 specification](https://www.w3.org/TR/epub-33/) makes a MUST.
- **`RSC-006`**: the book loads something from the web that must be inside it. The specification lets only audio, video, fonts and data fetched by scripts stay outside; put images and stylesheets in the book.
- **`PKG-006`** and **`PKG-007`**: the `mimetype` file is missing, not first in the zip, or has the wrong content. Rezipping a book with an ordinary archiver causes it; repack as the repair post shows.
- **`NCX-001`**: the identifier in the old NCX table of contents differs from the book's identifier in the package file. Copy one into the other.

Three warnings turn up often. `PKG-010` is a space in a file name, `RSC-031` a web link that uses `http` instead of `https`, and `OPF-085` an identifier marked as a UUID that isn't a valid one. ([What is inside the ZIP](/blog/what-is-an-epub-file/#what-is-inside-the-zip) explains the package file, the manifest and the NCX.)

## Which stores ask for a pass

- **Apple Books:** "All EPUB books submitted to Apple Books must pass the most recent version of EPUBCheck," says its [publishing guide](https://itunespartner.apple.com/books/support/9-prepare-book). Today that means 5.4.0, not the 4.2.6 of `apt-get` or pagina's 5.1.0.
- **Google Play Books:** the [partner help](https://support.google.com/books/partner/answer/3316879?hl=en-GB) tells you to run EPUBCheck before uploading, and shows processing errors under the book's Content tab in Partner Centre.
- **Kobo:** its published [EPUB specification](https://github.com/kobolabs/epub-spec) says it runs incoming EPUB files through EPUBCheck 4.2.6. Not every flag fails the file, but a warning can still fail Kobo's content check if the book displays badly, and Kobo strongly recommends distributing only files that pass without flags.
- **IngramSpark:** its [EPUB guide](https://www.ingramspark.com/Portal/EPUBGuide) says an upload gives immediate on-screen errors if the file isn't compliant, and suggests a validator such as pagina's.
- **Amazon KDP:** its [EPUB help](https://kdp.amazon.com/en_US/help/topic/G200634390) doesn't mention EPUBCheck. It recommends checking the file in Kindle Previewer before you upload ([which file to upload to KDP](/blog/kindle-direct-publishing-file-formats/) covers that).
