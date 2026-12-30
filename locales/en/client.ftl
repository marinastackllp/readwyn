## The connection of the app to another Mac, Readwyn server of this Mac, and the books
## available offline: crates/ryn-client. A toast, a sheet, or the state line of Settings ›
## Other devices shows each message (the boards SettingsRemote*.dc.html, Pair*.dc.html,
## and LibrarySwitcherRemote.dc.html of design/quire/).

### Readwyn server of this Mac.

client-server-needs-app = { -brand-name } server needs { -brand-name }.app: macOS starts it from the app bundle.
client-server-did-not-start = { -brand-name } server did not start. Try again.
# The app cannot reach the server that has the libraries of this computer.
client-server-stopped = { -brand-name } server stopped. Quit { -brand-name } and open it again.
# An answer of the other device that this version cannot read, for example an answer of a
# newer version. $name is the name of the other device.
client-bad-answer = { $name } sent an answer that this version of { -brand-name } cannot read. Update { -brand-name } on both devices.
client-server-did-not-stop = { -brand-name } server did not stop. Quit it in Activity Monitor.
client-server-switch-in-the-app = Turn { -brand-name } server on or off in { -brand-name }: readwyn-cli does not hold the libraries.
client-choose-this-mac-for-server = { $system ->
    [mac] Choose This Mac in Show libraries from to turn on { -brand-name } server.
   *[other] Choose This computer in Show libraries from to turn on { -brand-name } server.
}
client-libraries-held = { $system ->
    [mac] Another copy of { -brand-name } is using the libraries of this Mac.
   *[other] Another copy of { -brand-name } is using the libraries of this computer.
}
# The name of this device in the switcher of the libraries.
client-this-mac = { $system ->
    [mac] This Mac
   *[other] This computer
}

### The connection to another Mac.

client-enter-address = Enter the address of the other device.
client-cant-reach = Can’t reach { $name }. Check that { $name } is on, then try again.
client-cant-reach-address = Can’t reach { $address }. Check that both devices are on the same network and that { -brand-name } server is on there.
client-not-readwyn = The device at { $address } did not answer as { -brand-name } server does. Check the address, then try again.
# A local socket of Readwyn server that another user of this computer made.
client-socket-of-another-user = Another user of this computer is running { -brand-name } server.
# Why the app or readwyn-cli does not start: { -brand-name } server or the app runs, and Windows did
# not let it read the user of this program, for example in a terminal of the administrator.
client-user-not-recognized = { -brand-name } already runs, but it could not check the user of this program. If this program runs as administrator, start it without administrator rights.
# The reason of a stalled connection to another device. The user reads fault-network-lost
# when the connection ends (locales/en/fault.ftl).
client-stopped-answering = the other device stopped answering
# A change of the queue of changes that wait for the other device is of a newer version of
# the app. The change stays in the queue, and the changes after it wait behind it.
client-queue-newer = A change that waits for the other device comes from a newer version of { -brand-name }. Update { -brand-name } to send it and the changes after it.
client-other-mac-unreachable = The other device cannot be reached. Check that it is on, then try again.
client-connect-first = Connect to the other device first.
# An error: a request that this Mac does itself (a device on this Mac, the dictionaries)
# went to the Mac with the libraries by mistake.
client-not-here = { $system ->
    [mac] This Mac answers this, not the device with the libraries. Try again.
   *[other] This computer answers this, not the device with the libraries. Try again.
}

### The pairing and the levels.

client-waiting-to-allow = { $system ->
    [mac] Waiting for { $name } to allow this Mac.
   *[other] Waiting for { $name } to allow this computer.
}
# The other Mac does not know the key of this Mac yet, so the two must pair first.
client-needs-to-know = { $system ->
    [mac] Found { $name }. It needs to know this Mac first.
   *[other] Found { $name }. It needs to know this computer first.
}
# The other Mac did not allow the level: "Sid’s iMac did not allow Admin access."
client-did-not-allow = { $name } did not allow { $access }.
client-did-not-allow-this-mac = { $system ->
    [mac] { $name } did not allow this Mac.
   *[other] { $name } did not allow this computer.
}
client-removed-this-mac = { $system ->
    [mac] { $name } removed this Mac. Pair again.
   *[other] { $name } removed this computer. Pair again.
}
client-not-the-paired = { $system ->
    [mac] This is not the { $name } that this Mac paired with.
   *[other] This is not the { $name } that this computer paired with.
}
client-not-the-asked = { $system ->
    [mac] This is not the { $name } that this Mac asked to pair with. Check the address, then pair again.
   *[other] This is not the { $name } that this computer asked to pair with. Check the address, then pair again.
}
client-code-not-right = The code is not right. Check it on { $name }.
client-mac-paired = The device is paired.
client-forget-only-another-key = { $system ->
    [mac] This Mac can forget only a device that showed another key.
   *[other] This computer can forget only a device that showed another key.
}
client-no-access-request-here = { $system ->
    [mac] The libraries of this Mac need no access request: this Mac has every level.
   *[other] The libraries of this computer need no access request: this computer has every level.
}
client-guest-needs-read = { $system ->
    [mac] This Mac has the Guest level on { $name }. This needs the Read level.
   *[other] This computer has the Guest level on { $name }. This needs the Read level.
}

### The books, the devices, and the files of another Mac.

client-books-always-available = { $system ->
    [mac] The books of this Mac are always available.
   *[other] The books of this computer are always available.
}
client-not-offline = This book is not available offline. It opens when its library is back.
client-book-not-open = The book is not open. Open the book again.
# The undo of a removed highlight fails: the app cannot restore the highlight in a book
# that it holds offline from the other Mac.
client-highlight-cannot-come-back = The highlight cannot come back while the other device is out of reach. Try again when it is back.
client-choose-calibre-folder = Choose the calibre library folder.
# The folder that goes to the other device has no file.
client-folder-empty = { $folder } is empty
# "Add books", a cover, or an import from calibre: $name is the name of the file, $size the
# limit in GB.
client-file-too-large = “{ $name }” is too large to send to the other device: the limit is { $size } GB.
# A file or a folder of the user on Linux, whose name holds bytes that are not text. For example
# the folder of a calibre library.
client-name-not-readable = A file or a folder has a name with characters that { -brand-name } server cannot read. Rename it, then try again.
client-no-device = No device is connected.
client-preview-out-of-date = This preview is out of date. Open the sync again.
# The sync of a device on another Mac: this Mac did not upload its copy of the files of
# the device to the other Mac, so it cannot write the changes back to the device.
client-copy-not-uploaded = The copy of the device was not uploaded.
client-device-changed = The device changed during the sync. Open the sync again.
# A sync of an e-reader through the other Mac: a file or a folder on the e-reader is a
# symbolic link, and the sync does not read or write through it.
client-device-link = A file or a folder on the device is a link to another place. { -brand-name } does not write through a link. Remove the link, then try again.
# A call of an e-reader through the other Mac: the other Mac no longer has the copy of
# the e-reader that this Mac uploaded (a second copy of the app replaced it).
client-device-copy-gone = The other computer no longer has the copy of the e-reader. Try again.
# Connect of a reading service (Goodreads) in the settings of a library of another Mac:
# that Mac named a page to allow access that is not a web page, so this Mac opens nothing.
client-connect-page-not-web = The other device did not name a web page to allow access.
# Why a sync, "Send to device", or "Remove from device" through the computer of the library
# leaves out the file of a book: its name on the device (FAT allows 255 UTF-16 units) is
# longer than the copy of the device on a computer can hold (255 bytes). "It" is the book,
# and the row of the review shows its title. "Device" is the e-reader here, so the device
# with the library is a "computer".
client-device-name-too-long = The name of its file on the device is too long for a copy on the other computer, so { -brand-name } leaves the file as it is. To sync all of the book, connect the device to the computer of the library.
