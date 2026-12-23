use ryn_api::notebook::matches_query;

#[test]
fn the_notebook_search_folds_the_final_sigma() {
    assert!(
        matches_query("ΛΌΓΟΣ", "λόγος"),
        "a highlight \"ΛΌΓΟΣ\" is not found by the query \"λόγος\""
    );
    assert!(
        matches_query("ςοφια", "ΣΟΦΙΑ"),
        "a highlight \"ςοφια\" is not found by the query \"ΣΟΦΙΑ\""
    );
    assert!(
        matches_query("Ο ΛΟΓΟΣ ΤΗΣ ΚΑΡΔΙΑΣ", "λογος της"),
        "the Notebook search misses Greek words that end in a final sigma"
    );
}
