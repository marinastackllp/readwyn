# The Mac app: sandbox, store, crash reports, and Quick Look

Read this file if you change the App Sandbox, the Mac App Store build, the crash reports, or the Quick Look preview.

This area is what only the Mac build of Readwyn has.

- `tools/make-app`: builds `Readwyn.app`. `--sandbox` signs it for the App Sandbox, and `--store` makes the package for the Mac App Store. The comment at its top gives the options and the environment variables.
- `macos/`: the entitlements, `Info.plist`, the agent of the background server, the Quick Look extension (`macos/preview/`), the Dock tile plug-in, and the texts of the App Store listing (`macos/store/`).
- `tools/app-store`: calls the App Store Connect API.
- `crates/ryn-platform/src/access.rs`: the folders that the user selected, with their bookmarks.
- `crates/ryn-platform/src/crash.rs`: the panic hook and its reports.
- `crates/ryn-device-sync/src/eject_macos.rs`: the eject of a device.
- `crates/ryn-secrets/src/secrets.rs`: the secrets in the Keychain.
- `crates/ryn-quicklook/src/` reads a book for the Quick Look extension, and `macos/preview/` draws the panel.

Before you use the macOS VM, read `docs/information/vm-macos.md`. For the rules of a parser of book files, and for the risks of the sandbox that the owner accepted, read `docs/information/security.md`.

## The App Sandbox

- The owner decided on 2026-12-20 that `macos/Readwyn.entitlements` has `com.apple.security.files.user-selected.executable`. If App Review asks why, give this reason:
  - Without it, macOS quarantines each file and folder that the sandboxed app makes. On a FAT e-reader, macOS stores that attribute in an extra 4096-byte `._<name>` file, and the sandbox lets the app remove neither.
  - With it, files in places that the user selected get no quarantine. Files in the container still do.
- If new code reads a folder that the user selected (a calibre library, an e-reader), the UI must call `Backend::remember_folder` after the selection, and the core must call `Host::open_access` with the path before each read. Without these calls, the read fails only in the App Sandbox build, after a restart or in the background server. Outside the sandbox, both calls do nothing, so an ordinary test does not show the fault.
- Check the eject of a device on macOS with the App Sandbox build (`tools/make-app --sandbox`). Another build does not show a fault that the sandbox causes in `crates/ryn-device-sync/src/eject_macos.rs`.
- In the Mac App Store build, a library whose data folder is a symbolic link to a folder on another disk does not open, because the App Sandbox denies the read. Support for this needs a folder that the user selects in a dialog, with its bookmark in `access.json` (`crates/ryn-platform/src/access.rs`).

## Sign the Mac App Store build

- The certificates and the two provisioning profiles of the Mac App Store build are in the untracked `.tools/store/` of the owner's Mac. They expire on 2027-11-15. The owner must renew them before a later `tools/make-app --store`.
- If the owner's signing keychain for `tools/make-app --store` is made again, it needs three things: the Apple Distribution identity, the 3rd Party Mac Developer Installer identity, and the intermediate certificate WWDR G3 (Xcode has it as `AppleWWDRCA-2030.cer`). Set its key partition list for `codesign` and `productbuild`. Without that list, macOS asks for permission at each signature.

## App Store Connect: record, upload, and screenshots

- The app record of Readwyn exists: Apple ID `6835218688`, SKU `readwyn-mac`. The App Store Connect API refuses to create an app record (`POST /v1/apps` answers 403), so `tools/app-store` cannot do it: the owner makes a record on the web site.
- No script uploads the package of `tools/make-app --store`. Take both versions from the `Info.plist` of the built app, and run:

  ```
  xcrun altool --upload-package target/dist/Readwyn.pkg -t macos --apple-id 6835218688 --bundle-id com.readwyn.Readwyn --bundle-version <CFBundleVersion> --bundle-short-version-string <version> --apiKey <key ID> --apiIssuer <issuer ID>
  ```

- Each App Store listing screenshot is a light-theme PNG of 1280 × 800 from `tools/readwyn-vm capture`. It must show no third-party art, because App Review guideline 5.2.1 forbids it. The listing uses the screens `reader`, `lookup`, `reader-listen`, `sync`, `library-3d-walk`, and `comic-spread`.

## Crash reports

- To turn the addresses of a Mac crash report into names and lines, take the dSYM from the Xcode archive of that build (`tools/make-app --store` writes it) and run `atos -o <archive>/dSYMs/readwyn.dSYM/Contents/Resources/DWARF/<file> -arch arm64 -l <load address> <address> ...`. A report of the panic hook gives the load address in its line `Load address`.
- The tests of `crates/ryn-platform/src/crash.rs` do not run the hook inside the GPUI app. If you change the hook, check it in the macOS VM:
  1. Run `tools/readwyn-vm deploy`.
  2. Make a library with a book: `check new-library NAME`, `fixtures`, and `check add FILE` of `tools/readwyn-vm`.
  3. Run `tools/readwyn-vm run RYN_TEST_PANIC=main`. The command must fail, because the app ends, and a new report must exist.
  4. Run `tools/readwyn-vm run`. It must show the crash card.

## Quick Look: the limits of macOS

- Quick Look matches `QLSupportedContentTypes` (`macos/preview/Info.plist`) by the exact type. If a file has a type that only conforms to a listed type, macOS does not use the Readwyn extension and shows the generic preview.
- The App Sandbox stops a Quick Look extension from opening an app (the `lsopen` operation). An "Open with Readwyn" button that `macos/preview/ReadwynPreview.m` draws in its view could therefore not work.

## Quick Look: check a change

- `tools/readwyn-vm capture` does not cover the Quick Look panel, because Finder owns it. Check a change of `macos/preview/` by hand in the macOS VM:
  1. Copy the books into `~/Documents`.
  2. Run `tools/readwyn-vm app`, with `--sandbox` or `--release` if the check needs that build.
  3. Start the app once, and quit it. Before that, macOS does not know the extension: Space shows the generic preview with no error, and `pluginkit -a` does not repair it.
  4. Run `pkill -x ReadwynPreview`, because a running extension process keeps the old code.
  5. Check that `pluginkit -m -p com.apple.quicklook.preview` lists the Readwyn extension. Do not use `qlmanage -m` as proof: it lists only old generators.
- To capture the panel in the macOS VM:
  1. Run `tools/readwyn-vm hold`.
  2. For each book, select it with `launchctl asuser $(id -u admin) open -R FILE` in the guest, and wait 2 s.
  3. Run `tools/readwyn-vm do key space pause 3 capture OUT.png key esc`. The Esc is necessary: if a panel is open, Space only closes it, also for another file.

  Do not open the panel with `qlmanage -p`: it can stand behind Finder.
- To compare the panel with its board:
  1. Make an EPUB with the cover and the values of the board.
  2. Run `tools/render-board 1280 800 FinderQuickLook`, and `tools/render-board --dark 1280 800 FinderQuickLook`.
  3. Crop both pictures to the body below the bar, which macOS draws.
  4. Run `magick compare -metric AE -fuzz 25%`.
