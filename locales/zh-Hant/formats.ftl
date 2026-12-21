## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = 此 EPUB 沒有 META-INF/container.xml。
formats-epub-no-package = META-INF/container.xml 沒有指定套件檔案。
formats-epub-package-missing = 套件檔案 { $path } 不在 EPUB 中。
formats-epub-manifest-missing = 資訊清單列出了 { $name }，但它不在 EPUB 中。
formats-epub-not-in-manifest = EPUB 含有 { $name }，但資訊清單沒有列出它。
formats-epub-link-missing = 目錄中的一個連結指向 { $target }，但它不在 EPUB 中。
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
   *[other] 還有 { $shown } 個問題。
}

### A font file that the user adds to the reader.

formats-font-not-a-font = 此檔案不是字體。{ -brand-name } 可讀取 TrueType 和 OpenType 字體。請選擇字體檔案。
formats-font-damaged = 此字體檔案已損毀。請選擇其他字體檔案。
formats-font-too-large = 此字體檔案太大。請選擇較小的字體檔案。
formats-font-no-latin = 此字體沒有拉丁字母，所以書籍無法使用。
formats-font-no-name = 此字體沒有可用的名稱。
