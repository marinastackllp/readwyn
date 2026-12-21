//! "Search highlights and notes" and "Search my words" fold the Greek final sigma, so a
//! Greek word finds itself in another case (`docs/reading/search.md`, "Matching rules", rule 1;
//! `docs/features.md` rows 10 and 17).

use ryn_api::notebook::matches_query;

#[test]
fn the_notebook_search_folds_the_final_sigma() {
    // The fold of `docs/reading/search.md`, rule 1 (`ryn_search::fold`), on the final sigma.
    assert!(
        matches_query("ΛΌΓΟΣ", "λόγος"),
        "a highlight \"ΛΌΓΟΣ\" is not found by the query \"λόγος\""
    );
    assert!(
        matches_query("ςοφια", "ΣΟΦΙΑ"),
        "a highlight \"ςοφια\" is not found by the query \"ΣΟΦΙΑ\""
    );
    // The same word in a sentence of a highlight, as a reader types it.
    assert!(
        matches_query("Ο ΛΟΓΟΣ ΤΗΣ ΚΑΡΔΙΑΣ", "λογος της"),
        "the Notebook search misses Greek words that end in a final sigma"
    );
}
