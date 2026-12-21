# Quire

This folder holds the design system "Quire" of Readwyn: every board (`*.dc.html`), the shared CSS `quire.css`, the tokens `tokens.json`, and the index `canvas.json`. The boards came from the claude.ai Design canvas https://claude.ai/artifact/G1VgnXReU8G6AnfkwMR7vF. This folder is the copy that the work reads and changes (`docs/process.md`, "Design system").

## Files

- `<Name>.dc.html`: one board, a whole HTML page of one screen or state.
- `canvas.json`: the index of the canvas: the page, the title, and the place and size of each board. The width and height of a board are the size to render it at.
- `covers/<id>.jpg`: the covers of the sample books. A board names a cover as `/_blob/<id>`. `ryn-make-brand covers` draws each cover (`docs/ui/design-assets.md`, "The covers of the sample books"). No cover is a picture of the cover of a publisher. Do not put another picture into this folder.

## What is not here

- The pictures of the 3D library on the boards `Library3d*.dc.html`. A board names such a picture as `/_blob/<id>`, the ID of an image of the canvas. These pictures stay out of git. A board without them draws an empty box.
- `support.js`: the script of the canvas that each board loads. A browser draws a board without it.

## View and render the boards

`tools/view-boards [PORT]` opens the boards as a canvas. The server is `tools/serve` (`ryn-serve --boards`, `tools/serve/src/boards.rs`). `tools/render-board WIDTH HEIGHT Board...` renders boards to PNG; its header gives the options and the outputs. Take the width and the height from the board's entry in `canvas.json`.

## Change a board

- Change the board here, and commit it with the work that it designs.
- A new board gets an entry in `canvas.json` on the page of its screen (`each_board_has_its_entry_in_the_canvas` and `no_two_boards_of_a_page_overlap` of `tools/repo-rules`).
- The canvas is not changed from this repository. If the owner edits boards on the canvas, export them and replace the files here; compare the two before you replace a board that the work changed here.

## Read a board

- If `quire.css` and a board give different values, use `quire.css`.
- Read a board as the browser draws it, not by its classes: a later rule of `quire.css` can win over a class of the board. For example, `.inp` sets `font: inherit` after `.serif`, so a field `class="inp area serif"` is in the UI face.
- The text and the data on a board are samples. If a sample disagrees with what the app correctly shows (a version, a count), correct the board.
