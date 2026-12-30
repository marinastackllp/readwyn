## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = The EPUB has no META-INF/container.xml.
formats-epub-no-package = META-INF/container.xml names no package file.
formats-epub-package-missing = The package file { $path } is not in the EPUB.
formats-epub-manifest-missing = The manifest lists { $name }, which is not in the EPUB.
formats-epub-not-in-manifest = The EPUB holds { $name }, which the manifest does not list.
formats-epub-link-missing = A link of the contents points to { $target }, which is not in the EPUB.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
    [one] And 1 more problem.
   *[other] And { $shown } more problems.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = This file is not a font. { -brand-name } reads TrueType and OpenType fonts. Choose a font file.
formats-font-damaged = This font file is damaged. Choose another font file.
formats-font-too-large = This font file is too large. Choose a smaller font file.
formats-font-no-latin = This font has no Latin letters, so a book cannot use it.
formats-font-no-name = This font has no usable name.
# The error of a step that reads the file of a book, for example Count words. The log has the
# words of the parser.
formats-book-does-not-read = { -brand-name } can’t read the file of this book. The file is damaged, or { -brand-name } does not support it. Add the book again from its original file.
# The same for a file that is not in the library, so the user cannot add it again.
formats-file-does-not-read = { -brand-name } can’t read this file. The file is damaged, or { -brand-name } does not support it.
