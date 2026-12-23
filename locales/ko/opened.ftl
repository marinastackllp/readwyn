## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = 책 여는 중
# The app cannot open a file while the review of an import is open.
opened-finish-review = 먼저 검토를 마친 다음 파일을 다시 여십시오.
opened-no-pages = 파일에 페이지가 없습니다.
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = 책을 열 수 없습니다. 이 책의 서재가 더 이상 없습니다. 다른 책을 선택하십시오.
# The reason is a sentence of the importer.
opened-add-failed = 책을 추가할 수 없습니다. { $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = { $name }에 추가했습니다.
