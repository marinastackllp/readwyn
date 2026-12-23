//! A rule of fontconfig does not hide a font from the app: cosmic-text reads the font folders
//! itself. So `hide` moves the files.

use crate::incus::Result;

/// The letter also finds a fallback font that has the letter but not the whole language.
/// The Noto CJK files and Droid Sans Fallback hold the faces of all four CJK entries, so `hide` of
/// one hides all four.
pub struct Script {
    pub name: &'static str,
    pub fc_lang: &'static str,
    pub letter: u32,
}

pub const SCRIPTS: &[Script] = &[
    Script {
        name: "tamil",
        fc_lang: "ta",
        letter: 0x0B95,
    },
    Script {
        name: "japanese",
        fc_lang: "ja",
        letter: 0x3042,
    },
    Script {
        name: "simplified-chinese",
        fc_lang: "zh-cn",
        letter: 0x4EEC,
    },
    Script {
        name: "traditional-chinese",
        fc_lang: "zh-tw",
        letter: 0x5011,
    },
    Script {
        name: "korean",
        fc_lang: "ko",
        letter: 0xAC00,
    },
];

pub fn script(name: &str) -> Result<&'static Script> {
    SCRIPTS.iter().find(|s| s.name == name).ok_or_else(|| {
        let names: Vec<&str> = SCRIPTS.iter().map(|s| s.name).collect();
        format!("unknown script {name}; one of {}", names.join(", "))
    })
}

pub fn hidden_dir(script: &Script) -> String {
    format!("/var/lib/readwyn/hidden-fonts/{}", script.name)
}

fn list(script: &Script) -> String {
    format!(
        "{{ fc-list ':lang={lang}' file; fc-list ':charset={letter:x}' file; }} | sed 's/: *$//' | sort -u",
        lang = script.fc_lang,
        letter = script.letter,
    )
}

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
