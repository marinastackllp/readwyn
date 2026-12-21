## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = このEPUBにはMETA-INF/container.xmlがありません。
formats-epub-no-package = META-INF/container.xmlにパッケージファイルが指定されていません。
formats-epub-package-missing = パッケージファイル{ $path }がEPUBにありません。
formats-epub-manifest-missing = マニフェストに記載された{ $name }がEPUBにありません。
formats-epub-not-in-manifest = EPUBに含まれる{ $name }がマニフェストに記載されていません。
formats-epub-link-missing = 目次のリンク先の{ $target }がEPUBにありません。
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
   *[other] ほかに{ $shown }件の問題があります。
}

### A font file that the user adds to the reader.

formats-font-not-a-font = このファイルはフォントではありません。{ -brand-name }で読み込めるのはTrueTypeとOpenTypeのフォントです。フォントファイルを選択してください。
formats-font-damaged = このフォントファイルは破損しています。別のフォントファイルを選択してください。
formats-font-too-large = このフォントファイルは大きすぎます。小さいフォントファイルを選択してください。
formats-font-no-latin = このフォントにはラテン文字がないため、本では使用できません。
formats-font-no-name = このフォントには使用できる名前がありません。
