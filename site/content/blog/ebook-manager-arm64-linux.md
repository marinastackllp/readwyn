+++
title = "An ebook manager on arm64 Linux"
description = "Readwyn's Linux app (deb and rpm) and its headless server (deb, rpm and tar) have arm64 builds with the same features as x86_64; the app was tested on Ubuntu, Debian and Fedora."
date = 2026-10-31
authors = ["Siddharth Venu"]
draft = false

[extra]
tags = ["linux", "getting-started", "home-server"]
topic = "linux"
order = 98
share = "linux-library"
share_alt = "The library of Readwyn on Linux, the same on arm64 and x86_64"
reviewed = 2026-11-01
review_rounds = 5
+++

Every Readwyn package for Linux also comes in an arm64 build, and nothing is left out of it: the 3D library, Kobo sync and conversion to EPUB 3 work just as they do on x86_64. The headless server has arm64 builds too, so a home server or NAS with an arm64 processor can hold your libraries.

## The arm64 files

| Package | arm64 file |
|---|---|
| The app, Ubuntu and Debian | `readwyn_<version>-1_arm64.deb` |
| The app, Fedora | `readwyn-<version>-1.aarch64.rpm` |
| The server, Ubuntu and Debian | `readwyn-server_<version>-1_arm64.deb` |
| The server, Fedora | `readwyn-server-<version>-1.aarch64.rpm` |
| The server, other systems | `readwyn-server-<version>-aarch64.tar.gz` |

The deb files install on Ubuntu 22.04 LTS and later and on Debian 12 and later, the rpm files on any Fedora release that is still supported. Underneath, they need glibc 2.35 (the C library of Ubuntu 22.04 LTS) or newer. You install them the same way as the x86_64 packages on [Ubuntu](/blog/install-readwyn-on-ubuntu/) or [Fedora](/blog/install-readwyn-on-fedora/); only the file name changes.

Those two formats install with no extra setup on about 76% of Linux desktops, and on about 93% of arm64 ones (figures from October 2026). There are no Flatpak, Snap or AppImage builds.

## Don't take the x86_64 file by mistake

If your arm64 Ubuntu also has apt's `amd64` architecture enabled, App Center will happily install the x86_64 package, and Readwyn then runs under x86_64 emulation. Take the arm64 file instead. Fedora doesn't allow the mix at all: it won't install a package for a second architecture beside its own.

## Where it was tested

Readwyn's install tests run on arm64 virtual machines. On 24 October 2026 the arm64 app package passed them on:

- Ubuntu 24.04 with GNOME, on X11 and Wayland
- Ubuntu 22.04 with GNOME, on Wayland
- Debian 12 with GNOME, on Wayland
- Fedora 42 with KDE Plasma 6.6, on Wayland

Each time it installed (with a double-click, or with `apt` on Debian), appeared in the app menu with its icon, started from there, showed the library and opened a book. Removing it didn't touch the libraries.

The x86_64 packages went through the same test on the Ubuntu and Debian machines, under emulation. On Fedora the x86_64 rpm got a separate test with `dnf` alone.

## The server

`ryn-server` is the version of Readwyn for a machine without a display. Its arm64 deb was tested alongside the x86_64 one on 22 October 2026, on Ubuntu 24.04 server. Setup is in [Run a headless ebook server on Linux](/blog/headless-ebook-server-on-linux/).

## The 3D library without a GPU

The 3D library draws with Vulkan, so it needs a Vulkan driver, and the package recommends Mesa's. On a machine with no GPU, Mesa draws it on the processor instead. It works, slowly.
