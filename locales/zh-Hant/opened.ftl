## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = 正在打開書籍
# The app cannot open a file while the review of an import is open.
opened-finish-review = 請先完成檢閱，然後再次打開檔案。
opened-no-pages = 此檔案沒有頁面。
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = 無法打開書籍：其所在的書庫已不存在。請選擇其他書籍。
# The reason is a sentence of the importer.
opened-add-failed = 無法加入書籍。{ $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = 已加入到 { $name }。
