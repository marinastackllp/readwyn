//! `fonts hide SCRIPT` and `fonts show SCRIPT`: the fonts of the system for a script, out
//! of the font folders of the VM and back.
//!
//! The app draws text with cosmic-text, whose font database reads the font folders
//! itself. A rule of fontconfig alone does not hide a font from it, so `hide` moves the
//! files out of every font folder, to `/var/lib/readwyn/hidden-fonts/<script>/` at their
//! full path, and lists each file in `moved.txt` there. `show` moves the files of the list
//! back. Both refresh the cache of fontconfig. A file is never deleted.

use crate::incus::Result;

/// A script of `fonts`: its name on the command line, the language of fontconfig whose
/// fonts it hides, and a letter that only a font of the script has. A font that has the
/// letter but not the whole language (a fallback font) is hidden too.
///
/// The Noto CJK files and Droid Sans Fallback hold the faces of Japanese, Simplified
/// Chinese, Traditional Chinese, and Korean, so `fonts hide japanese` hides the fonts of all
/// four, and a check of one CJK language without a font of the system is a check of all
/// four. `NotoSansTamilSupplement-Regular.ttf` stays after `fonts hide tamil`: it has only
/// the Tamil Supplement block (U+11FC0 to U+11FFF), no letter of the Tamil block, and
/// fontconfig does not list it for `ta`.
pub struct Script {
    pub name: &'static str,
    pub fc_lang: &'static str,
    pub letter: u32,
}

pub const SCRIPTS: &[Script] = &[
    Script {
        name: "tamil",
        fc_lang: "ta",
        // க, TAMIL LETTER KA.
        letter: 0x0B95,
    },
    Script {
        name: "japanese",
        fc_lang: "ja",
        // あ, HIRAGANA LETTER A.
        letter: 0x3042,
    },
    Script {
        name: "simplified-chinese",
        fc_lang: "zh-cn",
        // 们, the simplified form of the plural suffix.
        letter: 0x4EEC,
    },
    Script {
        name: "traditional-chinese",
        fc_lang: "zh-tw",
        // 們, the traditional form of the same suffix.
        letter: 0x5011,
    },
    Script {
        name: "korean",
        fc_lang: "ko",
        // 가, HANGUL SYLLABLE GA.
        letter: 0xAC00,
    },
];

pub fn script(name: &str) -> Result<&'static Script> {
    SCRIPTS.iter().find(|s| s.name == name).ok_or_else(|| {
        let names: Vec<&str> = SCRIPTS.iter().map(|s| s.name).collect();
        format!("unknown script {name}; one of {}", names.join(", "))
    })
}

/// The folder of the hidden fonts of a script in the VM.
pub fn hidden_dir(script: &Script) -> String {
    format!("/var/lib/readwyn/hidden-fonts/{}", script.name)
}

/// The shell words that list the font files of a script, one path for each line.
fn list(script: &Script) -> String {
    format!(
        "{{ fc-list ':lang={lang}' file; fc-list ':charset={letter:x}' file; }} | sed 's/: *$//' | sort -u",
        lang = script.fc_lang,
        letter = script.letter,
    )
}

/// The script of the VM that moves the font files of a script aside.
pub fn hide_script(script: &Script) -> String {
    format!(
        r#"set -euo pipefail
dir={dir}
mkdir -p "$dir"
touch "$dir/moved.txt"
{list} | while IFS= read -r file; do
    [[ -f "$file" ]] || continue
    mkdir -p "$dir$(dirname "$file")"
    mv "$file" "$dir$file"
    echo "$file" >>"$dir/moved.txt"
done
fc-cache -f >/dev/null
echo "hidden: $(grep -c . "$dir/moved.txt" || true) files in $dir"
{status}"#,
        dir = hidden_dir(script),
        list = list(script),
        status = status_script(script),
    )
}

/// The script of the VM that moves the font files of a script back.
pub fn show_script(script: &Script) -> String {
    format!(
        r#"set -euo pipefail
dir={dir}
if [[ -f "$dir/moved.txt" ]]; then
    while IFS= read -r file; do
        [[ -n "$file" && -f "$dir$file" ]] || continue
        mkdir -p "$(dirname "$file")"
        mv "$dir$file" "$file"
    done <"$dir/moved.txt"
    : >"$dir/moved.txt"
fi
fc-cache -f >/dev/null
{status}"#,
        dir = hidden_dir(script),
        status = status_script(script),
    )
}

/// The script of the VM that prints the fonts of a script that the system has.
pub fn status_script(script: &Script) -> String {
    format!(
        r#"count=$({list} | grep -c . || true)
echo "{name}: $count font files"
{list} | sed 's/^/  /'"#,
        list = list(script),
        name = script.name,
    )
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;
