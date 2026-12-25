+++
title = "Share your libraries on your home network · Readwyn Help"
description = "Turn on Readwyn server and choose a network in Network, so that your other computers and your reader apps can reach the libraries of this computer."
weight = 60
[extra]
heading = "Share your libraries on your home network"
area = "libraries"
+++

Do this on the computer that keeps your books, before another computer or a reader app on a tablet can reach them. The other computer does not need to do it.

1. Open Settings: press ⌘, on a Mac, Ctrl+, on Windows and Linux. Click the tab "Other devices".
2. Turn on "Readwyn server". The switch says "Starting…", then "On" with "Running · No devices connected".
3. Under "Readwyn server", open the menu "Network", and choose the network that this computer uses at home, for example "Wi-Fi · 192.168.1.20" or "Ethernet · 192.168.1.20".
4. Read the warning under it, for example "Anything on your Wi-Fi can reach this computer. Only paired devices can open the libraries." ("this Mac" on a Mac)
5. Note the name and the address after "This computer:" ("This Mac:" on a Mac), for example "192.168.1.20:7313". The other computer types this address.

{{<plate screen="settings-devices" alt="Settings, Other devices, on Linux: Readwyn server On with Running · 2 devices connected · 1 asks to connect, the name and the address of this computer, the menu Network on Wi-Fi with Port for devices 7313 and its warning, all in the group Readwyn server, then Show libraries from, Paired devices, and Reader apps." caption="Readwyn server is on, and Network names the Wi-Fi." system="help" w={880} h={960} />}}

Then let a computer in: see [Let another computer use your libraries](@/help/let-another-computer-use-your-libraries.md). For a reader app, see [Read your books in a reader app on a tablet or a phone](@/help/read-your-books-in-a-reader-app.md).

## Which network to choose

- "This computer only" ("This Mac only" on a Mac) is the default. No other device can reach the server then, and Readwyn says "Only this computer can reach the server now." ("Only this Mac" on a Mac)
- A network, for example "Wi-Fi · 192.168.1.20": the devices on that network can reach this computer. Choose it if your other computer or your tablet uses the same router.
- "All networks": the devices on every network of this computer can reach it.

Only the devices that you pair can open the libraries. Readwyn server works on your home network only: it gives no access from outside your home.

## On another network

Readwyn keeps the networks that you share on: the network of "Network" when you choose it or turn on "Readwyn server". If you take this computer to another network, for example a café, sharing pauses. No device on the new network can reach the server, and the paired computers lose their connection.

Under "Network", Readwyn says "Sharing is paused: this computer is on a network that you did not share on. Other devices on this network cannot reach it." ("this Mac" on a Mac)

- To share on the new network too, click "Share on this network".
- To keep the new network out, do nothing. When this computer is back on a network that you share on, sharing goes on by itself.

"This computer only" ("This Mac only" on a Mac) never pauses.

## What the setting does

- The server keeps running when you quit Readwyn, and it starts when you log in. A computer that uses your libraries can then reach them while Readwyn is closed.
- On a Mac, macOS says that Readwyn added a background item. It can also ask whether Readwyn may accept incoming connections: allow it.
- On Windows, if you turned Readwyn off in Windows Settings › Apps › Startup, Windows keeps it off: the server runs now, but does not start at login.
- "Port for devices" is 7313 at first. It is the number after the colon in the address that the other computer types.
- While the server runs, the Readwyn icon shows: see [See who is connected from the Readwyn icon](@/help/see-who-is-connected-from-the-readwyn-icon.md).

## Stop sharing

Turn off "Readwyn server", or choose "Turn off Readwyn server" in the menu of the Readwyn icon. The state line says "Stopping…", then "Off". A computer that uses your libraries gets the message that this computer stopped sharing its libraries. Your paired computers stay paired, and they connect again when you turn the server on.

## If something goes wrong

- "Off while this computer shows another device’s libraries." ("this Mac" on a Mac): this computer uses the libraries of another computer. Choose "This computer" ("This Mac" on a Mac) under "Show libraries from" first.
- "On. Other devices can still open the libraries of this computer." ("this Mac" on a Mac): this computer uses the libraries of another computer, and its server stays on. Other devices still open the libraries of this computer. To turn the server off or to pair a device, choose "This computer" ("This Mac" on a Mac) under "Show libraries from" first.
- On a Mac, "Allow Readwyn in System Settings › General › Login Items, then turn on Readwyn server again.": do what it says.
- "Other devices can open the libraries of this computer while Readwyn is open." ("this Mac" on a Mac): the server runs only while Readwyn is open. Turn "Readwyn server" off and on again to keep it running when you quit.
- "Readwyn server was not turned off" in a notification: Readwyn could not save the setting, so your libraries are still shared. Do what the notification says, then turn off "Readwyn server" again.
- A red message under "Network", for example that the port is in use: Readwyn tries again every 5 seconds, and the message goes when the server can listen. If it stays, close the program that uses the port, or type another "Port for devices".
- "Readwyn can’t read the settings of Readwyn server …" with **Reset…** under it: a newer version of Readwyn wrote the settings of the server, or the file is damaged. Install the newer version again, or click **Reset…**. The server gets the default settings and is off: turn it on again. Your paired devices and reader apps stay. Readwyn keeps the old file beside the new one, with ".damaged-" and the time at the end of its name.
- "Readwyn can’t read the list of the paired devices …" with **Reset…** under it: no other device can connect. Install the newer version again, or click **Reset…** and pair each device again. The settings of the server and your reader apps stay. Readwyn keeps the old file beside the new one, with ".damaged-" and the time at the end of its name.
- "Readwyn can’t read or store the key of this server …": the secret store of the system is locked or does not run (on a Mac, the Keychain is locked, or you clicked "Deny" when macOS asked), so no device can connect. Unlock it or allow the access, then click **Pair a device…**. The message goes, and your paired devices connect again.
- "Readwyn can’t read the stored key of this server …" with **Reset…** under it: no device can connect. Install the newer version again, or click **Reset…**. Readwyn makes a new key, and each paired device then refuses this computer: on each one, choose **Forget …** and pair again. Your reader apps stay. Readwyn keeps the old key under a new name.
- "Readwyn can’t read or store the key of this server …" with **Reset…** under it: Windows can no longer decrypt the key, for example after a reset of your Windows password. Click **Reset…**, then choose **Forget …** on each paired device and pair it again. Your reader apps stay. Readwyn keeps the old file beside the new one, with ".damaged-" and the time at the end of its name.
