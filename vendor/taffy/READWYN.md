# taffy 0.9.0 with the Readwyn patch

This folder is taffy 0.9.0 from crates.io with five changes. GPUI uses taffy for its layout. The workspace uses this folder through `[patch.crates-io]` in the root `Cargo.toml`.

The crate states its licence in `Cargo.toml`: MIT. The crate archive on crates.io has no licence file. `LICENSE.md` is the licence file of the taffy repository at tag `v0.9.0` (https://github.com/DioxusLabs/taffy). `.cargo_vcs_info.json` names the commit of the taffy repository.

## The change: a cache entry matches only its own known dimensions

Taffy keeps a cache for each node. An entry records the known dimensions and the available space of a layout request, and the size that the request gave. Taffy 0.9 takes an entry for a later request if each known dimension of the request is equal to the known dimension of the entry, or to the size that the entry gave.

The second rule is wrong if the size of the entry is not a fixed point, that is, if a layout at that size gives another height. Two cases occur in Readwyn:

- A min-content request. Under a min-content width, a wrapping flex row puts each item on its own line. The node is then as wide as its widest child, and much taller. A later request at that width as a known width got the tall height.
- A size that `max_size` clamped after the content was laid out at another width. A flex column measures its items at the available width, then clamps its own width. A later request at the clamped width got the height of the content at the other width.

On the book screen, when the window made the column exactly as wide as the min-content width of the Overview tab, the tab was 130 px taller than its content. This happened at 1074 px with a long description (clamped to 540 px) and at 970 px with a description of one line. Each case needs only one window width, so a change at each `max_w` cannot remove the class of defect.

The patch removes the second rule. An entry matches a request only if the known dimensions are equal. As before, an unknown dimension also needs an equal available space. This makes each cached result the result of the same request.

The changed file: `src/tree/cache.rs`, `Cache::get`. The change carries a comment that starts with "Readwyn:".

## Cost

Without the second rule, taffy computes more nodes again. A headless measurement of the layout time per frame (release build, `NoopTextSystem`, 1280 × 800) gave these times with taffy 0.9 and with the patch:

| Screen | taffy 0.9 (ms) | Patch (ms) |
|---|---:|---:|
| Library grid, 400 books | 0.12 | 0.18–0.23 |
| Book, Overview | 0.11 | 0.16–0.18 |
| Book, Details | 0.15 | 0.22–0.34 |
| Book, Highlights, 30 highlights | 0.91–0.96 | 1.6–1.8 |
| Reader | 0.02 | 0.03 |

## Tests

The test `a_column_at_the_width_that_it_gave_before_is_laid_out_again` of `readwyn_measure_tests` in `src/tree/taffy_tree.rs` asks a column for its size without a width, and then at the width that it gave. With the second rule, the column kept the height of its text on one line. To run it: `cargo nextest run -p taffy --lib readwyn_measure`.

The headless tests `the_*_tab_ends_at_its_last_child` in `crates/ryn-ui-layout/tests/reading/book.rs` open each tab of the book screen at 8 window widths. At each width, the tab and the column end at the bottom of their last child, and the scroll range ends at that bottom plus the page padding. On 2026-12-30, a run at each width from 960 to 1320 px with the second rule failed at 988 and 1158 px (Overview), 1095 and 1158 px (Overview with a short text, Review), and 1260 px (Highlights). The 8 widths include these four widths.

To check the whole change, compare this folder with the crate in the cargo registry.

## The change: a measure stores no layout

Taffy lays out a node in one of two run modes. `RunMode::PerformLayout` computes the final layout: the node stores the size and the place of each child (`set_unrounded_layout`) and keeps the result in its cache as its final layout. `RunMode::ComputeSize` (a measure) only asks for the size of a node. A parent measures a child to find its flex basis, its cross size, or the width of a block.

The block layout of taffy 0.9 runs `PerformLayout` on each child also in a measure, because it needs the margins of each child to compute its height. A flexbox does the same for a child with a baseline alignment. Such a layout inside a measure stored the layouts of the children and of their descendants. If a parent measured a block after the final layout of the block, at another width, the descendants kept the layout of the measure: nothing laid them out again.

On the sync screen of Readwyn, in Tamil on Windows (2026-12-16), the text of each direction card is in a block (`ui::sm`). The cards share a flex row that wraps. A block above the row (the scroll area of the page) was measured after the final layout of the cards. In that measure, the row had no definite width, so each card took the whole row: 920 px instead of 452 px. The block of the text then stored the text at the width of the whole row, 878 px. The card kept its size, and its text ran on one line under the next card and out of the window. A probe in the Windows VM found the order of the calls. The fonts of Linux gave another order of the calls, so the Linux captures did not show it.

The patch makes a measure free of side effects. `TaffyView::measures` counts the measures that the current call is inside (`TaffyView::compute_child_layout`). Inside a measure:

- `set_unrounded_layout` stores nothing;
- `cache_store` stores no final layout (`RunMode::PerformLayout`). A later layout that took such an entry would keep the layouts of the descendants, which the measure did not store.

A measure still stores its sizes (`RunMode::ComputeSize`) in the cache: a size has no effect on a stored layout. A layout inside a measure can still take a final layout from the cache. The final layout of each node thus comes from the last `PerformLayout` outside a measure, the one of its parent.

The changed file: `src/tree/taffy_tree.rs`. The changes carry a comment that starts with "Readwyn:".

### Cost

A layout inside a measure no longer fills the cache of final layouts, so the final layout computes these nodes again. A headless measurement of the time of a whole frame (release build, `NoopTextSystem`, 1280 × 800, 1000 frames, two runs of each) gave:

| Screen | taffy with the first change (ms) | Patch (ms) |
|---|---:|---:|
| Library grid | 1.73–2.35 | 2.05–2.09 |
| Sync, with a Kobo | 2.81 | 3.22 |

### Tests

The tests `readwyn_measure_tests` in `src/tree/taffy_tree.rs`:

- `a_measure_of_a_block_keeps_the_layout_of_its_children`: a block laid out at 400 px, then measured at 900 px, keeps its text at 400 px. With taffy 0.9 the text had 900 px.
- `a_layout_after_a_measure_lays_out_the_text_again`: a block in a block, laid out at 400 px, measured at 900 px, then laid out at 900 px, has its text at 900 px. Without the rule of the cache, the inner block took its final layout from the measure, and its text kept 400 px.

To run them: `cargo nextest run -p taffy --lib readwyn_measure`.


## The change: a measure computes each request once

A layout inside a measure is not a final layout, so the change above stores it in no cache. A block performs the layout of each child in a measure, so a node in n nested boxes was laid out again for each measure of each box around it. The sheet "Edit details" of Readwyn laid out each node about 34 times in one frame.

`Cache::measured` keeps the result of each request inside a measure with its whole input (`LayoutInput`). A later request inside a measure takes the result only if the whole input is equal. A layout outside a measure never takes it, so each final layout still stores the layouts of the descendants.

A text of GPUI that gets no width gives the size of its last layout, so the same request can have another result later. If the measure function of a leaf gives another size than its last one, `Cache::drop_measured` drops the kept results of the leaf and of each node around it. A result is not kept if a leaf in the node changed during its request.

The changed files: `src/tree/cache.rs` (`Cache::get_measured`, `Cache::store_measured`, `Cache::leaf_size_changes`, `Cache::drop_measured`), and `src/tree/taffy_tree.rs` (`TaffyView::compute_child_layout`). The changes carry a comment that starts with "Readwyn:".

The test `a_text_in_more_boxes_is_not_measured_more_times` of `readwyn_measure_tests` counts the measures of a text in 4 and in 8 nested boxes. The test `a_box_follows_a_text_that_gives_its_last_size` asks a box again after its text changed. To run them: `cargo nextest run -p taffy --lib readwyn_measure`.

## The change: an auto margin keeps the gaps

A flex row gives its free space to the auto margins of its items, if it has room left after its items grew or shrank (`distribute_remaining_free_space` of `src/compute/flexbox.rs`). Without auto margins, `justify_content` places the items, and each item after the first gets the gap before it in `offset_main`. Taffy 0.9 set no `offset_main` when the row had auto margins, so the row lost all its gaps: the items stood against each other, and the auto margin took the room of the gaps too.

In Readwyn, the title cell of a selected row of the library list has the cover, the title, and the check, with gaps of 12 px and an auto margin before the check. The title grows to at most 260 px. If the cell is wider than the three items at that width, the row has room left, and the title stood against the cover. In Japanese on Windows (2026-12-16) the table gave the title cell 350 px at 1280 px, and the selected rows showed the title against the cover (W16 of the Windows captures). In the English and Tamil captures the cell was narrower, so the title took the whole room and no room was left.

The patch sets `offset_main` of each item after the first to the gap, in the order of the layout (reversed for a reversed row), before the auto margins take the free space. The free space already has the gaps taken off, so the margins and the gaps fill the row.

The changed file: `src/compute/flexbox.rs`, `distribute_remaining_free_space`. The change carries a comment that starts with "Readwyn:".

### Tests

The tests `readwyn_auto_margin_tests` in `src/tree/taffy_tree.rs` lay out a row of 400 px with gaps of 12 px: a box of 30 px, a box that grows to 260 px, and a box of 14 px with an auto margin. The boxes start at 0, 42, and 386 px; in a reversed row at 370, 98, and 72 px. With taffy 0.9 the second box started at 30 px. The test `a_selected_row_keeps_the_gap_after_its_cover_at_each_width` of `crates/ryn-ui-layout/tests/checks/library.rs` checks the row of the list from 960 to 1700 px.

To run them: `cargo nextest run -p taffy --lib readwyn`.

## The change: no dev-dependencies and no examples

`cargo nextest run -p taffy` refuses a crate that has dev-dependencies and is not a member of the workspace. It also builds each example. The patch removes `[dev-dependencies.serde_json]`, the folder `examples/`, and each `[[example]]` of `Cargo.toml`: no test of the crate uses `serde_json`, and Readwyn runs no example of taffy. The step `nextest` of `GATE` (`tools/land-tool/src/land.rs`) runs the tests of the crate with `--package=taffy`.
