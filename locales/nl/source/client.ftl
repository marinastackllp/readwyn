client-server-needs-app = { -brand-name } server needs { -brand-name }.app: macOS starts it from the app bundle.
client-server-did-not-start = { -brand-name } server did not start. Try again.
client-bad-answer = { $name } sent an answer that this version of { -brand-name } cannot read. Update { -brand-name } on both devices.
client-server-did-not-stop = { -brand-name } server did not stop. Quit it in Activity Monitor.
client-server-switch-in-the-app = Turn { -brand-name } server on or off in { -brand-name }: readwyn-cli does not hold the libraries.
client-choose-this-mac-for-server = { $system ->
    [mac] Choose This Mac in Show libraries from to turn on { -brand-name } server.
   *[other] Choose This computer in Show libraries from to turn on { -brand-name } server.
}
client-libraries-held = { $system ->
    [mac] Another process holds the libraries of this Mac.
   *[other] Another process holds the libraries of this computer.
}
client-this-mac = { $system ->
    [mac] This Mac
   *[other] This computer
}

client-enter-address = { $system ->
    [mac] Enter the address of the other Mac.
   *[other] Enter the address of the other computer.
}
client-cant-reach = Can’t reach { $name }. Check that { $name } is on, then try again.
client-cant-reach-address = Can’t reach { $address }. Check that both devices are on the same network and that { -brand-name } server is on there.
client-not-readwyn = The device at { $address } did not answer as { -brand-name } server does. Check the address, then try again.
client-socket-of-another-user = { $path }: the socket belongs to another user
client-stopped-answering = the other device stopped answering
client-queue-newer = A change that waits for the other device comes from a newer version of { -brand-name }. Update { -brand-name } to send it and the changes after it.
client-other-mac-unreachable = { $system ->
    [mac] The other Mac cannot be reached. Check that it is on, then try again.
   *[other] The other computer cannot be reached. Check that it is on, then try again.
}
client-connect-first = { $system ->
    [mac] Connect to the other Mac first.
   *[other] Connect to the other computer first.
}
client-not-here = { $system ->
    [mac] This Mac answers this, not the Mac with the libraries. Try again.
   *[other] This computer answers this, not the computer with the libraries. Try again.
}

client-waiting-to-allow = { $system ->
    [mac] Waiting for { $name } to allow this Mac.
   *[other] Waiting for { $name } to allow this computer.
}
client-needs-to-know = { $system ->
    [mac] Found { $name }. It needs to know this Mac first.
   *[other] Found { $name }. It needs to know this computer first.
}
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
client-mac-paired = The Mac is paired.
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

client-books-always-available = { $system ->
    [mac] The books of this Mac are always available.
   *[other] The books of this computer are always available.
}
client-not-offline = This book is not available offline. It opens when its library is back.
client-book-not-open = The book is not open. Open the book again.
client-highlight-cannot-come-back = { $system ->
    [mac] The highlight cannot come back while the other Mac is out of reach. Try again when it is back.
   *[other] The highlight cannot come back while the other computer is out of reach. Try again when it is back.
}
client-choose-calibre-folder = Choose the calibre library folder.
client-folder-empty = { $folder } is empty
client-file-too-large = “{ $name }” is too large to send to the other device: the limit is { $size } GB.
client-no-device = No device is connected.
client-preview-out-of-date = This preview is out of date. Open the sync again.
client-copy-not-uploaded = The copy of the device was not uploaded.
client-device-changed = The device changed during the sync. Open the sync again.
client-device-link = A file or a folder on the device is a link to another place. { -brand-name } does not write through a link. Remove the link, then try again.
client-device-copy-gone = { $system ->
    [mac] The other Mac no longer has the copy of the e-reader. Try again.
   *[other] The other computer no longer has the copy of the e-reader. Try again.
}
client-connect-page-not-web = The other device did not name a web page to allow access.
client-device-name-too-long = { $system ->
    [mac] The name of its file on the device is too long for a copy on the other Mac, so { -brand-name } leaves the file as it is. To sync all of the book, connect the device to the Mac of the library.
   *[other] The name of its file on the device is too long for a copy on the other computer, so { -brand-name } leaves the file as it is. To sync all of the book, connect the device to the computer of the library.
}
