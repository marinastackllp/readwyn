## The messages of the readers of the book files: crates/ryn-formats. Clean up and
## the fonts of the reader show them (the boards Health*.dc.html and
## ReaderSettingsFonts*.dc.html of design/quire/).

### Why an EPUB is broken: a finding of Clean up.

formats-epub-no-container = EPUB에 META-INF/container.xml이 없습니다.
formats-epub-no-package = META-INF/container.xml에 패키지 파일이 지정되어 있지 않습니다.
formats-epub-package-missing = 패키지 파일 { $path }이(가) EPUB에 없습니다.
formats-epub-manifest-missing = 매니페스트에 나열된 { $name }이(가) EPUB에 없습니다.
formats-epub-not-in-manifest = EPUB에 있는 { $name }이(가) 매니페스트에 나열되어 있지 않습니다.
formats-epub-link-missing = 목차의 링크가 가리키는 { $target }이(가) EPUB에 없습니다.
# The last line of a long list of problems of one EPUB: "And 149,900 more problems."
formats-epub-more-problems = { $count ->
   *[other] 그 밖에 문제 { $shown }개가 더 있습니다.
}

### A font file that the user adds to the reader.

formats-font-not-a-font = 이 파일은 서체가 아닙니다. { -brand-name }은 TrueType 및 OpenType 서체를 읽습니다. 서체 파일을 선택하십시오.
formats-font-damaged = 이 서체 파일이 손상되었습니다. 다른 서체 파일을 선택하십시오.
formats-font-too-large = 이 서체 파일은 너무 큽니다. 더 작은 서체 파일을 선택하십시오.
formats-font-no-latin = 이 서체에는 라틴 문자가 없으므로 책에서 사용할 수 없습니다.
formats-font-no-name = 이 서체에는 사용할 수 있는 이름이 없습니다.
