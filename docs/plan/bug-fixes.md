# Plan: fix the last bug of the check of December 2026

A check of the whole code on 2026-12-22 and 2026-12-23 found 1,303 bugs. One is open: `docs/plan/bugs/0385-p0841-1.md`. Only a test on a real GPU can prove it. It concerns a tool for developers, not the app.

## Questions for the owner

Open questions: none

## The steps

Do this work on a Mac, not in a container or a VM.

1. Read the document of the bug. Its line numbers are those of the commit `7b62e1120eb99d2de957dc6ca419a22ada72ef73`: search for the name of the function.
2. Write the test that the document describes. Run it on the Mac, and see it fail.
3. In `bench` of `crates/ryn-render3d-demo/src/main.rs`, call `renderer.wait_for_light();` directly after `Renderer::with_default_device`. Run the test again.
4. Delete the document of the bug and this plan in the commit of the fix.

## Completion checks

1. The test failed before the fix and passes after it.
2. `docs/plan/bugs/` and this plan are gone from `origin/main`.
