## A book file that the app opens from Finder or from a drop: crates/ryn-view/src/opened/
## and crates/ryn-ui/src/opened/.

# The status while the app opens the book.
opened-opening = 本を開いています
# The app cannot open a file while the review of an import is open.
opened-finish-review = インポートの確認を先に完了してから、もう一度ファイルを開いてください。
opened-no-pages = このファイルにはページがありません。
# The error of `readwyn-cli book open` for a book of a library that was deleted.
opened-library-gone = 本を開けませんでした。この本のライブラリはもうありません。別の本を選択してください。
# The reason is a sentence of the importer.
opened-add-failed = 本を追加できませんでした。{ $reason }
# The toast after the add: "Added to Fiction.". The name is the name of the library.
opened-added-to = { $name }に追加しました。
