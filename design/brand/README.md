# Readwyn brand assets

`tools/make-brand` makes every file in this folder and `crates/ryn-ui/assets/icons/mark.svg`. Its module comment and `docs/ui/design-assets.md`, "The logo", give what it writes. Do not edit an asset by hand. To change an asset, change the program and run it again:

```bash
cargo run --release -p ryn-make-brand
```

## The logo

| Part | Definition |
|---|---|
| Mark | The "Bookmark W": a ribbon bookmark. Its notched end is a W, and the middle point of the W is shorter than the two outer tips. The outer corners are round. The two inner corners of the W are sharp. |
| Wordmark | `readwyn` in lowercase, Manrope Bold. The letters are outlines, so no font is necessary. |
| Lockup | The mark hangs in front of the wordmark. The top of the mark is at the cap height, and the tails of the mark drop below the baseline. |
| App icon | The mark in the `on-accent` colour of an accent on a lit gradient of that `accent`. |

### Colours

The app has five accents (the design system Quire, `crates/ryn-ui/assets/design/tokens.json`). The icon and the lockup follow the accent that the user chose.

### Use

- Keep clear space around the lockup that is equal to the height of the mark, or more.
- Do not show the mark smaller than 12 px tall. Do not show the lockup narrower than 80 px.
- Do not stretch, rotate, outline or recolour the mark outside the colours of the accents.
- Put an accent lockup only on a white ground. On other backgrounds, use the black or white lockup.

## How the app uses the icons

`crates/ryn-ui/src/app_icon.rs` (the running app), `macos/dock-tile/ReadwynDockTile.m` (the closed app), and `macos/icon-helper/` (the accent icon helpers) give how the Dock icon follows the accent and the icon style of the system. These facts of macOS are not in the code:

- The Dock loads the Dock tile plug-in only for an app that is in the Dock ("Keep in Dock"). The Dock does not load the plug-in of an app that has never run ("not trusted for binding" in the Dock log). After the first start of the app, the plug-in loads at the next login or Dock restart. At the first install, macOS shows the notification "Readwyn added 1 Dock tile extension".
- Apps with a Dock tile plug-in are not allowed in the Mac App Store.
- In the icon styles Clear and Tinted, the five accents look the same: these styles take the colour out of every icon.
- GPUI runs the main dispatch queue. The delayed calls of AppKit (`performSelector:afterDelay:`) wait in GPUI for the next event, so a delayed call of the app goes on the main dispatch queue.
