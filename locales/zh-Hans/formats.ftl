## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = EPUB 中没有 META-INF/container.xml。
formats-epub-no-package = META-INF/container.xml 没有指定包文件。
formats-epub-package-missing = 包文件 { $path } 不在 EPUB 中。
formats-epub-manifest-missing = 清单列出了 { $name }，但它不在 EPUB 中。
formats-epub-not-in-manifest = EPUB 中有 { $name }，但清单没有列出它。
formats-epub-link-missing = 目录中的一个链接指向 { $target }，但它不在 EPUB 中。
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
   *[other] 还有 { $shown } 个问题。
}

### A font file that the user adds to the reader.

formats-font-not-a-font = 此文件不是字体。{ -brand-name } 可读取 TrueType 和 OpenType 字体。请选择字体文件。
formats-font-damaged = 此字体文件已损坏。请选择其他字体文件。
formats-font-too-large = 此字体文件太大。请选择较小的字体文件。
formats-font-no-latin = 此字体没有拉丁字母，因此图书无法使用它。
formats-font-no-name = 此字体没有可用的名称。
