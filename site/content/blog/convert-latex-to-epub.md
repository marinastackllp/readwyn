+++
title = "How to convert LaTeX to EPUB and keep the maths"
description = "Pandoc turns a .tex file into an EPUB 3 with its formulas as MathML. The command, the option that older versions need, and how to set the metadata and the cover."
date = 2026-11-27
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["maths", "conversion", "epub", "publishing"]
topic = "making"
order = 7
share = "mac-reader-maths"
share_alt = "A spread of a sample book in the Readwyn reader, with fractions, roots, a matrix, a sum and an integral set in the text"
reviewed = 2026-11-21
review_rounds = 8
go_live_at = "2026-11-27T13:00:00Z"
+++

Convert the file with [pandoc](https://pandoc.org/MANUAL.html) and tell it to write the formulas as MathML:

```
pandoc thesis.tex -o thesis.epub --mathml
```

Pandoc works out the formats from the file names: `.tex` is read as LaTeX, and `.epub` output is EPUB 3. The `--mathml` option turns each TeX formula into MathML, the markup that EPUB 3 uses for maths, so a reading app can draw the fraction or the integral at your font size and a screen reader can speak it. Amazon, Kobo and Apple all say that their readers draw it: Kindles from the sixth generation, Kobo e-readers and Apple Books.

The results below come from test files converted with pandoc 3.14 on 21 November 2026: a short document of the report class with two chapters, a fraction, the quadratic formula, a matrix, a sum, an integral, a macro, a citation and two figures.

## Why the option matters for your version

Pandoc has changed its mind about maths in EPUB twice, so run `pandoc --version` before anything else.

- **Before 2.19**, EPUB 3 output always used MathML.
- **From 2.19 (August 2022) to 3.10**, it didn't. The [release notes](https://pandoc.org/releases.html) for 2.19 explain that MathML was not widely supported by reading apps, and tell anyone who wants it to add `--mathml`.
- **From 3.11 (28 August 2026)**, MathML is the default again. The option has a new spelling, `--math-method=mathml`, and the manual lists the old `--mathml` as deprecated. The release notes say the old options still work, so the command above runs on old and new versions alike.

On 3.14 the bare command, without any maths option, wrote the same chapters as the command with `--mathml`. The old option still worked, with one line of warning: “Deprecated: --mathml. Use --math-method=mathml instead.”

Without MathML, a version between 2.19 and 3.10 writes maths as text. The manual describes this “plain” method: Unicode characters where it can, and plain TeX where it can't. Asked for it explicitly, 3.14 printed “Could not convert TeX math \frac{1}{2}, rendering as TeX” for each formula with a fraction, a root, a matrix or a sum with limits, and the book showed `$\frac{1}{2}$` in the sentence, dollar signs and all. Simpler formulas survived in Unicode: `\tuple{a,b,c}` became ⟨a, b, c⟩, and `\int_0^1 x^2\,dx` became ∫ with its limits as a subscript and a superscript.

## What the MathML looks like

Each formula became a `math` element holding a `semantics` element: the MathML, followed by the original TeX in an `annotation`. The test used `mfrac`, `msqrt`, `msup`, `msubsup`, `munderover` for the sum, `mtable` for the matrix, `mspace` and `annotation`. All of them are on the list of elements that [Amazon's guidelines](https://kindlegen.s3.amazonaws.com/AmazonKindlePublishingGuidelines.pdf) support (section 11.6); none of the five elements that Amazon doesn't support appeared.

## The other methods, and why they suit a website better

The manual lists four more ways to handle maths, and none of them keeps it as maths inside the book.

`--math-method=webtex` sends each formula to an outside service, CodeCogs by default, and puts the PNG that comes back into the book, so the conversion needs an internet connection. That gives you pictures of equations, which don't grow with the font size, and their alternative text is the TeX source, so a screen reader reads out `\frac{1}{2}`.

The `mathjax` and `katex` methods are made for web pages, where pandoc adds a script that draws the TeX in the browser. In an EPUB, 3.14 added no script, even when given a URL: the book held each formula as raw TeX, `\(\frac{1}{2}\)` with `mathjax` and `\frac{1}{2}` with `katex`, and that is what a reader sees. Adding a script by hand wouldn't help on many devices: Kobo's [specification for publishers](https://github.com/kobolabs/epub-spec#support-grid) marks JavaScript as unsupported on its e-ink readers and its desktop app. The fourth method, `gladtex`, wraps each formula in `<eq>` tags for a separate program, GladTeX, which turns them into SVG images in an HTML file. Nothing runs GladTeX on an EPUB: 3.14 wrote `<eq env="math">\frac{1}{2}</eq>` into the chapter, raw TeX inside a tag that isn't HTML.

## Your own macros

If your document defines its own commands with `\newcommand`, pandoc handles them. Its `latex_macros` extension reads each macro definition and applies it to all the maths, so the MathML contains the expanded formula. `pandoc --list-extensions=latex` prints `+latex_macros` when the extension is on, as it was in 3.14. The test defined `\tuple` as angle brackets around its argument, the manual's own example, and the MathML held the angle brackets.

## Chapters, numbers and references

Each `\chapter` became a file of its own in the EPUB, with its sections inside it, and pandoc added a title page with the title, the author and the date (`--epub-title-page=false` leaves it out). `--split-level=2` split at each `\section` as well. With `--number-sections`, the headings came out as “1 Fractions” and “1.1 Roots”, which helps when the text says “see Section 3.2”.

Equation numbers didn't survive. The display equation lost its number, and `\eqref{eq:quad}` became a link whose text was `[eq:quad]` and whose target wasn't anywhere in the book. Search the converted text for `[eq:` and rewrite those references.

Citations need `--citeproc`. Without it, `\cite{knuth1984}` vanished and left “As shown by .” in the sentence. With `--citeproc --bibliography=refs.bib` it became “(Knuth 1984)”, and the reference list was added to the end of the last chapter without a heading. Adding `-M reference-section-title=References` gave the list its own chapter, “References”.

## Title, author, language and cover

Pandoc took the title, the author and the date from `\title`, `\author` and `\date`. The language comes from the `lang` field, and without one pandoc falls back to the computer's locale: in a shell with the locale `C.UTF-8`, the test book's language came out as “C”, which isn't a language at all. Pandoc also gives the book a random UUID as its identifier.

Put the rest in a YAML file:

```
lang: en-GB
identifier:
- scheme: ISBN-13
  text: 'urn:isbn:9780000000000'
rights: CC BY 4.0
```

and pass it with `--metadata-file`, which the manual says works with every input format. Leave the title and the author in the `.tex` file. The manual says that metadata the document sets itself wins over this file, and the run agreed: a `title` in the YAML file lost to `\title`, and a `creator` in it was added as a second author beside the one from `\author`. To replace the title for the EPUB alone, use `-M title="..."`, which won over `\title`. The [EPUB metadata section](https://pandoc.org/MANUAL.html#epub-metadata) of the manual lists the other fields it recognises, among them `subject`, `description`, `belongs-to-collection` for a series, and the accessibility fields. Pandoc reads the text values in that file as Markdown, so a pair of asterisks, or a pair of underscores around a word, disappears from the book's metadata (on the title page, it becomes italics).

Add the cover with `--epub-cover-image`. The manual recommends an image under 1,000 pixels in width and height; stores ask for other sizes ([ebook cover sizes](/blog/ebook-cover-size/)). The full command becomes:

```
pandoc thesis.tex -o thesis.epub --mathml \
  --metadata-file=book.yaml --epub-cover-image=cover.jpg \
  --number-sections --citeproc --bibliography=refs.bib \
  -M reference-section-title=References
```

## What to check in the result

Pandoc's manual warns that a conversion from a format richer than its own Markdown can be expected to lose something, and LaTeX is such a format. It keeps the structure of a document, not details such as margins, and complex tables may not fit its model. Page through the book with that in mind.

Figures need a look of their own. EPUB 3.3 lists GIF, JPEG, PNG, SVG and WebP as its [core image types](https://www.w3.org/TR/epub-33/#sec-core-media-types), and PDF isn't one of them. Pandoc 3.14 copied a PDF figure into the book anyway, as an `<embed>` with the media type `application/octet-stream`, and printed no warning, so export each PDF figure as SVG or PNG and point `\includegraphics` at that file before you convert. A PNG figure became an ordinary image with its caption. Pandoc looks for images in the working directory. To search other folders as well, give them to `--resource-path`, for example `--resource-path=.:figures`. An image that pandoc can't find gives the warning “Could not fetch resource”. The file stays out of the book, but the chapter keeps an empty figure that points to it.

To confirm that the maths went in as MathML, look in the package file. EPUB 3.3 requires the `mathml` property on each chapter that contains it, so this prints a line for each one:

```
unzip -p thesis.epub '*.opf' | grep -o 'properties="[^"]*mathml[^"]*"'
```

For the test book it printed `properties="mathml"` once for each chapter, and nothing for the book made with the plain method. No output means the formulas are text or pictures. Then run the book through [EPUBCheck](/blog/check-epub-with-epubcheck/) and open it on the device you're writing for. Amazon converts an EPUB that you [send to a Kindle](/blog/send-epub-to-kindle/).
