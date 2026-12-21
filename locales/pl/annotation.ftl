## The colours of a highlight: crates/ryn-api/src/annotation.rs. The reader, the book page,
## the notebook, and the sync show them (the boards ReaderSelect.dc.html and
## BookHighlights.dc.html of design/quire/).

annotation-yellow = Żółty
annotation-pink = Różowy
annotation-blue = Niebieski
annotation-green = Zielony

## The page of a highlight (the notebook and the book page): printed, estimated, or only
## the percent.

annotation-page = str. { $page }
annotation-page-estimated = ~str. { $page }
annotation-percent-estimated = ~{ $percent }%
