## The messages of a Kindle: crates/ryn-kindle. The sheet of a sync, the facts of the
## device in Settings › Devices, and a toast show them (the boards Device*.dc.html and
## Sync*.dc.html of design/quire/).

### Collections of a classic Kindle.

# The title of the notice of a review with collection changes.
kindle-restart-title = 重新啟動 Kindle 以查看收藏集
kindle-restart-steps = 套用後，請退出 Kindle 並拔除連接線。在 Kindle 上，按 Home，然後按 Menu，選擇 Settings，再按一次 Menu，然後選擇 Restart。按電源按鈕不會載入收藏集。{ -brand-name } 會先備份舊的收藏集檔案。
# The toast after a sync that wrote collections.
kindle-restart-toast = 請重新啟動 Kindle 以查看收藏集。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collection-form = Kindle 檔案中有一個收藏集使用 { -brand-name } 不會變更的結構。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-collections-form = Kindle 的收藏集檔案使用 { -brand-name } 不會變更的結構。
kindle-collections-classic-only = 只有 Kindle 韌體 1 到 4 會將收藏集保留在檔案中。
kindle-collections-unreadable = 無法讀取 Kindle 的收藏集檔案：它不是一般檔案，或檔案太大。{ -brand-name } 會保留收藏集的原樣。
kindle-collections-book-missing = { $path }：書籍檔案不在 Kindle 上
# After the write, the app reads the collections file again, and the file does not show
# the new collections. The app puts the old file back.
kindle-collections-not-back = 重新讀取時沒有讀到這些收藏集，因此已放回舊檔案。請再次同步。

### What a Kindle lacks: the reason of each part of e-reader support.

kindle-lacks-model = Kindle 只在序號中標示型號，而 { -brand-name } 不讀取序號。
kindle-lacks-firmware = 這台 Kindle 不會將韌體版本寫入它的儲存空間。
kindle-lacks-status = Kindle 不會在 { -brand-name } 能透過 USB 存取的檔案中保留閱讀狀態。
kindle-lacks-rating = Kindle 不會在它的儲存空間中保留評分。
kindle-lacks-time = Kindle 不會在它的儲存空間中保留閱讀時間。
kindle-lacks-colours = Kindle 的螢光標記沒有 { -brand-name } 能讀取的顏色。螢光標記匯入後為黃色，而在 { -brand-name } 中設定的顏色會保留。
kindle-lacks-modern-colours = Kindle 從軟體 5.18.1 起會保留螢光標記的顏色。黃色、粉紅色、藍色和綠色的螢光標記匯入後會保留顏色。其他螢光標記匯入後為黃色，在 { -brand-name } 中設定的顏色會保留，而且不會有任何顏色傳送到 Kindle。
kindle-lacks-classic-highlights = Kindle 韌體 1 到 4 的註記檔案沒有關於如何加入記錄的公開說明，而且損毀的檔案會遺失 Kindle 自己的筆記。
kindle-lacks-classic-words = Kindle 韌體 1 到 4 沒有 Vocabulary Builder。
kindle-lacks-unknown = 這台 Kindle 還沒有打開過書籍，所以 { -brand-name } 無法判斷它保留哪些檔案。
kindle-lacks-modern-highlights = Kindle 韌體 5 在 MOBI 書籍中的位置沒有公開說明，而且 Kindle 會將自己的註記傳送到 Amazon。
kindle-lacks-modern-words = Kindle 的 Vocabulary Builder 沒有關於如何加入字詞的公開說明。
kindle-lacks-modern-collections = Kindle 韌體 5 及更新版本將收藏集保留在自己的資料庫中，USB 模式不會顯示該資料庫。
kindle-lacks-modern-progress = Kindle 韌體 5 在 MOBI 書籍中的上次閱讀位置沒有公開說明。
# A Kindle that connects over MTP (USB on Kindles of 2024 and later) and hides the folder
# system/ from the computer: firmware 5.16.3 and 5.17.1 and later.
kindle-mtp-lacks-firmware = 這台 Kindle 透過 USB（MTP）連接時會隱藏它的 system 資料夾，而韌體版本就在該資料夾中。
kindle-mtp-lacks-words = 這台 Kindle 透過 USB（MTP）連接時會隱藏它的 system 資料夾，而 Vocabulary Builder 就在該資料夾中。

### The reading position of a book on a classic Kindle.

kindle-book-not-there = 書籍檔案不在 Kindle 上。請再次傳送這本書。
kindle-no-position = Kindle 不會為此格式的書籍保留閱讀位置。
kindle-not-opened = Kindle 還沒有打開過這本書。請在 Kindle 上打開它一次。
kindle-file-unreadable = 無法讀取 Kindle 中這本書的檔案。{ -brand-name } 會保留它的原樣。
# "form" is the layout of the data in the file, not a form to fill in.
kindle-file-form = Kindle 中這本書的檔案使用 { -brand-name } 不會變更的結構。
kindle-position-unreadable = { $path }：無法讀取 Kindle 中這本書的檔案
# After the write, the app reads the file again, and the file does not show the new
# position. The app puts the old file back.
kindle-position-not-back = { $path }：重新讀取時沒有讀到新的閱讀位置；已放回舊檔案
