+++
title = "Install Readwyn on Fedora from an rpm package"
description = "Readwyn's rpm installs on any supported Fedora release with dnf or a double-click (Discover on KDE Plasma), and a new version goes straight over the old one."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["linux", "getting-started"]
topic = "linux"
order = 97
share = "linux-update-app"
share_alt = "The sidebar of Readwyn on Linux, with a card that says Readwyn 0.2.0 is out above the Kobo card"
reviewed = 2026-11-01
review_rounds = 5
+++

On Fedora with KDE Plasma, double-click the rpm and Discover installs it, along with whatever Readwyn requires that the system doesn't have yet: the libraries the app links against, and the DejaVu Sans Mono font, which the reader uses for code. On a Fedora 42 test machine with Plasma 6.6 on Wayland, Discover added 11 packages. Readwyn then shows up in the app menu with its icon. In a terminal, `dnf` does the same, and any Fedora release that is still supported will take the package.

## Which rpm

The [download page](/download/#linux) has one rpm for each processor:

| Processor | File |
|---|---|
| x86_64 | `readwyn-<version>-1.x86_64.rpm` |
| arm64 | `readwyn-<version>-1.aarch64.rpm` |

Fedora won't install packages for a second architecture alongside its own, so an arm64 machine can't take the x86_64 rpm.

## With dnf

In the folder you downloaded to:

```
sudo dnf install ./readwyn-<version>-1.x86_64.rpm
```

On arm64 the file name ends in `.aarch64.rpm` instead. Two packages are only recommended: speech-dispatcher and the Mesa Vulkan drivers. Without speech-dispatcher the speak button says nothing, and the rest of the app works. The 3D library draws with the Mesa Vulkan drivers, and on a machine with no GPU they draw it on the processor, slowly.

A new library starts empty: add books, or [import a calibre library](/blog/import-calibre-library/). When you plug in a Kobo, Readwyn looks for it under `/run/media/<user>`, where Fedora mounts it. If you uninstall the rpm later, the program, the menu entry and the icons go, and your libraries in `~/.local/share/readwyn` stay as they are.

## New versions

The app checks readwyn.com at most once a day and shows this card when a new version is out:

{{<plate screen="update-app" system="linux" alt="Readwyn's sidebar on Linux: above the Kobo Clara 2E card, a card says Readwyn 0.2.0 is out and You have 0.1.0, with the buttons Download and Later" caption="When a new version is out, this card appears above the e-reader card" />}}

Install the new rpm straight over the old one, with a double-click or the same `dnf install` command. On Fedora 42, Discover put the 0.2.0 package over 0.1.0, and afterwards the list of libraries and the library were exactly as before. [Updating without a repository](/blog/update-readwyn-on-linux/) has the details of the check.

## The x86_64 rpm

Discover was only tried with the arm64 rpm. The x86_64 one was checked on Fedora 42 with dnf alone: dnf found everything Readwyn needs in Fedora's x86_64 repositories, and Readwyn opened its library and a book.
