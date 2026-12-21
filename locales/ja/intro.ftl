## The first run and the introduction: crates/ryn-ui/src/intro/, and the boards
## FirstRunAccessibility.dc.html and Introduction.dc.html of design/quire/.

# The title of the first-run sheet, and its name for a screen reader.
intro-choices-title = { -brand-name }を使いやすくする
intro-choices-lead = 役に立つ項目をオンにしてください。変更はすぐに反映されます。
# The short line of each choice on the first-run sheet. The names are those of
# Settings › Accessibility.
intro-larger-text = アプリと本の文字を大きくします。
intro-easy-books = 本を読みやすいフォントと広い間隔で開きます。
intro-stronger-contrast = 輪郭と線を強くし、ページをハイコントラストにします。
# The line of "Stronger contrast" for a screen reader. Orca leaves out a description that
# is too like the name of the switch: it shares few words with "Stronger contrast".
intro-stronger-contrast-spoken = 輪郭と線をより太くし、ページの明暗をはっきりさせます。
# "Less motion": the reader has no page curl and no slides, and the 3D library uses fades
# instead of gliding. It does not mean "no fades".
intro-less-motion = ページのカールとスライドをなくし、3Dライブラリではフェードを使います。
intro-shapes = 読書ステータスとエラーを、形や言葉でも示します。
intro-same-choices = 設定 › アクセシビリティにも同じ項目があります。
# The quiet button left of "Next" on the first-run sheet. It keeps the choices, does not show
# the slides, and closes the first run, as "Skip" on a slide does. It is also its name for a
# screen reader, so it says what it skips.
intro-choices-skip = 紹介をスキップ
intro-next = 次へ
intro-back = 戻る
# The tooltips of "Back" and "Next" on a slide: the arrow key that does the same.
intro-back-tip = 戻る · ←
intro-next-tip = 次へ · →
# The tooltips of the last button of the last slide (intro-start-reading and
# intro-go-to-library): its label and the arrow key that does the same.
intro-start-reading-tip = 読み始める · →
intro-go-to-library-tip = ライブラリへ移動 · →
# The name of the sheet of the slides for a screen reader: "Readwyn introduction, 3 of 6".
intro-dialog = { -brand-name }の紹介、{ $place }
# The place of a slide: "3 of 6".
intro-place = { $total }枚中{ $place }枚目
# What a screen reader says after each change of slide: the sentence, then the place.
intro-spoken = { $sentence }{ $place }
# The default button on the last slide over a library with books
# (IntroductionStartReading.dc.html).
intro-start-reading = 読み始める
# The default button on the last slide over an empty library, where the welcome page shows
# (Introduction.dc.html, right).
intro-go-to-library = ライブラリへ移動
# The quiet button left of "Back" on each slide but the last. It closes the introduction and
# shows the library, as the last button and Escape do. A verb, as short as "Back".
intro-skip = スキップ
# The tooltip of "Skip", and its name for a screen reader.
intro-skip-tip = 紹介をスキップ

### The slides (the boards Introduction.dc.html and IntroductionSlides.dc.html). Each
### slide has a topic and one sentence.

intro-slide-search = 本を探す
intro-slide-search-sentence = 「検索」に入力して本を探すか、矢印キーで本から本へ移動できます。
intro-slide-book-menu = 本のページ
# “…” is the button of the page of a book that opens the menu More actions: the page draws
# it as an icon, without a label.
intro-slide-book-menu-sentence = 本のページでは、「読む」で本を開き、「…」ボタンで電子書籍リーダーに送信できます。
# The topic of the slide of the reader. "Read" is the verb, as in the other topics ("Find
# a book", "Go back"), not the past tense.
intro-slide-reader-text = 読む
# “Aa” is the button of the reader that opens the panel Text (reader-aa of reader.ftl).
intro-slide-reader-text-sentence = 矢印キーでページをめくり、「Aa」で文字を大きくできます。
intro-slide-go-back = 戻る
intro-slide-go-back-sentence = 本のタイトルが付いた戻るボタンで本を閉じ、「ライブラリ」ですべての本を表示できます。
intro-slide-sync-review = お使いの電子書籍リーダー
intro-slide-sync-review-sentence = 電子書籍リーダーを接続すると、{ -brand-name }が同期する前に各変更を確認できます。
intro-slide-start = 開始
intro-slide-start-sentence = 「本を追加」から始めるか、「calibreからインポート」でcalibreライブラリをコピーできます。

### The pictures of the slides: crops of the screens of the app. The words are the words
### of the controls of the app that the sentences name.

intro-picture-read = 読む
intro-picture-send = デバイスに送信
intro-picture-private = プライベートで読む
intro-picture-edit = 詳細を編集…
intro-picture-size = サイズ
# The size of the text in the picture of the Text panel.
intro-picture-points = 19 pt
intro-picture-library = ライブラリ
intro-picture-notebook = ノート
intro-picture-review = 変更を確認
# The rows of the review in the picture: changes that a sync makes, never a book that
# goes to the e-reader or leaves it.
intro-picture-add-highlight = 追加 · ハイライト
intro-picture-reading-place = 読んだ位置：34%
intro-picture-update-progress = 更新 · 進捗 18% → 22%
intro-picture-welcome = { -brand-name }へようこそ
intro-picture-add-books = 本を追加
# The short form of the files that "Add books" takes (library-welcome-add-line of
# library.ftl): files, never a folder.
intro-picture-add-books-line = EPUB、MOBI、AZW3、PDF、OEBのファイルと、CBZ、CB7、CBTのコミック。
intro-picture-import = calibreからインポート
intro-picture-import-line = calibreライブラリを一度だけコピーします。
