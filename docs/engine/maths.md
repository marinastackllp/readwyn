# Maths

This document gives the rules of the maths of a book: the tree of a formula, the words that a screen reader and Listen speak, the parts for navigation, and the drawing. The crate `ryn-math` holds the tree, the words, the parts, and the layout of the drawing.

## The decisions of the owner

- The reader draws maths (MathML), and speaks it to a screen reader and in Listen.
- The words of a formula come from its structure. If the platform can carry the structure, the screen reader can also move inside the formula.
- The words are the clear words of the speech style (the module doc of `crates/ryn-math/src/speech.rs`): a part of more than one item starts and ends with its own words ("the fraction x plus 1, over 2, end fraction"), so that each wording has one meaning. The short words ("x plus 1, over 2") make x + y/2 and (x + y)/2 sound alike.

## The tree

The module doc of `crates/ryn-math/src/tree.rs`, `Kind::Other`, and `math_element` and `finish` of `crates/ryn-math/src/parse.rs` give the rules of the tree. The module doc of `crates/ryn-math/src/speech.rs` gives a formula with the wrong number of children.

## The description of the publisher

`description` in `crates/ryn-math/src/lib.rs` gives the sources of the description of the publisher, in their order. `Formula::words` and `Formula::parts` give what a formula with a description speaks.

## The speech style

The module doc of `crates/ryn-math/src/speech.rs` gives the rules of the speech style: the pauses, one item and a longer part, fences, functions, large operators, tables, operators, and `intent`. The table of the constructs stays here for the translators of `locales/*/math.ftl`:

| Construct | One item | More than one item |
|---|---|---|
| Fraction | "x over y" | "the fraction x plus 1, over 2, end fraction" |
| Common fraction (1 to 9 over 2 to 10) | "one half", "three quarters", "five eighths" | — |
| Square root | "square root of x" | "the square root of x plus 1, end root" |
| Root with an index | "cube root of x", "fourth root of x", "n-th root of x" | "the cube root of x plus 1, end root"; a long index: "the root with index n plus 1, of x, end root" |
| Superscript | "x squared", "x cubed", "x to the fourth power" (4 to 10), "x to the n", "x to the minus 1" | "x to the power n plus 1, end power" |
| Subscript | "x sub i" | "x with subscript i plus 1, end subscript" |
| Base with scripts | "x sub i squared" | "the quantity a plus b, end quantity, squared" |
| Absolute value, norm, floor, ceiling | "absolute value of x" | "the absolute value of x plus 1, end absolute value" |

## The table of words

The module docs of `crates/ryn-math/src/words.rs` and `crates/ryn-math/src/names.rs` give where the words of a formula and the names of MathML are.

- A translation of the words is a copy of `math.ftl` in the folder of the language. The rules of the speech (the order of the words, the pauses) stay English.

## The parts

`Formula::parts` (`crates/ryn-math/src/lib.rs`) gives a tree of `Part`s for navigation and for braille.

### What AccessKit carries

- AccessKit 0.25 (the version of `vendor/gpui`) has one role for maths, `Role::Math`. AccessKit maps it on macOS to a group with the subrole `AXDocumentMath`, and to the role Math on AT-SPI. AccessKit has no roles for a fraction, a root, or a script, and no properties for the parts of a fraction.
- The patch of `vendor/accesskit_macos` makes `Role::Math` a plain group (`vendor/accesskit_macos/READWYN.md`).
- `vendor/accesskit_macos` does not give the maths attributes of WebKit (`AXMathFractionNumerator`, `AXMathRootRadicand`, and the subroles `AXMath…`). The parts are groups ("The speech to a screen reader").

## The speech to a screen reader

`spoken_formulas` and `navigation_parts` (`crates/ryn-view/src/reader/structure.rs`), and `with_formula_words`, `PageGift::give_line` (the node of the role `Math`), and `give_part` in `crates/ryn-ui/src/reader/canvas_a11y.rs` give the words, the node, and the parts of a formula for a screen reader.

- Orca reads the text of the document, so it does not speak the parts of a display formula in its Say All.

## The drawing

`design/quire/ReaderMaths.dc.html` is the board of maths in the reader (Dark; `tools/render-board --light` gives Light). It shows formulas in the text and as display blocks: fractions, scripts, a square root and a cube root, a 2 by 2 matrix in parentheses, a sum with limits, and an integral. The style block of the board gives each measure, and the constants of `crates/ryn-math/src/layout.rs` copy them.

`Formulas::is_display` (`crates/ryn-view/src/reader/layout.rs`) gives the place of a display formula.

### The layout of a formula

`MathMeasure`, `takes_limits`, `Layout::operator`, `Layout::fence`, and `Layout::enclose` (`crates/ryn-math/src/layout.rs`), and `Kind::Phantom` (`crates/ryn-math/src/tree.rs`) give the rules of the layout.

### The formula in the reader

`Fragment::math`, `tokens`, `Formulas::drawing`, and `layout_lines` (`crates/ryn-view/src/reader/layout.rs`) give the formula as a unit of the text, its line breaks, its scale, and the height of its line.

## Checks

The capture `reader-maths` of `tools/readwyn-vm capture` shows the text and the formulas of `ReaderMaths.dc.html`. The sample book "The Keeper's Almanac" has them in the section "Sums and Roots" of chapter 3 (`docs/build-and-test.md`, "The sample books").

## Known traps

- A voice can say a lowercase letter alone as a word: "a" as the article. The words keep the letter.
- An italic θ of Literata looks like ϑ.
- VoiceOver speaks the name of each group in its read-all, also a group in a group. The parts of a formula as named groups therefore make the read-all say them after the words of the formula. Only a display formula gives its parts, and only the parts that add to its words.
- "move voiceover cursor to mouse pointer" of the Commander of VoiceOver cannot reach an element without a name ("Unable to move the VoiceOver Cursor to the item under the mouse"), and it reaches nothing on a page that does not show. Move the VoiceOver cursor through the document instead (`tell vo cursor to move right`, until its text starts with the line that you want).
