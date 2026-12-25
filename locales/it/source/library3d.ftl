library3d-family-fiction = Fiction
library3d-family-speculative = Speculative
library3d-family-young-readers = Young readers
library3d-family-poetry-drama-comics = Poetry, drama & comics
library3d-family-nonfiction = Nonfiction
library3d-family-other = Other
library3d-genre-literary-fiction = Literary fiction
library3d-genre-historical-fiction = Historical fiction
library3d-genre-mystery-thriller = Mystery & thriller
library3d-genre-romance = Romance
library3d-genre-myth-legend = Myth & legend
library3d-genre-science-fiction = Science fiction
library3d-genre-fantasy = Fantasy
library3d-genre-horror = Horror
library3d-genre-young-adult = Young adult
library3d-genre-childrens = Children’s
library3d-genre-poetry = Poetry
library3d-genre-drama = Drama
library3d-genre-comics = Comics & graphic novels
library3d-genre-manga = Manga
library3d-genre-biography-memoir = Biography & memoir
library3d-genre-history = History
library3d-genre-science-technology = Science & technology
library3d-genre-mind-health = Mind & health
library3d-genre-philosophy-religion = Philosophy & religion
library3d-genre-society-politics = Society & politics
library3d-genre-business-money = Business & money
library3d-genre-arts-culture = Arts & culture
library3d-genre-travel-places = Travel & places
library3d-genre-home-food-hobbies = Home, food & hobbies
library3d-genre-reference-learning = Reference & learning
library3d-genre-other = Other
library3d-genre-path = { $family } › { $genre }

library3d-short-mystery-thriller = Mystery
library3d-short-myth-legend = Myth
library3d-short-comics = Comics
library3d-short-biography-memoir = Biography
library3d-short-science-technology = Science
library3d-short-philosophy-religion = Philosophy
library3d-short-society-politics = Society
library3d-short-business-money = Business
library3d-short-arts-culture = Arts
library3d-short-travel-places = Travel
library3d-short-home-food-hobbies = Home & hobbies
library3d-short-reference-learning = Reference
library3d-sign-reading-room = Reading room
library3d-directory = Directory
library3d-floor = { $floor ->
    [0] Ground floor
    [1] First floor
    [2] Second floor
    [3] Third floor
    [4] Fourth floor
    [5] Fifth floor
    [6] Sixth floor
    [7] Seventh floor
    [8] Eighth floor
    [9] Ninth floor
    [10] Tenth floor
   *[other] Floor { $floor }
}
library3d-directory-books = { $count ->
    [one] 1 book
   *[other] { $shown } books
}
library3d-directory-books-floors = { $books } · { $floors ->
    [2] two floors
    [3] three floors
    [4] four floors
    [5] five floors
    [6] six floors
    [7] seven floors
    [8] eight floors
    [9] nine floors
    [10] ten floors
   *[other] { $floors } floors
}
library3d-room = Room { $number }
library3d-rooms = Rooms { $span }
library3d-floor-reading-room = Reading room { $span }
library3d-floor-reading-rooms = Reading rooms { $span }
library3d-floor-rooms-reading-room = { $rooms } · reading room { $span }
library3d-floor-rooms-reading-rooms = { $rooms } · reading rooms { $span }
library3d-directory-reading-room = Reading room
library3d-directory-reading-rooms = Reading rooms

library3d-tier-nook = Reading nook
library3d-tier-home = Home library
library3d-tier-gallery = Gallery library
library3d-tier-hall = Grand hall
library3d-tier-grew = Your library has outgrown { $from ->
    [nook] the reading nook
    [home] the home library
    [gallery] the gallery library
   *[hall] the grand hall
}. Welcome to { $to ->
    [nook] your reading nook
    [home] your home library
    [gallery] the gallery library
   *[hall] the grand hall
}.
library3d-tier-shrank = Your library now fits in a smaller space. Welcome to { $to ->
    [nook] your reading nook
    [home] your home library
    [gallery] the gallery library
   *[hall] the grand hall
}.

library3d-enter = Enter the 3D library
library3d-enter-tip = Enter the 3D library: walk among your shelves · { $shortcut }
library3d-empty-tip = Add books to fill your library
library3d-enter-description = Opens the 3D library: walk through your books on their shelves.
library3d-books = { $count ->
    [one] 1 book
   *[other] { $shown } books
}
library3d-opening = Opening your library…
library3d-failed-title = The 3D library could not open
library3d-failed-renderer = The graphics of this computer could not draw it. Your books are all in the library.
library3d-failed-load = The books of this library could not be loaded. Your books are all in the library.
library3d-screen = 3D library
library3d-back = Back to the library
library3d-back-label = Library
library3d-entered = 3D library, { $tier }, { $books }. The arrow keys go from book to book and from shelf to shelf. L says where you are. Escape goes back to the library.
library3d-entered-card = 3D library, { $tier }, { $books }. A card shows over the library: Return or Escape closes it. Then the arrow keys go from book to book and from shelf to shelf, and Escape goes back to the library.
library3d-entered-question = 3D library, { $tier }, { $books }. A question shows over the library. { $question } Tab goes to its answers. Escape means { $answer }.
library3d-card-closed = The card is closed. Escape goes back to the library.
library3d-card-closed-next = The card is closed. Another card shows: Escape closes it.
library3d-card-closed-book = The card is closed. Escape puts the book back.
library3d-key-return = { $system ->
    [mac] Return
   *[other] Enter
}
library3d-key-esc = Esc

library3d-search = Search
library3d-show-controls = Show the controls
library3d-got-it = Got it
library3d-controls-title = Walk through your library
library3d-controls-walk = to walk
library3d-controls-look = Move the mouse to look
library3d-controls-take = Click a book to take it out
library3d-controls-search = to search
library3d-controls-note = The arrow keys go from book to book and from shelf to shelf, Page Up and Page Down from room to room, and L says where you are. Shift walks faster, Space jumps, C crouches, V stands on tiptoe, and Esc frees the pointer.
library3d-controls-again-before = Press
library3d-controls-again-after = to see this again
library3d-settings-moving = W A S D walk, Shift walks faster, and Space jumps. The arrow keys go from book to book and from shelf to shelf, and Page Up and Page Down from room to room. C crouches to the low shelves and V stands on tiptoe for the high ones, until you walk.

library3d-search-placeholder = Find a title, an author, or a series
library3d-search-hint = { $system ->
    [mac] Titles, authors and series · ↑ ↓ to move · Return to go to the book · Esc to close
   *[other] Titles, authors and series · ↑ ↓ to move · Enter to go to the book · Esc to close
}
library3d-put-back-hint = Esc or a movement key
library3d-details = Details
library3d-put-back = Put back
library3d-panel-name = { $title }, by { $authors }
library3d-row-series = Series
library3d-row-year = Year
library3d-row-pages = Pages
library3d-row-status = Status

library3d-walk-book = book
library3d-walk-shelf = shelf
library3d-walk-take-out = take out
library3d-walk-where = where am I
library3d-walk-library = library
library3d-place-run = Run { $number }
library3d-place-room = Room { $number }
library3d-place-upper-bay = upper bay { $letter }
library3d-place-bay = bay { $letter }
library3d-place-shelf = shelf { $number }
library3d-place-book = book { $number } of { $of }
library3d-by = , by { $authors }
library3d-spoken-place = { $place }: { $title }
library3d-spoken-place-by = { $place }: { $title }, by { $authors }
library3d-edge-top = Top shelf.
library3d-edge-bottom = Bottom shelf.
library3d-edge-shelf-end = End of the shelf.
library3d-edge-run-end = End of the run.
library3d-edge-room-end = End of the room.
library3d-edge-first-run = First run.
library3d-edge-first-room = First room.
library3d-edge-last-run = Last run.
library3d-edge-last-room = Last room.
library3d-edge-one-room = This library has one room.
library3d-arrival = { $place }: { $genres }
library3d-arrival-reading-room = { $place }: Reading room

library3d-tier-automatic = Automatic · { $tier }
library3d-tier-line = { $books } · Automatic gives the { $tier ->
    [nook] reading nook
    [home] home library
    [gallery] gallery library
   *[hall] grand hall
}
library3d-materials-ask = Download the wood, the plaster, and the furniture of your library? Until then, it shows plain surfaces.
library3d-materials-downloading = Downloading the materials · { $bytes }
library3d-materials-downloading-left = Downloading the materials · { $bytes } · { $left }
library3d-materials-not-now = Not now
library3d-materials-download = Download
library3d-materials-retry = Try again
library3d-materials-stop = Stop
