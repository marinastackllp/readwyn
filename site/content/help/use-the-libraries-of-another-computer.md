+++
title = "Use the libraries of another computer · Readwyn Help"
description = "Connect your laptop to the computer that keeps your books, with a pairing code or by asking to be allowed, and read its libraries as your own."
weight = 80
[extra]
heading = "Use the libraries of another computer"
area = "libraries"
+++

Do this on your second computer, for example your laptop, to read the books that another computer keeps. "Readwyn server" does not need to be on here: only the computer with the books needs it.

1. Open Settings: press ⌘, on a Mac, Ctrl+, on Windows and Linux. Click the tab "Other devices", or choose "Use the libraries on another computer…" in the menu of the library name.
2. Under "Show libraries from", choose "Another device".
3. Type the address that the other computer shows after "This computer:" ("This Mac:" on a Mac), for example "192.168.1.20:7313", and click "Connect".
4. If Readwyn says "Found" with the name of the other computer and "It needs to know this computer first." ("… this Mac first." on a Mac), make a code there with "Pair a device…". Type the code in the six boxes and click "Pair".
5. Without a code, click "Ask … to allow this computer instead" ("… this Mac instead" on a Mac). Readwyn shows a pairing number, for example "731 054", until the owner clicks "Allow" on the other computer.
6. When the pairing works, the window shows the libraries of the other computer. The top of the sidebar names it with your level, for example "Sid’s iMac · Read".

{{<plate screen="switcher-remote" alt="The open menu of the library name: Libraries on Sid’s iMac with the level Read, three libraries with their books and 12 offline, Use the libraries on this computer, and Connection to Sid’s iMac…." caption="The menu of the library name names the other computer." system="help" w={1280} h={800} />}}

## What changes on this computer

- The libraries of this computer stay as they are. The menu of the library name has "Use the libraries on this computer" to go back: see [Go back to the libraries of this computer](@/help/go-back-to-the-libraries-of-this-computer.md).
- Your theme, your reader settings, your dictionaries, and your voices stay those of this computer.
- Readwyn hides each control that your level does not allow. To get more, see [Ask for more access to the libraries of another computer](@/help/ask-for-more-access-to-another-computer.md).
- You cannot turn on "Readwyn server" while this computer shows the libraries of another computer. If it was on before, it stays on and keeps sharing the libraries of this computer.
- To read when the other computer is away, see [Keep books to read when the other computer is away](@/help/keep-books-to-read-when-the-other-computer-is-away.md).

## Later connections

Readwyn asks for a code only when the other computer does not know this computer. If the owner removed this computer, Readwyn says that it removed this computer and shows the six boxes again: pair with a new code.

On a Mac, macOS can ask whether Readwyn may use the local network: allow it.

## If something goes wrong

Until the pairing works, the window shows the libraries of this computer, and the tab "Other devices" keeps the server of this computer: "Readwyn server" above "Show libraries from", and "Network", "Paired devices", and "Reader apps" under it.

- "Readwyn can’t open your libraries" when Readwyn starts, with "Unlock it, then try again." ("Unlock the Keychain or allow the access, then try again." on a Mac): the secret store of the system keeps the key of this connection, and it is locked, or you clicked "Deny" when macOS asked. Unlock it or allow the access, and click "Try again". To read the books of this computer in the meantime, click "Use the libraries on this computer".
- "Can’t reach" with the address: check that both computers are on the same network and that "Readwyn server" is on there, with your network in "Network".
- "The code is not right. Check it on" the other computer: type the code again.
- "… shows no pairing code. Choose Pair a device there first.": make a code on the other computer.
- "… did not allow this computer." ("… did not allow this Mac." on a Mac): the owner clicked "Deny". The six boxes show again: type a new code, or ask again.
- "This is not the … that this computer paired with." ("… this Mac paired with." on a Mac): the device at that address has another key. If the other computer got a new key, for example after a reinstall, click "Forget …" and pair again.
