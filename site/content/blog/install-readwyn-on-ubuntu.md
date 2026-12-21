+++
title = "Install Readwyn on Ubuntu from a deb package"
description = "Double-click the Readwyn deb and App Center installs it on Ubuntu 22.04 or later. For updates, and for a first install on Debian 12, you need apt."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["linux", "getting-started"]
topic = "linux"
order = 96
share = "linux-library"
share_alt = "Readwyn's library window on Ubuntu, with a grid of covers and the window controls at the top right"
reviewed = 2026-11-01
review_rounds = 5
+++

Download the deb for your processor from the [download page](/download/#linux) and double-click it in Files. App Center opens it, warns that the package doesn't come from App Center, and installs it once you go ahead. Readwyn then appears in the app menu with its icon. This works on Ubuntu 22.04 LTS and later: in tests on 24 October 2026, the arm64 and the x86_64 package both installed this way on 22.04 and 24.04 (the [arm64 post](/blog/ebook-manager-arm64-linux/) lists every system tested). Debian 12 is the exception: there you install it with `apt`.

## Which file

| Processor | File |
|---|---|
| x86_64 | `readwyn_<version>-1_amd64.deb` |
| arm64 | `readwyn_<version>-1_arm64.deb` |

The x86_64 build is the one with `amd64` in its name, Debian's word for that architecture. The commands on this page use it; on arm64, put the arm64 file name in its place.

If you'd rather use a terminal than App Center, run this in the folder you downloaded to:

```
sudo apt install ./readwyn_<version>-1_amd64.deb
```

The first start opens the “Welcome to Readwyn” page, where you can add books or [import a calibre library](/blog/import-calibre-library/).

{{<plate screen="library" system="linux" alt="Readwyn's library window on Ubuntu with GNOME: the sidebar with Home library, Library, Notebook, Stats, Sync and a Kobo card, a grid of covers, and the search, Add books and the minimize, maximize and close buttons along the top" caption="The library window on Ubuntu with GNOME" />}}

## Updating

An [update card](/blog/update-readwyn-on-linux/) in the sidebar tells you when a new version is out. App Center won't put it over the one you have: it shows “Installed” and stops there. So download the new deb and run the same `apt` command with the new file name. It replaces the old version without touching your libraries or settings.

## What the package puts on your system

The program itself is `/usr/bin/readwyn`, and the package adds a menu entry and an icon for it. Most of the download, though, is about 195 MB of pictures and models for the 3D library, in `/usr/share/readwyn/library3d/`.

Along with the libraries the app links against, the package depends on DejaVu Sans Mono, which the reader uses for code. Two more packages are recommended rather than required: speech-dispatcher, which speaks a looked-up word aloud, and the Mesa Vulkan drivers, which the 3D library draws with. Without speech-dispatcher, the speak button says nothing and the rest of the app works.

Removing the package takes away the program, its menu entry and its icons. It leaves `~/.local/share/readwyn` alone, so your libraries and settings are still there if you install again. The background server's autostart entry in `~/.config/autostart` also remains, if there is one; without the program, it does nothing.

## Debian 12

On Debian 12 with GNOME, double-clicking a `.deb` opens Archive Manager, and GNOME Software won't open a local package at all, not even one of Debian's own. So use the `apt` command above from the start. Updates work the same way as on Ubuntu.
