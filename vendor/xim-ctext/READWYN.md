# xim-ctext 0.3.0 with the Readwyn patch

This folder is xim-ctext 0.3.0 from crates.io (MIT) with one change. The workspace uses it through `[patch.crates-io]` in the root `Cargo.toml`. GPUI reaches it on Linux through `zed-xim`, its client of the input methods of X11. The package of crates.io has no licence file: `LICENSE` is the file of `zed-xim` 0.4.0-zed, which comes from the same repository (https://github.com/Riey/xim-rs).

## The change: a decoder that takes any bytes

An input method of X11 sends a text as COMPOUND_TEXT: "Compound Text Encoding" of the X Consortium. `zed-xim` calls `compound_text_to_utf8(..).expect(..)` for a commit, for a preedit, and for the reply of a reset, so an error of the decoder ends the app. xim-ctext 0.3.0 reads a text without an escape sequence as UTF-8, but it is ISO 8859-1. It knows two escape sequences: UTF-8 and JIS X 0208. IBus sends `ß` as `DF`, `ä` as `E4`, `€` as `1B 2D 62 A4`, and the preedit of the dead acute key as `B4`: each one closed Readwyn, and so did Korean, `1B 24 28 43` (2026-12-22).

`src/decode.rs` replaces the decoder:

- The result is always `Ok`. A part that the decoder cannot read is not in the text, and the rest is. The log gets the kind of the loss (`Loss`), never the text or its bytes: what a person types is private.
- It keeps the two sets of characters (GL and GR) of the specification apart. It knows ASCII, JIS X 0201, the parts of ISO 8859 that `encoding_rs` has, GB 2312, JIS X 0208, JIS X 0212, KS C 5601, and UTF-8. It does not know CNS 11643 and the extended segments (`ESC % /`).
- The characters `〜`, `‖`, and `−` of JIS X 0208 are those of Xlib. `encoding_rs` gives the ones of Microsoft.

On 2026-12-22, the decoder gave back each character of the Basic Multilingual Plane from the bytes that `Xutf8TextListToTextProperty` of Xlib makes of it. Xlib used no set that the decoder does not know.

The changed files: `src/lib.rs`, `src/decode.rs` (new), and `Cargo.toml` (`log`). The tests are `crates/ryn-platform/tests/compound_text.rs`: no command of the workspace runs the tests of a crate of `vendor/`.

## When this folder can go

xim-ctext 0.5.1 decodes most of these sets, but it does not remove the fault: `zed-xim` 0.4.0-zed asks for 0.3, it gives an error for a set that it does not know and for broken UTF-8, and zed-xim 0.3.0 and xim 0.6.0 still panic on an error. Remove this folder when GPUI uses a client that does not end the app on an error, and the tests above pass with its decoder.
