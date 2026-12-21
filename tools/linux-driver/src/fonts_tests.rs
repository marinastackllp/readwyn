use super::*;

#[test]
fn each_script_of_the_plan_is_known() {
    for name in [
        "tamil",
        "japanese",
        "simplified-chinese",
        "traditional-chinese",
        "korean",
    ] {
        assert_eq!(script(name).unwrap().name, name);
    }
    assert!(script("latin").is_err());
}

#[test]
fn the_letter_of_each_script_is_in_its_block() {
    let tamil = script("tamil").unwrap();
    assert!((0x0B80..0x0C00).contains(&tamil.letter));
    let korean = script("korean").unwrap();
    assert!((0xAC00..0xD7A4).contains(&korean.letter));
    let japanese = script("japanese").unwrap();
    assert!((0x3040..0x30A0).contains(&japanese.letter));
}

#[test]
fn hide_lists_the_fonts_by_language_and_by_letter_and_moves_them() {
    let text = hide_script(script("tamil").unwrap());
    assert!(text.contains("fc-list ':lang=ta' file"));
    assert!(text.contains("fc-list ':charset=b95' file"));
    assert!(text.contains("mv \"$file\" \"$dir$file\""));
    assert!(text.contains("dir=/var/lib/readwyn/hidden-fonts/tamil"));
    assert!(text.contains("fc-cache -f"));
    assert!(!text.contains("rm "));
}

#[test]
fn show_moves_the_files_of_the_list_back() {
    let text = show_script(script("korean").unwrap());
    assert!(text.contains("mv \"$dir$file\" \"$file\""));
    assert!(text.contains("done <\"$dir/moved.txt\""));
    assert!(text.contains("fc-cache -f"));
    assert!(!text.contains("rm "));
}
