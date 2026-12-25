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
library3d-genre-path = { $family } › { $genre }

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
library3d-sign-reading-room = 閲覧室
library3d-directory = 館内案内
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
library3d-directory-books = { $count ->
   *[other] { $shown }冊
}
library3d-directory-books-floors = { $books } · { $floors ->
   *[other] { $floors }フロア
}
library3d-room = { $number }号室
library3d-rooms = { $span }号室
library3d-floor-reading-room = 閲覧室{ $span }
library3d-floor-reading-rooms = 閲覧室{ $span }
library3d-floor-rooms-reading-room = { $rooms } · 閲覧室{ $span }
library3d-floor-rooms-reading-rooms = { $rooms } · 閲覧室{ $span }
library3d-directory-reading-room = 閲覧室
library3d-directory-reading-rooms = 閲覧室

library3d-tier-nook = 読書コーナー
library3d-tier-home = 書斎
library3d-tier-gallery = ギャラリー図書館
library3d-tier-hall = 大ホール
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

library3d-enter = 3Dライブラリに入る
library3d-enter-tip = 3Dライブラリに入る：本棚の間を歩けます · { $shortcut }
library3d-empty-tip = 本を追加してライブラリを満たしましょう
library3d-enter-description = 3Dライブラリを開きます。本棚に並んだ本の間を歩けます。
library3d-books = { $count ->
   *[other] { $shown }冊
}
library3d-opening = ライブラリを開いています…
library3d-failed-title = 3Dライブラリを開けませんでした
library3d-failed-renderer = このコンピューターのグラフィックスでは描画できませんでした。本はすべてライブラリにあります。
library3d-failed-load = このライブラリの本を読み込めませんでした。本はすべてライブラリにあります。
library3d-screen = 3Dライブラリ
library3d-back = ライブラリに戻る
library3d-back-label = ライブラリ
library3d-entered = 3Dライブラリ、{ $tier }、{ $books }。矢印キーで本から本へ、段から段へ移動します。Lキーで現在地を読み上げます。Escキーでライブラリに戻ります。
library3d-entered-card = 3Dライブラリ、{ $tier }、{ $books }。ライブラリの上にカードが表示されています。ReturnキーまたはEscキーで閉じます。その後は、矢印キーで本から本へ、段から段へ移動し、Escキーでライブラリに戻ります。
library3d-entered-question = 3Dライブラリ、{ $tier }、{ $books }。ライブラリの上に質問が表示されています。{ $question }Tabキーで回答に移動します。Escキーは{ $answer }を意味します。
library3d-card-closed = カードを閉じました。Escキーでライブラリに戻ります。
library3d-card-closed-next = カードを閉じました。別のカードが表示されています。Escキーで閉じます。
library3d-card-closed-book = カードを閉じました。Escキーで本を戻します。
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = 検索
library3d-show-controls = 操作方法を表示
library3d-got-it = OK
library3d-controls-title = ライブラリの中を歩く
library3d-controls-walk = で歩く
library3d-controls-look = マウスを動かして見回す
library3d-controls-take = 本をクリックして取り出す
library3d-controls-search = で検索
library3d-controls-note = 矢印キーで本から本へ、段から段へ、Page UpとPage Downで部屋から部屋へ移動し、Lキーで現在地を読み上げます。Shiftキーで速く歩き、Spaceキーでジャンプ、Cキーでかがみ、Vキーでつま先立ちになり、Escキーでポインターを解放します。
library3d-controls-again-before = もう一度表示するには
library3d-controls-again-after = を押してください
library3d-settings-moving = W A S Dで歩き、Shiftキーで速く歩き、Spaceキーでジャンプします。矢印キーで本から本へ、段から段へ、Page UpとPage Downで部屋から部屋へ移動します。Cキーでかがんで低い段を、Vキーでつま先立ちで高い段を見られます。歩くと元の姿勢に戻ります。

library3d-search-placeholder = タイトル、著者、シリーズを検索
library3d-search-hint = { $system ->
    [mac] タイトル、著者、シリーズ · ↑ ↓で移動 · Returnで本へ移動 · Escで閉じる
   *[other] タイトル、著者、シリーズ · ↑ ↓で移動 · Enterで本へ移動 · Escで閉じる
}
library3d-put-back-hint = Escまたは移動キー
library3d-details = 詳細
library3d-put-back = 戻す
library3d-panel-name = { $title }、{ $authors }著
library3d-row-series = シリーズ
library3d-row-year = 出版年
library3d-row-pages = ページ数
library3d-row-status = ステータス

library3d-walk-book = 本
library3d-walk-shelf = 段
library3d-walk-take-out = 取り出す
library3d-walk-where = 現在地
library3d-walk-library = ライブラリ
library3d-place-run = { $number }列目
library3d-place-room = { $number }号室
library3d-place-upper-bay = 上部の区画{ $letter }
library3d-place-bay = 区画{ $letter }
library3d-place-shelf = { $number }段目
library3d-place-book = { $of }冊中{ $number }冊目
library3d-by = 、{ $authors }著
library3d-spoken-place = { $place }：{ $title }
library3d-spoken-place-by = { $place }：{ $title }、{ $authors }著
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
library3d-arrival = { $place }：{ $genres }
library3d-arrival-reading-room = { $place }：閲覧室

library3d-tier-automatic = 自動 · { $tier }
library3d-tier-line = { $books } · 自動では{ $tier ->
    [nook] 読書コーナー
    [home] 書斎
    [gallery] ギャラリー図書館
   *[hall] 大ホール
}になります
library3d-materials-ask = ライブラリの木材、しっくい、家具をダウンロードしますか？ダウンロードするまでは、表面が無地で表示されます。
library3d-materials-downloading = 素材をダウンロード中 · { $bytes }
library3d-materials-downloading-left = 素材をダウンロード中 · { $bytes } · { $left }
library3d-materials-not-now = 今はしない
library3d-materials-download = ダウンロード
library3d-materials-retry = 再試行
library3d-materials-stop = 停止
