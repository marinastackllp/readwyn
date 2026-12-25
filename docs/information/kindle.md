# Kindle e-readers and the MTP gadget

Read this file if you change the detection, the send, or the sync of a Kindle or its rows in the support list, or if you test an e-reader on MTP.

A Kindle is a mounted folder with `documents/` and `system/`. It has no database for the reading state: it keeps the state of each book in files beside the book. A classic Kindle (firmware 1 to 4) has `.mbp` files. A Kindle of firmware 5 or later has KRDS files in `.sdr` folders. The Scribe and the Kindles of 2024 and later connect over MTP.

- `crates/ryn-kindle`: the files of a Kindle. Start with `src/lib.rs`, then `src/mbp.rs`, `src/krds.rs`, `src/collections.rs`, and `src/write.rs`. `docs/clean-room/kindle-mbp.md` and `docs/clean-room/kindle-krds.md` specify the two state formats.
- `crates/ryn-device`: what all e-readers share.
- `crates/ryn-device-sync`: the detection, the send (`src/kindle_send.rs`), the sync, the import of the books of an e-reader (`src/device_import.rs`), the eject, and MTP (`src/mtp.rs`).
- `crates/ryn-mtp`: the local mirror of a device on MTP. Start with `src/lib.rs`.
- `crates/ryn-core/tests/checks/kindle.rs` and `mtp.rs`: the tests of the whole path.

For safe reads of the files of a device, read `docs/information/security.md`. For the leases of the desktop VM, read `docs/information/vm-rules.md`.

## Scope and the support list

- Kindle support has the same scope as Kobo support. If you add a sync feature for a Kobo, and the Kindle keeps the data in a file that Readwyn can reach, add the feature for a Kindle too. If the Kindle does not, add the feature with its reason to `KindleDevice::unavailable` (`crates/ryn-kindle/src/lib.rs`). Do not leave it out silently.
- Mark a Kindle feature as supported (`yes` in `site/data/e-readers.toml`) only if a passing test proves it for that firmware line. The test must use synthetic data of `crates/ryn-fixtures`, real files of that firmware, or a copy of the owner's Kindle image. If only a real device can prove it, mark it `unc`.
- The owner decided not to buy a Kindle for checks, and Readwyn has no Kindle of firmware 5. If a behavior needs a real Kindle as proof, do not plan a device check: mark the feature `unc` in `site/data/e-readers.toml`, or leave it out.

## Tests on the Kindle image

- If you run the tests of `crates/ryn-core/tests/checks/kindle_image.rs` with `RYN_IMAGE_WRITE=1`, run them one at a time, each on a fresh copy of the image. The command in the module doc starts both on one volume. `every_feature_with_the_kindle_image` writes `system/collections.json` to the volume and ejects it, and `shelves_go_to_a_copy_of_the_kindle_image` fails if that file is there.

## Faults that a user of a real Kindle can report

No real device has confirmed the behavior in these items. If a user reports the fault, check the item first.

- An MTP Kindle counts as a new device at each connection: check whether the Kindle removed `.readwyn/device-id`. Readwyn makes the folder `.readwyn/` at the root of the storage and has no other identity for the Kindle. It is not confirmed that an MTP Kindle keeps this folder, or that it lists a book at once after a transfer over MTP.
- A connected MTP Kindle asks for an unlock ("Unlock the e-reader and allow file transfer on its screen."), but the Kindle is unlocked and has nothing to allow: it is unknown when a Kindle shows no storage. For an empty storage list, `user_storage` in `crates/ryn-mtp/src/responder.rs` gives `MtpError::NoStorage`, which has this message.
- An MTP Kindle of firmware 5.20.1 or later gives no progress: it possibly keeps its reading state in `system/.book_state/`, which it hides, and not in the `.sdr` folders. The sync then needs another source. The test device of `Band::Kindle5_20` cannot show the fault, because it has the state in `.sdr`.
- The path items of a real `system/collections.json` match no book: check the letter case. The lowercase SHA-1 in `path_item` (`crates/ryn-kindle/src/collections.rs`) is an assumption that no real classic Kindle confirmed.

## The MTP gadget

- `tools/readwyn-linux box build` installs no udev rule, so the app in the desktop VM has no permission to open an MTP device. Before you plug the gadget in, copy `linux/app/60-readwyn-mtp.rules` to `/etc/udev/rules.d/` of the VM and run `udevadm control --reload` as root.
- GNOME of the desktop VM mounts the device of `tools/mtp-gadget` at once and holds it. Before a check of Readwyn over MTP, run in the session of `ubuntu`: `gio mount -u mtp://Amazon_Kindle_READWYN-TEST/`, `systemctl --user stop gvfs-mtp-volume-monitor`, `systemctl --user mask --runtime gvfs-mtp-volume-monitor`, and `pkill -u ubuntu -x gvfsd-mtp`. Repeat this after each restart of the VM. Skip it only to check the state "another program holds the device".
- If the app stops without closing its MTP session, `umtprd` of `tools/mtp-gadget` answers the next open with a malformed response, and the Sync screen says that the Kindle did not answer as expected. This is a fault of the test responder, not of Readwyn: a real Kindle reports an open session, which `mtp-rs` handles. A USB reset does not help. Run `gadget.sh down`, then `gadget.sh up` with the same folder.
- To unplug the gadget during a write, run `/root/mtp-gadget/usbip port` in the VM, then `/root/mtp-gadget/usbip detach -p N`. For an unplug in the middle of an upload, detach when the first new file shows in `/srv/mtp-device/documents`. Never slow the link with `tc ... netem` on `lo`: it blocks `usbip-vudc` in the kernel, `gadget.sh up` then never ends, and only `incus restart --force` of the VM helps.

For the gadget in a Windows VM, read `docs/information/windows.md`, "The MTP gadget in a Windows VM".

## Support by firmware

`site/data/e-readers.toml` shows the same states on readwyn.com, and a test of `tools/repo-rules` compares them. If one changes, change both in the same commit. "Unconfirmed": only a real device of that firmware can prove it.

| Feature | Classic | Firmware 5 over USB | MTP |
|---|---|---|---|
| Find the Kindle, its drawing, the books on it | yes | yes | yes |
| The firmware version | no | from 5.3 | unconfirmed |
| Send books (MOBI 6) | yes | yes | yes |
| Remove a book from the Kindle | yes | yes | yes |
| Progress, Kindle → Readwyn | yes | yes | yes |
| Progress, Readwyn → Kindle | yes | no | no |
| Highlights and notes, Kindle → Readwyn | yes | yes | yes |
| `My Clippings.txt` in every language of the firmware | yes | yes | yes |
| Highlights and notes, Readwyn → Kindle | no | no | no |
| Highlight colours, Kindle → Readwyn | no | from 5.18.1 | from 5.18.1 |
| My Words, Kindle → Readwyn | no | from 5.4.2 | unconfirmed |
| Status, rating, time read | no | no | no |
| Shelves as collections, Kindle → Readwyn | from 2.5 | no | no |
| Shelves as collections, Readwyn → Kindle | unconfirmed from 2.5 | no | no |
| Eject after the writes | yes | yes | yes |
