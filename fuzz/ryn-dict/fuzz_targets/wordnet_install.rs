#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_dict::Dictionary;
use ryn_dict::wordnet::WordNet;

/// The most words of the input that the target looks up after an install.
const WORDS: usize = 24;

// Input: the bytes of a download of Open English WordNet (the WN-LMF XML file, plain or
// gzip). The target installs them into one folder in the temporary folder, which it
// overwrites on each run and never deletes. If the install succeeds, the target looks up
// the words of the input, as single words, as phrases, and at positions of the input as a
// paragraph, so that the records of the index reach the entry and the lookup.
fuzz_target!(|data: &[u8]| {
    let dir = std::env::temp_dir().join(format!(
        "ryn-dict-fuzz-{}-wordnet_install",
        std::process::id()
    ));
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    let dictionary = WordNet::new(&dir);
    let Some(offline) = dictionary.offline() else {
        return;
    };
    let mut reader: &[u8] = data;
    if offline.install(&mut reader).is_err() {
        return;
    }
    let _ = dictionary.available();
    let _ = offline.disk_size();
    let _ = offline.installed_at();

    let text = String::from_utf8_lossy(data);
    let words: Vec<&str> = text
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-'))
        .filter(|w| !w.is_empty())
        .take(WORDS)
        .collect();
    for word in &words {
        let _ = dictionary.entry(word);
    }
    for pair in words.windows(2) {
        let _ = dictionary.entry(&pair.join(" "));
    }
    let paragraph: String = text.chars().take(4096).collect();
    let chars: Vec<char> = paragraph.chars().collect();
    let mut looked = 0;
    for (i, c) in chars.iter().enumerate() {
        if looked >= WORDS {
            break;
        }
        let starts = c.is_alphanumeric() && (i == 0 || !chars[i - 1].is_alphanumeric());
        if starts {
            let _ = dictionary.look_up(&paragraph, i);
            looked += 1;
        }
    }
    let _ = dictionary.look_up(&paragraph, chars.len() + 1);
});
