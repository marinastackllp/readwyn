## Why a file did not convert to EPUB 3, and what a conversion in part left out:
## crates/ryn-api/src/conversion.rs. Library health shows them as the detail of a book,
## and "Add books" shows a failure.

conversion-file-does-not-read = 파일이 손상되었거나 완전한 책이 아닙니다
conversion-converter-failed = 변환기가 이 파일을 처리하지 못했습니다
conversion-damaged = 파일이 손상되었습니다
conversion-drm = 파일에 DRM이 있습니다
conversion-unsupported = 변환기가 이 종류의 파일을 변환하지 않습니다
# A reason that a newer version of the app recorded.
conversion-other = 파일이 변환되지 않았습니다
conversion-note-kf8-part-left-out = 파일의 KF8 부분이 변환되지 않았습니다: MOBI 6 부분을 사용했습니다
# $document: the path of a document inside the book, for example OEBPS/chapter1.xhtml.
conversion-note-document-too-large = { $document }이(가) 너무 큽니다: 한도 이후의 텍스트를 제외했습니다
conversion-note-document-too-complex = { $document }이(가) 너무 복잡합니다: 한도 이후의 텍스트를 제외했습니다
conversion-note-book-too-complex = 책이 너무 복잡합니다: { $document }의 한도 이후 텍스트를 제외했습니다
conversion-note-links-left-out = { $page }페이지의 일부 링크를 제외했습니다
conversion-note-image-left-out = { $page }페이지의 이미지 하나가 변환되지 않았습니다
conversion-note-images-over-limit = { $count ->
   *[other] 이미지 { $count }개가 한도를 넘어 변환되지 않았습니다
}
# A note that a newer version of the app recorded.
conversion-note-other = 책의 일부가 변환되지 않았습니다
