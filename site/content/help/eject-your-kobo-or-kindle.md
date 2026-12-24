+++
title = "Eject your Kobo or Kindle · Readwyn Help"
description = "Eject your Kobo or Kindle from Readwyn before you unplug it, so that no write is cut off and the e-reader adds the books you sent."
weight = 40
[extra]
heading = "Eject your Kobo or Kindle"
area = "e-readers"
+++

Eject the e-reader before you unplug the cable: after you send or remove books, after a sync, and before you read on it again.

1. On the Sync screen, click "Eject device" at the top right. Or click the eject button at the head of the device card in the sidebar.
2. Wait for the message "Ejected Kobo Clara 2E. You can unplug it." (with the name of your e-reader).
3. Unplug the cable.

## What the e-reader does after the eject

A Kobo leaves USB mode and adds the books that you sent. It also takes the books that you removed off its list. Readwyn → Device to a Kobo works again only after the Kobo has added the books, so connect it again when it is done.

## If Readwyn is still writing to the device

If you eject while Readwyn writes to the e-reader, an alert says "Readwyn is still writing to the Kobo" (or to the Kindle). Do not unplug the cable yet.

- "Wait" closes the alert, and the write goes on.
- "Stop and eject" waits until the write has ended, however long it takes, and then ejects the device.

While "Stop and eject" waits, a message says "Waiting for Readwyn to finish writing, then ejecting the device…". You can still quit Readwyn: then the device is not ejected.

## If the eject fails

If another program uses the e-reader or its SD card, the message says "The device could not be ejected: another program uses it. Close that program, then try again." Close the program and click "Eject device" again.

If the computer does not finish the eject in time, Readwyn stops it, and the message says "The device could not be ejected in time. Try again." Readwyn waits up to two minutes, because an eject first writes the last changes to the e-reader. Click "Eject device" again. The eject of another e-reader does not wait for this one.
