## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = the file is damaged, or it is not a whole book
conversion-converter-failed = the converter failed on this file
conversion-damaged = the file is damaged
conversion-drm = the file has DRM
conversion-unsupported = the converter does not convert this kind of file
# A reason that a newer version of the app recorded.
conversion-other = the file did not convert
conversion-note-kf8-part-left-out = the KF8 part of the file did not convert: the MOBI 6 part was used
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document } is too large: its text after the limit is left out
conversion-note-document-too-complex = { $document } is too complex: its text after the limit is left out
conversion-note-book-too-complex = the book is too complex: the text of { $document } after the limit is left out
conversion-note-document-left-out = { $document } could not be read: it is left out
conversion-note-links-left-out = some links of page { $page } were left out
conversion-note-image-left-out = an image of page { $page } did not convert
conversion-note-image-mask-left-out = an image of page { $page } shows parts that the PDF hides
conversion-note-images-over-limit = { $count ->
    [one] { $count } image was over the limit and did not convert
   *[other] { $count } images were over the limit and did not convert
}
# A note that a newer version of the app recorded.
conversion-note-other = a part of the book did not convert
