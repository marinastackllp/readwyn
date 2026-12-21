+++
title = "Update Readwyn to a new version · Readwyn Help"
description = "See which version of Readwyn you have, and install a new version of Readwyn or of Readwyn server on Linux when the sidebar says that one is out."
weight = 100
[extra]
heading = "Update Readwyn to a new version"
area = "settings"
+++

On Linux, Readwyn tells you when a new version is out, because no update of the system brings it. Install the new version when the card in the sidebar asks for it.

1. When a new version is out, a card above the device card in the sidebar says "Readwyn 0.2.0 is out" (with the new number) and "You have 0.1.0. Your libraries and settings stay."
2. Click "Download". The download page of readwyn.com opens in your browser.
3. Download the package for your computer: the deb file for Ubuntu and Debian, or the rpm file for Fedora, for x86_64 or arm64.
4. Quit Readwyn: close its library windows.
5. On Ubuntu and Debian, install it over the old version in a terminal: `sudo apt install ./readwyn_<version>-1_<arch>.deb`. On Fedora, double-click the package, or run `sudo dnf install ./readwyn-<version>-1.<arch>.rpm`.
6. Open Readwyn again. Your libraries and your settings stay.

To wait, click "Later". The card does not come back until the next version.

## See which version you have

Open About Readwyn: on a Mac, choose Readwyn › About Readwyn in the menu bar. On Windows and Linux, click "About Readwyn" at the foot of Settings › Appearance. It shows the version with the year and month of the build, for example "Version 0.1.0 (2026.10)".

## Readwyn server on another Linux computer

If your Readwyn on Linux shows the libraries of Readwyn server on another Linux computer, and that server is older, the same card says, for example, "Readwyn server 0.2.0 is out" and "Sid’s NAS has 0.1.0. Install the new package there; its libraries stay." Install the new server package on that computer.

{{<plate screen="update-server" alt="The library window on Linux with the card Readwyn server 0.2.0 is out, its buttons Download and Later, above the card of a Kobo in the sidebar." caption="The card of a new version of the server, in the sidebar." system="help" w={1280} h={800} />}}

The card shows one notice at a time: first the notice of Readwyn, then, after "Later", the notice of the server.

## If you go back to an older version

An older version of Readwyn doesn’t change what a newer version wrote:

- A library that a newer version made doesn’t open. It says "A newer version of Readwyn made this library. Update Readwyn to open it."
- A file of the settings that the older version can’t read stays as it is, and the message names the file. For the settings and the key of Readwyn server, and for the folders that you allowed on a Mac, the message has **Reset…**: it keeps the old file under a new name and starts again with the defaults.
- A change that waits for another computer and that a newer version made stays in the queue, with the changes after it. Settings › Other devices says so under the address.

Install the newer version again to use them.

## How Readwyn checks

- Readwyn on Linux asks readwyn.com for the newest version at most once a day. If readwyn.com cannot be reached, it tries again an hour later.
- The check sends no data of your libraries and nothing that names you or your computer.
- With a large size of "Larger text", the sidebar can be a column of icons at the left: a dot on "Show sidebar" then says that a card waits.

## On a Mac and on Windows

On a Mac, Readwyn makes no check and shows no card. On Windows, the Microsoft Store installs and updates Readwyn, and Readwyn makes no check of its own.
