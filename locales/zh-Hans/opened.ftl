## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = 正在打开图书
# The app cannot open a file while the review of an import is open.
opened-finish-review = 请先完成审阅，然后重新打开文件。
opened-no-pages = 文件没有页面。
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = 无法打开图书：其所在的书库已不存在。请选择其他图书。
# The reason is a sentence of the importer.
opened-add-failed = 无法添加图书。{ $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = 已添加到 { $name }。
