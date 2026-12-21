## The 3D library: crates/ryn-ui/src/library3d/, crates/ryn-view/src/library3d/, the crate
## ryn-library3d, the genres of crates/ryn-api/src/library3d.rs, and the boards
## Library3d*.dc.html and LinuxLibrary3d.dc.html of design/quire/.

### The families and the genres of the shelves (crates/ryn-api/src/library3d.rs).

library3d-family-fiction = フィクション
library3d-family-speculative = 空想文学
library3d-family-young-readers = 若い読者向け
library3d-family-poetry-drama-comics = 詩、戯曲、コミック
library3d-family-nonfiction = ノンフィクション
library3d-family-other = その他
library3d-genre-literary-fiction = 純文学
library3d-genre-historical-fiction = 歴史小説
library3d-genre-mystery-thriller = ミステリーとスリラー
library3d-genre-romance = ロマンス
library3d-genre-myth-legend = 神話と伝説
library3d-genre-science-fiction = SF
library3d-genre-fantasy = ファンタジー
library3d-genre-horror = ホラー
library3d-genre-young-adult = ヤングアダルト
library3d-genre-childrens = 児童書
library3d-genre-poetry = 詩
library3d-genre-drama = 戯曲
library3d-genre-comics = コミックとグラフィックノベル
library3d-genre-manga = マンガ
library3d-genre-biography-memoir = 伝記と回想録
library3d-genre-history = 歴史
library3d-genre-science-technology = 科学と技術
library3d-genre-mind-health = 心と健康
library3d-genre-philosophy-religion = 哲学と宗教
library3d-genre-society-politics = 社会と政治
library3d-genre-business-money = ビジネスとマネー
library3d-genre-arts-culture = 芸術と文化
library3d-genre-travel-places = 旅行と地理
library3d-genre-home-food-hobbies = 暮らし、料理、趣味
library3d-genre-reference-learning = 参考書と学習
library3d-genre-other = その他
# The family and the genre, as the Details tab shows them: "Speculative › Science fiction".
library3d-genre-path = { $family } › { $genre }

### The signs and the directories of the rooms (crates/ryn-library3d/src/signs.rs and
### layout/hall.rs, the boards Library3dDirectory.dc.html and Library3dWalk.dc.html).

# The short names of the genres on a sign that is too small for the full names.
library3d-short-mystery-thriller = ミステリー
library3d-short-myth-legend = 神話
library3d-short-comics = コミック
library3d-short-biography-memoir = 伝記
library3d-short-science-technology = 科学
library3d-short-philosophy-religion = 哲学
library3d-short-society-politics = 社会
library3d-short-business-money = ビジネス
library3d-short-arts-culture = 芸術
library3d-short-travel-places = 旅行
library3d-short-home-food-hobbies = 暮らしと趣味
library3d-short-reference-learning = 参考書
# The sign of a reading room.
library3d-sign-reading-room = 閲覧室
# The title of the directory at the entrance of the grand hall.
library3d-directory = 館内案内
# The names of the floors.
library3d-floor = { $floor ->
    [0] 1階
    [1] 2階
    [2] 3階
    [3] 4階
    [4] 5階
    [5] 6階
    [6] 7階
    [7] 8階
    [8] 9階
    [9] 10階
    [10] 11階
   *[other] フロア{ $floor }
}
# The subtitle of the directory: "60,214 books · two floors". $shown is the count with a
# thousands separator.
library3d-directory-books = { $count ->
   *[other] { $shown }冊
}
library3d-directory-books-floors = { $books } · { $floors ->
   *[other] { $floors }フロア
}
# The rooms of a floor: "Room 3", "Rooms 1–4".
library3d-room = { $number }号室
library3d-rooms = { $span }号室
# The subtitle of the directory of a floor with its reading rooms.
library3d-floor-reading-room = 閲覧室{ $span }
library3d-floor-reading-rooms = 閲覧室{ $span }
library3d-floor-rooms-reading-room = { $rooms } · 閲覧室{ $span }
library3d-floor-rooms-reading-rooms = { $rooms } · 閲覧室{ $span }
# The line of the reading rooms in the directory at the entrance.
library3d-directory-reading-room = 閲覧室
library3d-directory-reading-rooms = 閲覧室

### The sizes of the 3D library (crates/ryn-library3d/src/tier.rs, the board
### Library3dTier.dc.html).

library3d-tier-nook = 読書コーナー
library3d-tier-home = 書斎
library3d-tier-gallery = ギャラリー図書館
library3d-tier-hall = 大ホール
# The message after the library changes its size. $from and $to are the ids of the sizes:
# nook, home, gallery, or hall.
library3d-tier-grew = ライブラリが{ $from ->
    [nook] 読書コーナー
    [home] 書斎
    [gallery] ギャラリー図書館
   *[hall] 大ホール
}に収まらなくなりました。{ $to ->
    [nook] 読書コーナー
    [home] 書斎
    [gallery] ギャラリー図書館
   *[hall] 大ホール
}へようこそ。
library3d-tier-shrank = ライブラリがより小さなスペースに収まるようになりました。{ $to ->
    [nook] 読書コーナー
    [home] 書斎
    [gallery] ギャラリー図書館
   *[hall] 大ホール
}へようこそ。

### The window of the 3D library: crates/ryn-view/src/library3d/ and
### crates/ryn-ui/src/library3d/.

# The entry button of the library: its name for a screen reader, and its tooltips.
library3d-enter = 3Dライブラリに入る
# "shortcut" is the keys of this system: "⇧⌘L" on macOS, "Ctrl+Shift+L" on Linux.
library3d-enter-tip = 3Dライブラリに入る：本棚の間を歩けます · { $shortcut }
library3d-empty-tip = 本を追加してライブラリを満たしましょう
# The description of the entry button for a screen reader.
library3d-enter-description = 3Dライブラリを開きます。本棚に並んだ本の間を歩けます。
# The count of the books of the library. "shown" is the count with a group separator.
library3d-books = { $count ->
   *[other] { $shown }冊
}
# The text over the first frame.
library3d-opening = ライブラリを開いています…
# The state "failed": the 3D library could not open (Library3dFailed.dc.html). The
# button is library3d-back.
library3d-failed-title = 3Dライブラリを開けませんでした
# The renderer could not draw the scene.
library3d-failed-renderer = このコンピューターのグラフィックスでは描画できませんでした。本はすべてライブラリにあります。
# The books of the visit did not load.
library3d-failed-load = このライブラリの本を読み込めませんでした。本はすべてライブラリにあります。
# The names of the view and of "‹ Library" for a screen reader.
library3d-screen = 3Dライブラリ
library3d-back = ライブラリに戻る
# The label of "‹ Library".
library3d-back-label = ライブラリ
# What a screen reader says when the 3D library opens. "tier" is a name of
# library3d-tier-*, and "books" is a text of library3d-books.
library3d-entered = 3Dライブラリ、{ $tier }、{ $books }。矢印キーで本から本へ、段から段へ移動します。Lキーで現在地を読み上げます。Escキーでライブラリに戻ります。
# The same when a card shows over the 3D library as it opens.
library3d-entered-card = 3Dライブラリ、{ $tier }、{ $books }。ライブラリの上にカードが表示されています。ReturnキーまたはEscキーで閉じます。その後は、矢印キーで本から本へ、段から段へ移動し、Escキーでライブラリに戻ります。
# What a screen reader says when a card of the 3D library closes.
library3d-card-closed = カードを閉じました。Escキーでライブラリに戻ります。
# The names of the keys on the key caps and for a screen reader. The key that takes out a
# book is "Return" on a Mac and has the name of ui-key-enter on Windows and Linux.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

### The top bar and the cards.

# The button of the top bar that opens the search.
library3d-search = 検索
library3d-show-controls = 操作方法を表示
library3d-got-it = OK
library3d-controls-title = ライブラリの中を歩く
# After the keys W A S D.
library3d-controls-walk = で歩く
library3d-controls-look = マウスを動かして見回す
library3d-controls-take = 本をクリックして取り出す
# After the key of the search.
library3d-controls-search = で検索
library3d-controls-note = 矢印キーで本から本へ、段から段へ、Page UpとPage Downで部屋から部屋へ移動し、Lキーで現在地を読み上げます。Shiftキーで速く歩き、Spaceキーでジャンプ、Cキーでかがみ、Vキーでつま先立ちになり、Escキーでポインターを解放します。
# The words before and after the key that shows the card again: "Press ? to see this again".
library3d-controls-again-before = もう一度表示するには
library3d-controls-again-after = を押してください
# The row "Moving" of Settings › 3D library.
library3d-settings-moving = W A S Dで歩き、Shiftキーで速く歩き、Spaceキーでジャンプします。矢印キーで本から本へ、段から段へ、Page UpとPage Downで部屋から部屋へ移動します。Cキーでかがんで低い段を、Vキーでつま先立ちで高い段を見られます。歩くと元の姿勢に戻ります。

### The search and the panel of a book.

library3d-search-placeholder = タイトル、著者、シリーズを検索
# The foot of the search. The key that goes to the chosen book is "Return" on a Mac and has
# the name of ui-key-enter on Windows and Linux.
library3d-search-hint = { $system ->
    [mac] タイトル、著者、シリーズ · ↑ ↓で移動 · Returnで本へ移動 · Escで閉じる
   *[other] タイトル、著者、シリーズ · ↑ ↓で移動 · Enterで本へ移動 · Escで閉じる
}
library3d-put-back-hint = Escまたは移動キー
# The button of the panel of a book that opens the book page of that book.
library3d-details = 詳細
library3d-put-back = 戻す
# The name of the panel for a screen reader: "Middlemarch, by George Eliot".
library3d-panel-name = { $title }、{ $authors }著
# The rows of the panel.
library3d-row-series = シリーズ
library3d-row-year = 出版年
library3d-row-pages = ページ数
library3d-row-status = ステータス

### The caption of the shelf navigation (the board Library3dKeyboard.dc.html).

# What the keys of the caption do.
library3d-walk-book = 本
library3d-walk-shelf = 段
library3d-walk-take-out = 取り出す
library3d-walk-where = 現在地
library3d-walk-library = ライブラリ
# The parts of a place: "Room 3 · Fiction · bay C · shelf 3 · book 12 of 40".
library3d-place-run = { $number }列目
library3d-place-room = { $number }号室
library3d-place-upper-bay = 上部の区画{ $letter }
library3d-place-bay = 区画{ $letter }
library3d-place-shelf = { $number }段目
library3d-place-book = { $of }冊中{ $number }冊目
# After the title in the caption: ", by Ulrich Kestrel".
library3d-by = 、{ $authors }著
# What a screen reader says for a book: the place with commas, then the title and the
# authors.
library3d-spoken-place = { $place }：{ $title }
library3d-spoken-place-by = { $place }：{ $title }、{ $authors }著
# The note of an edge that a move met.
library3d-edge-top = 最上段です。
library3d-edge-bottom = 最下段です。
library3d-edge-shelf-end = 段の端です。
library3d-edge-run-end = 列の端です。
library3d-edge-room-end = 部屋の端です。
library3d-edge-first-run = 最初の列です。
library3d-edge-first-room = 最初の部屋です。
library3d-edge-last-run = 最後の列です。
library3d-edge-last-room = 最後の部屋です。
library3d-edge-one-room = このライブラリには部屋が1つしかありません。
# What a screen reader says at the end of a glide to a place: "Room 3: Science fiction,
# Fantasy". "place" is a text of library3d-place-run or library3d-place-room.
library3d-arrival = { $place }：{ $genres }
library3d-arrival-reading-room = { $place }：閲覧室

### The size and the materials (Settings › 3D library and the boards
### Library3dDownload*.dc.html).

# The size that Automatic chooses: "Automatic · Home library".
library3d-tier-automatic = 自動 · { $tier }
# A chosen size that is larger: "1,204 books · Automatic gives the home library". "tier"
# is the id of the size that Automatic chooses: nook, home, gallery, or hall.
library3d-tier-line = { $books } · 自動では{ $tier ->
    [nook] 読書コーナー
    [home] 書斎
    [gallery] ギャラリー図書館
   *[hall] 大ホール
}になります
library3d-materials-ask = ライブラリの木材、しっくい、家具をダウンロードしますか？ダウンロードするまでは、表面が無地で表示されます。
# The progress: "Downloading the materials · 12 of 40 MB · about 2 min left".
library3d-materials-downloading = 素材をダウンロード中 · { $bytes }
library3d-materials-downloading-left = 素材をダウンロード中 · { $bytes } · { $left }
library3d-materials-not-now = 今はしない
library3d-materials-download = ダウンロード
library3d-materials-retry = 再試行
library3d-materials-stop = 停止
