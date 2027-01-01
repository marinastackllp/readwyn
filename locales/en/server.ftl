## The server and the other devices: crates/ryn-api/src/server.rs. Settings › Other
## devices, the switcher of the libraries, and the pairing show them (the boards
## SettingsMacs*.dc.html, SettingsRemote*.dc.html, Pair*.dc.html, and
## LibrarySwitcherRemote.dc.html of design/quire/).

### The levels of access.

server-level-guest = Guest
server-level-read = Read
server-level-admin = Admin
# One line of what a device with the level can do, in the level menu.
server-level-guest-summary = Read books. Nothing is saved; every book opens privately.
server-level-read-summary = Also keep progress, highlights, notes and My Words, keep books offline and sync an e-reader.
server-level-admin-summary = Everything, also adding and removing books, editing details, libraries and these settings.
# What a screen reader hears of the level Read in the level menu: a sentence that stands
# alone. The menu opens on the chosen level, so the reader can hear Read first.
server-level-read-summary-spoken = Read books, and keep progress, highlights, notes and My Words, keep books offline and sync an e-reader.
# The warning under the level Admin in the level menu.
server-level-admin-caution = Only for a device you own. It can delete books and libraries for every device.
# The level as access: "Read access". The level is a name of server-level-*. The text is
# never alone: it is always inside a sentence of another message (server-ask-for,
# server-has-access-already, and others), so it can start with a small letter.
server-access = { $level } access
# The action that asks the server for the next level: "Ask for Read access…". The access is
# the text of server-access.
server-ask-for = Ask for { $access }…
# The same action with the name of the other computer: "Ask Sid’s iMac for Admin access…".
# The access is the text of server-access.
server-ask-name-for = Ask { $name } for { $access }…
# What this computer can do with the level on the other computer, under "Your access".
server-your-access-guest = Read every book privately. Nothing is saved.
server-your-access-read = Read, keep your place, highlight, keep books offline and sync an e-reader.
server-your-access-admin = Everything, also adding and removing books, editing details, libraries and the settings of the server.

### The state of the server.

# The stored key of the server does not parse: a newer version stored it, or it is damaged.
# The server keeps the key and does not make another, so other devices cannot connect.
server-key-unreadable = { -brand-name } can’t read the stored key of this server, so other devices can’t connect. A newer version of { -brand-name } may have stored it, or the key is damaged. { -brand-name } keeps the key as it is.
# The secret store of the system (a locked Keychain or a click on Deny on macOS, no Secret Service
# on Linux) did not give or keep the key of the server, so other devices cannot connect. $reason is
# one or more whole sentences: core-secret-store-failed, core-secret-not-decrypted (with the button
# "Reset…"), or the message of a fault of the disk.
server-key-not-stored = { -brand-name } can’t read or store the key of this server, so other devices can’t connect. { $reason }
# The error of "Reset" of the stored key of the server when the key reads now (another
# process stored a good key since the user saw the message). The reset changes nothing.
server-key-reset-reads = { -brand-name } can read the stored key of this server now, so it doesn’t make a new key.
server-devices-connected = { $count ->
    [0] No devices connected
    [one] 1 device connected
   *[other] { $count } devices connected
}
# The parts after the number of devices in the status line: "2 devices connected · 1 asks
# to connect".
server-requests = { $count ->
    [one] 1 asks to connect
   *[other] { $count } ask to connect
}
server-access-requests = { $count ->
    [one] 1 asks for more access
   *[other] { $count } ask for more access
}
# The same parts for a screen reader, with the noun: the drawn "1 asks to connect" named
# nobody that asks.
server-requests-spoken = { $count ->
    [one] 1 device asks to connect
   *[other] { $count } devices ask to connect
}
server-access-requests-spoken = { $count ->
    [one] 1 device asks for more access
   *[other] { $count } devices ask for more access
}
# A part of the status line for a screen reader, as a sentence: "1 device asks to connect."
server-part-spoken = { $part }.
# The menu "Network".
server-listen-this-mac = { $system ->
    [mac] This Mac only
   *[other] This computer only
}
server-listen-all = All networks
# The warning under "Network" while other computers can reach the server.
server-listen-warning-all = { $system ->
    [mac] Anything on your networks can reach this Mac. Only paired devices can open the libraries.
   *[other] Anything on your networks can reach this computer. Only paired devices can open the libraries.
}
server-listen-warning-network = { $system ->
    [mac] Anything on your { $network } can reach this Mac. Only paired devices can open the libraries.
   *[other] Anything on your { $network } can reach this computer. Only paired devices can open the libraries.
}
server-listen-warning-address = { $system ->
    [mac] Anything on the network of { $address } can reach this Mac. Only paired devices can open the libraries.
   *[other] Anything on the network of { $address } can reach this computer. Only paired devices can open the libraries.
}

### Pairing.

server-too-many-wrong-codes = Too many wrong codes. Make a new code.
# The check of a pairing number before Allow.
server-same-number = Allow only if { $name } shows the same number.
# The line under the message of a connection that this computer closed before it sent
# anything.
server-sent-nothing = { -brand-name } closed the connection and sent nothing to it.
# The heading of the code entry.
server-pair-title-headless = Type the code that { $name } gives
server-pair-title = Type the code that { $name } shows
# Where the owner of the other server finds the pairing code. A server without a display
# shows the command "ryn-server code" after the text.
server-pair-hint-headless = On { $name }, run
server-pair-hint = On { $name }: Settings › Other devices › Pair a device…

### The books and the changes on this computer.

server-offline-books = { $count ->
    [0] { $system ->
        [mac] No books kept on this Mac
       *[other] No books kept on this computer
    }
    [one] { $system ->
        [mac] 1 book kept on this Mac · { $size }
       *[other] 1 book kept on this computer · { $size }
    }
   *[other] { $system ->
        [mac] { $count } books kept on this Mac · { $size }
       *[other] { $count } books kept on this computer · { $size }
    }
}
# A size: "12 KB", "0.9 MB", "1.1 GB".
server-size-kb = { $value } KB
server-size-mb = { $value } MB
server-size-gb = { $value } GB
# The changes that wait for another computer: "Progress in 1 book and 3 highlights go to
# Sid’s iMac when it is back." Each part is one item of the list.
server-pending-books = { $count ->
    [one] Progress in 1 book
   *[other] Progress in { $count } books
}
server-pending-highlights = { $count ->
    [one] 1 highlight
   *[other] { $count } highlights
}
server-pending-bookmarks = { $count ->
    [one] 1 bookmark
   *[other] { $count } bookmarks
}
server-pending-words = { $count ->
    [one] 1 saved word
   *[other] { $count } saved words
}
# The last item of a list after the others: "1 highlight, 2 bookmarks and 3 saved words".
server-list-and = { $rest } and { $last }
# The sentence with the list. "Progress" and one item take "goes"; a list or a plural
# takes "go".
server-pending-one = { $list } goes to { $name } when it is back.
server-pending-many = { $list } go to { $name } when it is back.
# The error toast after the changes that waited for another computer went, and that
# computer refused the changes of some books for good (LibraryOfflineRefused.dc.html). The
# books load again from it. `$title` is the first book, `$more` the count of the other
# books, and `$name` the other computer: "Sid’s iMac did not take your offline changes to
# Middlemarch and 1 more book. They show what Sid’s iMac has."
server-offline-refused = { $more ->
    [0] { $name } did not take your offline changes to { $title }. It shows what { $name } has.
    [one] { $name } did not take your offline changes to { $title } and 1 more book. They show what { $name } has.
   *[other] { $name } did not take your offline changes to { $title } and { $more } more books. They show what { $name } has.
}
# The same toast when no refused book has a known title: "Sid’s iMac did not take your
# offline changes to 2 books. They show what Sid’s iMac has."
server-offline-refused-untitled = { $count ->
    [one] { $name } did not take your offline changes to 1 book. It shows what { $name } has.
   *[other] { $name } did not take your offline changes to { $count } books. They show what { $name } has.
}

# The toast of a note that the user wrote offline and that the other computer refused, because the
# book is gone there or because this device is a guest now. The note itself is below this text, and
# the buttons "Copy" and "Dismiss" are beside it. `$name` is the other computer, `$title` the book.
server-note-refused = { $name } did not take the note that you wrote offline in { $title }. It stays here until you copy or dismiss it.
# The same toast for more than one note, or for one note of a book without a known title.
server-notes-refused = { $count ->
    [one] { $name } did not take 1 note that you wrote offline. It stays here until you copy or dismiss it.
   *[other] { $name } did not take { $count } notes that you wrote offline. They stay here until you copy or dismiss them.
}
# The button of this toast. It copies the notes with the words of their highlights.
server-note-refused-copy = Copy

### The state of the connection: crates/ryn-view/src/server/ and crates/ryn-ui/src/server/.

# The name of the library of this computer in the switcher.
server-this-mac = { $system ->
    [mac] This Mac
   *[other] This computer
}
# The toast of a book that is not available offline.
server-not-offline = { $title } is not available offline. It opens when its library is back.
# The same toast for a book without a known title.
server-not-offline-untitled = This book is not available offline. It opens when its library is back.
# The button of a request to the other Mac while the request waits.
server-waiting-for = Waiting for { $name }…
# The error of Try Again.
server-cant-reach = Can’t reach { $name }. Check that { $name } is on, then try again.
# The status while the app connects again.
server-connecting = Connecting

### The messages of Readwyn server: crates/ryn-server. A message that the server sends to
### another device names that device "this Mac", and has no $system: the device words it
### for its own system (ryn_api::system::of_this_device). That finds only the English
### words, so a translation says "this device". A message about the computer of
### the server, or about a computer that the server does not know, chooses by $system: the
### system of the server.

# The name of this device if the system gives no name.
server-fallback-name = { $system ->
    [mac] This Mac
   *[other] This computer
}
# A network of "Network" in Settings › Other devices.
server-network-wifi = Wi-Fi
server-network-ethernet = Ethernet
server-libraries-held = { $system ->
    [mac] Another copy of { -brand-name } is using the libraries of this Mac.
   *[other] Another copy of { -brand-name } is using the libraries of this computer.
}
# Settings › Other devices, under the switch of the server. $port is the port for devices.
server-cannot-listen = { -brand-name } server cannot use the port { $port }. Close the program that uses it, or choose another port.
# Settings › Reader apps. $port is the port of the catalogue.
server-catalogue-cannot-listen = The catalogue cannot use the port { $port }. Close the program that uses it, or choose another port.
# The command line cannot start: another user can have made the folder of the socket. The
# folder and the check that failed go to the log.
server-socket-folder-not-private = A folder that { -brand-name } needs is open to another user of this computer. Restart this computer.
server-turn-on-to-connect = Turn on { -brand-name } server to let other devices connect.
# “Pair a device…” while sharing pauses: no device can reach the server on this network. “Share
# on this network” is settings-devices-share-here, a button in Settings › Other devices.
server-sharing-paused = { $system ->
    [mac] Sharing is paused: this Mac is on a network that you did not share on. To pair a device, click “Share on this network” in Settings › Other devices first.
   *[other] Sharing is paused: this computer is on a network that you did not share on. To pair a device, click “Share on this network” in Settings › Other devices first.
}
server-not-the-command-host = This process is not the command host of readwyn-cli. Start readwyn-cli again, then try again.
server-command-host-no-network = The command host of readwyn-cli holds the libraries now: it opens no network port. Open { -brand-name } to turn on { -brand-name } server.
server-port-range = The port must be between 1 and 65535.
server-not-an-ip = { $ip } is not an IP address. Enter an address such as 192.168.1.20.
server-upload-interrupted = The upload was interrupted. Start it again.
server-too-many-uploads = This Mac has { $count } uploads in progress. Wait until they are added, then send more.
server-answer-not-sent = { -brand-name } server could not send its answer. Try again.
server-almost-out-of-space = { $name } is almost out of space.
server-removed-this-mac = { $name } removed this Mac.
server-stopped-sharing = { $name } stopped sharing its libraries. Turn on { -brand-name } server on { $name }, then try again.
# A paired device sent a call that only the app of the computer of the server can send.
# $name is the name of the computer of the server: the paired device reads "this Mac" as
# itself.
server-only-the-app = Only the app on { $name } can do this.
server-app-has-every-level = The app of this Mac has every level.
# The level of the other device is too low for the call: "This Mac has the Guest level
# on Sid’s iMac. This needs the Read level." Each level is a name of server-level-*.
server-level-too-low = This Mac has the { $level } level on { $name }. This needs the { $needed } level. Ask { $name } for the { $needed } level.
# The same message for a call that is too large. The level is a name of server-level-*.
server-call-too-large = This Mac has the { $level } level on { $name }. A call at this level has at most { $size } MiB. Send less at a time.
server-call-too-many-values = This call holds too many values for { $name }. A call holds at most { $count } values. Send less at a time.
server-other-version = This Mac has another version of { -brand-name }.
# The answer to a request of a newer app that the server does not know. $name is the
# name of the device of the server.
server-call-unknown = { $name } has an older version of { -brand-name } and cannot do this. Update { -brand-name } on { $name }.
server-device-name-too-long = The name of this device is too long. Give it a shorter name.
server-device-id-not-valid = The ID of this device is not valid. Pair this device again.
# A process of another user of the computer of the server: the server words it for its own
# system.
server-other-macos-user = { $system ->
    [mac] Another macOS user cannot use these libraries.
    [windows] Another Windows user cannot use these libraries.
   *[other] Another user of this computer cannot use these libraries.
}
server-must-pair-first = This Mac must pair first.
server-code-not-right-headless = The code is not right. Run ryn-server code on { $name } again.
server-code-not-right = The code is not right. Check it on { $name }.
server-no-code-headless = { $name } has no pairing code. Run ryn-server code there first.
server-no-code = { $name } shows no pairing code. Choose Pair a device there first.
server-blocked-headless = Too many wrong codes from this Mac. Run ryn-server code on { $name } again.
server-blocked = Too many wrong codes from this Mac. Make a new code on { $name }.
server-key-did-not-match = The key of this Mac did not match the code. Make a new code, then pair again.
server-key-not-valid = The key of this Mac is not valid. Pair this Mac again.
server-too-many-requests = { $name } has too many requests to pair. Pair with a code instead.
server-request-waits = Another request of this Mac waits on { $name }. Answer it there first.
server-request-not-open = The request is no longer open. Ask again.
server-request-changed = The request changed.
# The app of the server asked about a paired device that the server does not know.
server-mac-not-paired = The device is not paired. Pair it first.
# The other device asked for a level that it has: "This Mac has Read access already." The
# access is the text of server-access.
server-has-access-already = This Mac has { $access } already.
server-sync-not-previewed = This Mac did not preview this sync. Open the sync again.
server-only-files-it-sends = This Mac can use only the files that it sends. It cannot use a file of { $name }.
server-device-of-another-mac = A device works with the computer that it is connected to. This Mac cannot use a device of { $name }.
# A device here is a copy of the files of a Kobo or a Kindle that this Mac uploaded to the
# server. The server does not know the copy that the request names.
server-device-copy-unknown = This copy of the device is unknown.
server-file-does-not-exist = This file is no longer in the libraries. Sync again, then try again.
server-not-a-file-of-libraries = This file is not a file of the libraries, so { -brand-name } server does not send it.
server-not-a-plain-file-name = “{ $name }” is not a plain file name. Use a name without a folder.
# A file of a folder that another device uploads. $name can be cut at its end.
server-file-name-too-long = The file name “{ $name }” is too long. Give the file a shorter name, then try again.
server-upload-folder-not-valid = The upload folder of this request is not valid. Try again.

### The catalogue for reader apps (OPDS): crates/ryn-server/src/opds/. A reader app shows
### these texts.

server-reader-app-needs-name = Give the reader app a name.
server-reader-app-removed = This reader app was removed.
server-catalogue-not-found = This page is not in the catalogue. Go back to the start of the catalogue.
server-catalogue-could-not-answer = The catalogue could not answer this request. Try again.
server-catalogue-no-page = This page is not in the catalogue. Go back to the start of the catalogue.
server-catalogue-sign-in = This catalogue needs the user name and the password of a reader app. { -brand-name } › Settings › Other devices › Reader apps makes them.
server-catalogue-too-many = Too many connections. Try again later.
server-catalogue-bad-request = The catalogue does not know this request. Go back to the start of the catalogue.
server-catalogue-moved = The catalogue moved. Connect again.
# A reader app asked for the catalogue under a name of the computer that the server does not
# answer. The server words it for its own system.
server-catalogue-other-name = { $system ->
    [mac] This Mac does not answer the catalogue under this name. Use its address, or add the name in { -brand-name } › Settings › Other devices › Reader apps › Other names.
   *[other] This computer does not answer the catalogue under this name. Use its address, or add the name in { -brand-name } › Settings › Other devices › Reader apps › Other names.
}
server-catalogue-name-bad = “{ $name }” is not a name of a computer. A name has letters, digits, and hyphens, with dots between its parts, for example mac.home.
server-catalogue-names-too-many = The list can hold at most { $count } names.
server-catalogue-off = The catalogue is off.
server-catalogue-read-only = The catalogue is read only.
server-catalogue-other-site = The catalogue answers reader apps, not the pages of a web site.
server-catalogue-books = { $count ->
    [one] 1 book
   *[other] { $shown } books
}
server-catalogue-recent = Recently added
server-catalogue-recent-summary = The books added last.
server-catalogue-reading = Currently reading
server-catalogue-all = All books
# The summary of All books: "1,204 books, by title."
server-catalogue-all-summary = { $books }, by title.
# The title of the list of the results of a search, a noun and not a button: "Search: dune".
server-catalogue-search = Search: { $words }
# The description of the search of a library: "Search Home on Sid’s iMac".
server-catalogue-search-library = Search { $library } on { $name }
server-catalogue-by-author = By author
server-catalogue-by-author-summary = The books of each author.
server-catalogue-by-series = By series
server-catalogue-by-series-summary = The books of each series, in their order.
server-catalogue-by-shelf = By shelf
server-catalogue-by-shelf-summary = The books of each shelf.
# The series line of a book: "The Expanse, book 3".
server-catalogue-series-book = { $series }, book { $number }
# The link of a converted file.
server-catalogue-epub3 = EPUB 3
# The link of the file of the book: "EPUB (original)".
server-catalogue-original = { $format } (original)
# The live status when the window leaves the libraries of another device and shows the
# libraries of this one, for a screen reader.
server-showing-this-device-libraries = { $system ->
    [mac] Showing the libraries on this Mac.
   *[other] Showing the libraries on this computer.
}
# The error of the code that pairs another device.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
server-code-not-made = The code was not made. { $reason }
# The error if this computer connects again to, or leaves, the library of another computer.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
server-connection-not-changed = The connection was not changed. { $reason }
# The error of the connection to the library of another computer.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
server-not-connected = { -brand-name } did not connect. { $reason }
# The error of the state of the server and of the connection.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
server-not-loaded = { -brand-name } could not check the connection. { $reason }
# The error if the user allows or denies the request of another device.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
server-request-not-answered = The request was not answered. { $reason }
# The error if this computer asks another computer for access.
# `$reason` is one or more whole sentences: the list at reader-highlight-colour-not-saved, or
# another message of core.ftl.
server-request-not-sent = The request was not sent. { $reason }
