# PDF conversion report

This file compares Readwyn's PDF to EPUB 3 conversion with the calibre baseline on the 50 PDFs of `corpus/pdf/`. `docs/conversion/pdf.md` defines the corpus, the baseline, and the measures. `cargo run --release -p ryn-pdf-eval --bin pdf-report` makes this file. `tools/pdf-baseline` writes the baseline to `corpus/pdf/baseline.json`. The baseline comes from ebook-convert (calibre 9.15.0).

## Summary

| Measure | Readwyn | Baseline | Condition |
|---|---|---|---|
| Total word error rate (%) | 9.15 | 36.81 | Readwyn ≤ baseline: met |
| Total word error rate (%) without the books where calibre gave no book (pg31552) | 8.68 | 10.37 | (for information) |
| Mean paragraph-break F1 (50 books) | 0.753 | 0.587 | Readwyn ≥ baseline: met |
| Mean heading recall (42 books) | 0.912 | 0.145 | Readwyn ≥ baseline: met |
| Mean TOC coverage (28 books) | 0.990 | 0.727 | Readwyn ≥ baseline: met |
| Mean image coverage (25 books) | 1.000 | 0.859 | Readwyn ≥ baseline: met |
| Books with a word error rate ≤ baseline | 47 of 50 | | At least 45: met |
| Books with a word error rate ≤ baseline + 0.5 percentage points | 50 of 50 | | All: met |
| Books converted faster than calibre | 50 of 50 | | All: met |

The baseline engine `none` means that calibre gave no book within the time limit (`docs/conversion/pdf.md` section 4).

Each mean counts only the books where Readwyn and the baseline both have the measure (`docs/conversion/pdf.md` section 5).
