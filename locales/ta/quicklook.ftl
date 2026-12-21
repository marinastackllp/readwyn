## The Quick Look preview of a book file in the Finder: crates/ryn-quicklook (the board
## QuickLook*.dc.html of design/quire/).

# The length of a book: "12 words", "About 316,000 words", or "24 pages".
quicklook-words = { $count ->
    [one] 1 சொல்
   *[other] { $shown } சொற்கள்
}
quicklook-about-words = சுமார் { $shown } சொற்கள்
quicklook-pages = { $count ->
    [one] 1 பக்கம்
   *[other] { $shown } பக்கங்கள்
}
# The names of the rows of the details.
quicklook-format = வடிவம்
quicklook-length = நீளம்
quicklook-language = மொழி
quicklook-publisher = பதிப்பகம்
