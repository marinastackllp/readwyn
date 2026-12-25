+++
title = "Keep your libraries on a Linux home server · Readwyn Help"
description = "Run Readwyn server for Linux on a NAS or a home server without a screen, and connect Readwyn on your computers to it with a pairing code."
weight = 160
[extra]
heading = "Keep your libraries on a Linux home server"
area = "libraries"
+++

A NAS or a home server without a screen can keep your libraries all the time. Readwyn server for Linux, `ryn-server`, runs there, and Readwyn on a Mac, on Windows, or on Linux connects to it as to another computer.

1. On the server, install the deb or rpm package of Readwyn server for Linux from readwyn.com/download, for x86_64 or arm64. A tar file is there for other systems.
2. Run `sudo systemctl enable --now readwyn-server@USER`, with your user name in place of USER. The server starts now, and again with the system, also when nobody logs in.
3. As that user, run `ryn-server code admin` to make a pairing code with the Admin level. Without a level, the code gives the Read level.
4. On your computer, open Settings › Other devices, choose "Another device", type the address of the server with the port 7313, for example "192.168.1.30:7313", and click "Connect".
5. Under "Type the code that … gives", type the code and click "Pair".
6. The window shows the libraries of the server. The server starts with one library, "My library", with no books: add books to it from your computer.

## What the server does

- At its first start, it listens on every network, on port 7313.
- After a crash, it starts again by itself.
- It has the same levels as the server of a computer: Guest, Read, and Admin.
- Reader apps cannot use it yet.
- To remove it, remove the package. The libraries stay.

## The commands

Run them as the user of the server, on the server:

- `ryn-server code guest`, `ryn-server code reading`, or `ryn-server code admin`: a pairing code with that level.
- `ryn-server status`: the state of the server.
- `ryn-server devices`: the paired devices, the requests to pair with their pairing numbers, and the access requests.
- `ryn-server allow DEVICE NUMBER`: allow a request to pair. NUMBER is the pairing number that the device shows. You can put a level after it.
- `ryn-server allow DEVICE LEVEL`: allow an access request. LEVEL is the level that the device asks for. To give another level, use `ryn-server level`.
- `ryn-server deny DEVICE`: deny a request.
- `ryn-server level DEVICE LEVEL`: change the level of a device.
- `ryn-server guests`: what a device with the level Guest sees of your reading. At first it sees nothing. `ryn-server guests status on` shows it the status of each book: use `status`, `progress`, or `rating`, and `on` or `off`.
- `ryn-server remove DEVICE`: remove a device.
- `ryn-server listen all` or `ryn-server listen local`, with a port after it if you want: the networks where the server listens.

## If the code does not work

- "The code is not right. Run ryn-server code on … again.": make a new code and type it.
- "… has no pairing code. Run ryn-server code there first.": run `ryn-server code`.
