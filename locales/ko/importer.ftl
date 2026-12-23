## The warnings of an import from calibre: crates/ryn-importer. The report of the import
## shows them (the boards Import*.dc.html of design/quire/). Each warning about a book starts
## with the title of the book and its number in calibre: "Middlemarch (12): …". A warning
## about the whole library names the table or the column of the calibre database.

importer-format-skipped = { $title } ({ $id }): { $format } 형식은 지원되지 않아 건너뛰었습니다
importer-file-outside = { $title } ({ $id }): { $path } 파일이 calibre 서재 밖에 있어 건너뛰었습니다
importer-file-missing = { $title } ({ $id }): { $path } 파일이 없습니다
# The book has two files of formats that Readwyn reads as one (for example a MOBI and an
# AZW3), and Readwyn keeps one file of each format. $file is the file that the import
# skipped, and $kept is the file that the book keeps.
importer-format-same = { $title } ({ $id }): { $file } 파일을 건너뛰었습니다. 이 책은 형식마다 파일을 하나씩 보관하며, 이 형식의 파일은 { $kept }입니다
importer-file-repeated = { $title } ({ $id }): { $path } 파일이 이 책의 다른 형식과 같은 파일이어서 건너뛰었습니다
importer-file-not-a-book = { $title } ({ $id }): { $path } 파일이 { $format } 책이 아니어서 건너뛰었습니다
importer-cover-skipped = { $why ->
    [not-image] { $title } ({ $id }): cover.jpg 파일이 이미지가 아닙니다
    [too-large] { $title } ({ $id }): cover.jpg 파일이 { $size } MB보다 커서 건너뛰었습니다
    [outside] { $title } ({ $id }): cover.jpg 파일이 calibre 서재 밖에 있어 건너뛰었습니다
    [not-a-file] { $title } ({ $id }): cover.jpg 항목이 파일이 아니어서 건너뛰었습니다
   *[missing] { $title } ({ $id }): cover.jpg 파일이 없습니다
}
# The book is on more than one Goodreads shelf that is a reading status ("read",
# "currently-reading"), and a book can be on only one. $shelves lists these shelves, and
# $kept is the status that the import kept.
importer-exclusive-shelves = { $title } ({ $id }): 배타적 책장이 여러 개입니다({ $shelves }). { $kept }만 유지했습니다
importer-review-skipped = { $title } ({ $id }): Goodreads 리뷰가 { $size } MB보다 커서 건너뛰었습니다
importer-description-cut = { $title } ({ $id }): 설명이 { $size } MB보다 길어서 잘랐습니다
importer-description-skipped = { $title } ({ $id }): 설명을 읽을 수 없어서 건너뛰었습니다
importer-column-value-skipped = { $title } ({ $id }): 사용자 지정 열 { $column }의 값이 너무 커서 건너뛰었습니다
importer-shelves-cut = { $title } ({ $id }): 이 책은 Goodreads 책장 { $count }개에 있으며, 처음 { $kept }개만 유지했습니다
importer-book-number-changed = { $title } ({ $id }): calibre의 번호가 범위를 벗어나므로, 이 책에 { $number }번을 지정합니다
# The last warning of a book with more warnings than the report shows.
importer-more-warnings = { $count ->
   *[other] { $title } ({ $id }): 이 책에 대한 경고 { $count }개가 더 있으나 표시하지 않습니다
}
importer-table-skipped = calibre 데이터베이스의 { $table } 테이블을 읽을 수 없으므로, 이 테이블 없이 가져오기를 계속합니다
importer-column-skipped = calibre 데이터베이스의 사용자 지정 열 { $column }을(를) 읽을 수 없으므로, 이 열 없이 가져오기를 계속합니다
# A column that the calibre database computes from an expression (a generated column): the import reads no such column.
importer-column-computed = calibre 데이터베이스의 { $table } 테이블에 있는 { $column } 열은 값을 계산하므로, 이 열 없이 가져오기를 계속합니다
# The error of a scan or an import: calibre or the computer stopped while calibre changed its
# database, and only calibre can end that change.
importer-library-unfinished = calibre가 변경 도중에 중단되어 calibre 서재를 읽지 못했습니다. calibre에서 서재를 연 다음 다시 시도하십시오.
