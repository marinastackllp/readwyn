## The page reader of comics: crates/ryn-view/src/comic/, crates/ryn-ui/src/comic/, and
## the boards ComicReader*.dc.html of design/quire/.

### The top bar.

# The back button of a comic that is a file outside the library.
comic-library = ライブラリ
# The tooltips of the back button. "the book" is the book page of the comic in the
# library, not the comic itself.
comic-back-to-library = ライブラリに戻る
comic-back-to-book = 本に戻る
# The back button that has the title of the comic, for a screen reader.
comic-back-spoken = { $title }に戻る
# The tooltip of the zoom button: "Back to fit · ⌘0".
comic-back-to-fit = 合わせた表示に戻る · { $shortcut }
comic-fit-page = ページに合わせる
comic-fit-width = 幅に合わせる
# The pill of a comic that reads from right to left, and its text for a screen reader.
comic-right-to-left = 右から左
comic-right-to-left-spoken = このコミックは右から左に読みます
# The pill of private reading, and its text for a screen reader.
comic-private = プライベート読書 · 何も保存されません
comic-private-spoken = プライベート読書：何も保存されません

### The pages.

comic-page-cant-be-shown = このページは表示できません
# The buttons at the sides of the page, for a screen reader.
comic-next-page = 次のページ
comic-previous-page = 前のページ
# The place in the footer: "p. 12 of 180", "pp. 12–13 of 180".
comic-page = { $page }/{ $total }ページ
comic-pages = { $first }～{ $last }/{ $total }ページ
# A page of the comic for a screen reader: its number, and whether it is one picture across
# two pages. The place that the footer says gets the same words after it.
comic-page-spoken = { $page }ページ
comic-page-spread-spoken = { $page }ページ、見開き
comic-place-spread-spoken = { $place }、見開き
# The page area of the reader for a screen reader, after the title of the comic: the place,
# as the footer says it. "place" is "Page 5 of 12, 33%".
comic-page-area-spoken = { $place }。このページは画像です。
# The keys of the page, said as the comic opens and on F1. "bookmark" is the key that marks
# the page ("Ctrl+D"), "toolbar" the key back to the top bar ("Shift+Tab").
comic-keys-spoken = 右矢印キー、Page Down、Spaceキーで次のページへめくり、左矢印キーかPage Upで前のページに戻ります。上下の矢印キーで拡大したページを動かします。{ $bookmark }でページにブックマークを追加します。{ $toolbar }でツールバーに移動し、そこでEscキーを押すとページに戻ります。F1キーで、これらのキーをもう一度読み上げます。
# The same keys in a comic that reads from right to left: the left arrow goes on.
comic-keys-right-to-left-spoken = このコミックは右から左に読みます。左矢印キー、Page Down、Spaceキーで次のページへめくり、右矢印キーかPage Upで前のページに戻ります。上下の矢印キーで拡大したページを動かします。{ $bookmark }でページにブックマークを追加します。{ $toolbar }でツールバーに移動し、そこでEscキーを押すとページに戻ります。F1キーで、これらのキーをもう一度読み上げます。
# What a screen reader hears when a key turns past the last page or before the first page:
# nothing turns.
comic-end-of-book = 本の終わり
comic-start-of-book = 本の始め
# The time left in the footer: "1 h 5 min left". The time is a text of comic-time-*.
comic-time-left = 残り{ $time }
comic-time-minutes = { $minutes }分
comic-time-hours = { $hours }時間
comic-time-hours-minutes = { $hours }時間{ $minutes }分

### The bookmarks.

# The button of the top bar.
comic-bookmarks = ブックマーク
# The head of the panel.
comic-bookmarks-title = ブックマーク
# The tooltip of the close button of the panel.
comic-bookmarks-close = 閉じる
# A row of the list: "Page 12".
comic-bookmark-page = { $page }ページ
# After the title of the bookmark of the page on the screen.
comic-bookmark-this-page = このページ
# The tooltip of the remove button of a row.
comic-bookmark-remove = ブックマークを取り除く
# The line of the empty list.
comic-bookmarks-private = プライベート読書ではブックマークは保存されません。
comic-bookmarks-press = { $shortcut }を押すと、このページにブックマークを追加できます。

# The name that a screen reader, Voice Control, and Switch Control give the progress
# track of the footer: a slider whose steps turn the page.
comic-track = コミックの中の位置
