# Design assets

This document gives the rules and the known traps of the tools that make the design assets. `docs/process.md`, "Design system", gives the rules of the design system.

## The logo

- `cargo run --release -p ryn-make-brand` (`tools/make-brand`) makes the assets of `design/brand/` and `crates/ryn-ui/assets/icons/mark.svg`. Its module comment gives what it writes, what it needs, and its check.
- `ryn-make-brand` prints each file in its folders that it did not write. If no asset needs such a file, remove it.
- The app embeds the flat icon of each accent at 512 px (the Dock) and at 256 px (About Readwyn), not at 1024 px: 512 px is the largest Dock tile on a Retina display, and the five 1024 px PNGs would add about 390 KB to the app binary. The 1024 px PNG stays for the download page of readwyn.com and as a brand asset.

## The accent icons

The app downloads the icon of each accent but Cobalt (`docs/storage.md`, "Accent icons"). `tools/make-brand/src/publish.rs` gives what `cargo run --release -p ryn-make-brand -- publish-icons OUT` writes. The test `make_app_compiles_the_bundle_icon_with_the_same_options` checks that it gives `actool` the options of the bundle icon of `tools/make-app`.

- The module comment of `publish.rs` gives why the tool runs only for a changed icon. Upload each file of `OUT/icons/` before a build with the new table ships.
- Upload: each file to the key `icons/<sha256>` of the R2 bucket `readwyn-downloads`, with `Cache-Control: public, max-age=31536000, immutable`: `PUT https://api.cloudflare.com/client/v4/accounts/<account>/r2/buckets/readwyn-downloads/objects/icons/<sha256>`, with the API token of `infrastructure/landing-page` (`infrastructure/pulumi -C infrastructure/landing-page config get cloudflare:apiToken`). Check each file: download it from `https://downloads.readwyn.com/icons/<sha256>` and compare its SHA-256.

## The device drawings

`cargo run --release -p ryn-make-brand -- devices` writes the drawings of the reading devices that the device box shows. Its module comment gives the rules.

## The covers of the sample books

`cargo run --release -p ryn-make-brand -- covers` draws `design/quire/covers/`, the covers of the sample books of the boards and of the captures. Its module comment gives the rules. No picture of the cover of a publisher goes into the repository or into a capture.

## The fonts of the scripts

### The fonts

`tools/make-fonts/src/scripts/sources.rs` gives the sources (the variable Noto fonts of google/fonts, pinned by SHA-256), the faces of each script, and the licence file of each face.

- Every font uses the SIL Open Font License 1.1. The licence of the Noto CJK sans fonts reserves the font name "Source": the names of the faces never use "Source". The licences reserve no name of the families of the sources, so the static faces keep the family of the source ("Noto Sans JP").
- Each package carries the licence files of the fonts, and the credits name Noto: `every_embedded_font_ships_with_its_licence` of `crates/ryn-app/tests/bundle.rs` and `each_package_carries_the_same_licences_of_the_fonts_and_the_credits_name_noto` of `tools/repo-rules`.

### The small fonts of the names

`tools/make-fonts/src/scripts/names_font.rs` gives what the small font of each script holds. Each small font has a family of its own (`Script::names_family`), so it never stands in for a font of the system. `the_small_fonts_stay_small` fails if a text that is not a name or an offer enters the small fonts, and `crates/ryn-ui/src/languages/names_font_tests.rs` fails if a character is missing.

### The tool

`tools/make-fonts/src/scripts/mod.rs` gives the commands of `ryn-make-fonts scripts` (`publish`, `names`) and the layout of SOURCE_DIR. Run them with `cargo run --release -p ryn-make-fonts -- scripts ARGS`.

- Keep SOURCE_DIR in `.design-cache/script-fonts/`, outside git.
- The same sources give the same bytes.
- After `publish`, upload each file of `OUT/fonts/` to the key `fonts/<sha256>`, as "The accent icons" gives for the icons, with `Content-Type: font/ttf`. Check each file by a download. Then commit the table. The table that the app pins is the table of the files on the server.
- Run `names` again when a name of a language, a name of a script, or an offer changes in `locales/`, or when a translation in Tamil, Japanese, Chinese, or Korean is added. Do not edit the small fonts by hand.
- Run both commands on the build server or in its container, not on this Mac.

### Known traps

The module docs of `tools/make-fonts/src/scripts/mod.rs` (a binary of the tool that was built earlier) and `crates/ryn-ui/src/languages/system_fonts.rs` (a font of the same family), and `DROPPED` of `tools/make-fonts/src/scripts/names_font.rs` (`vmtx`), give three traps.

- The `OFL.txt` of Noto Serif JP, SC, TC, and KR breaks the line in "SIL Open Font License, Version 1.1". `crates/ryn-app/tests/bundle.rs` compares the words of a licence, not its lines.
- Until the owner runs `pulumi up` of `infrastructure/landing-page`, the cache rule of `fonts/` is not on Cloudflare: a download answers `cf-cache-status: DYNAMIC`, and each request reaches R2.

## The music of year in review

`crates/ryn-ui/assets/music/year-in-review.mp3` is the music of the story of year in review (`docs/reading/stats.md`, "The story plays"). `crates/ryn-ui/assets/music/README.md` gives its title, its authors, its source, its licence, and the SHA-256 of the downloaded file. The module doc of `crates/ryn-ui/src/stats/music.rs` gives its format, and `the_track_decodes_to_a_loop_of_108_seconds` checks its loop.

- The music of the app is public domain (CC0) only. "Royalty free", the Pixabay Content License, and CC BY are not enough: the page of the source must give CC0 or a public-domain dedication for that track.
- Readwyn has no tool that makes the file. Make it with `oggdec` (vorbis-tools) and LAME 3.100. To run them without an installation, unpack the packages with `apt-get download` and `dpkg -x`; LAME also needs `libsndfile1`, `libopus0`, and `libmpg123-0t64` in `LD_LIBRARY_PATH`. Then run `oggdec -o loop.wav bluebonnet_in_b_major_looped_0.ogg`, then `lame -b 64 -q 0 loop.wav year-in-review.mp3`. LAME writes the LAME tag with the delay and the padding of the encoder.

## The tokens

`crates/ryn-ui/assets/design/tokens.json` is a copy of `design/quire/tokens.json`. If the tokens change, do these steps:

1. Copy the file again.
2. Run `tools/site assets MAC LINUX` (`docs/website/site.md`, "Commands"). A test of `tools/site-tools` compares `site/static/css/tokens.css` with the tokens.
3. Run the tests.

## The boards

`design/quire/README.md`, "View and render the boards", gives `tools/view-boards` and `tools/render-board`.
