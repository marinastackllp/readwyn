use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use ryn_tts::TtsError;
use ryn_tts::catalog::{self, Engine};
use ryn_tts::phonemes;

use crate::ipa;
use crate::pronounce::{prepare_report, sentences};

pub struct Language {
    pub tag: &'static str,
    pub espeak: &'static str,
    pub books: &'static [&'static str],
}

pub const LANGUAGES: &[Language] = &[
    Language {
        tag: "en-US",
        espeak: "en-us",
        books: &[
            "epub2.0/pride-and-prejudice-pg1342wb20090324.epub",
            "epub2.0/great-expectations-pg1400wb20090325.epub",
            "epub2.0/the-adventures-of-tom-sawyer-pg74wb20090325.epub",
            "source-epubs/alices-adventures-in-wonderland-rackham-pg28885.epub",
        ],
    },
    Language {
        tag: "es-ES",
        espeak: "es",
        books: &["mobi5/los-pazos-de-ulloa-mp18005wb20061116.mobi"],
    },
    Language {
        tag: "fr-FR",
        espeak: "fr-fr",
        books: &["mobi5/le-chevalier-de-maison-rouge-mp18006wb20061116.mobi"],
    },
    Language {
        tag: "pt-BR",
        espeak: "pt-br",
        books: &[],
    },
    Language {
        tag: "pt-PT",
        espeak: "pt",
        books: &[],
    },
    Language {
        tag: "sv-SE",
        espeak: "sv",
        books: &[],
    },
];

pub struct Options {
    pub tools: PathBuf,
    pub corpus: PathBuf,
    pub words: usize,
    pub out: PathBuf,
}

pub fn word_counts(text: &str) -> HashMap<String, (usize, usize)> {
    let mut counts: HashMap<String, (usize, usize)> = HashMap::new();
    for raw in text.split_whitespace() {
        let w = raw.trim_matches(|c: char| !c.is_alphabetic());
        if w.is_empty() || !w.chars().all(char::is_alphabetic) {
            continue;
        }
        let lower = w.to_lowercase();
        let entry = counts.entry(lower.clone()).or_default();
        entry.0 += 1;
        if lower == w {
            entry.1 += 1;
        }
    }
    counts
}

pub fn frequent(counts: &HashMap<String, (usize, usize)>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts
        .iter()
        .filter(|(_, (_, lower))| *lower > 0)
        .map(|(w, (all, _))| (w.clone(), *all))
        .collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn espeak(voice: &str, word: &str) -> Result<String, String> {
    let out = Command::new("espeak-ng")
        .args(["-q", "--ipa", "-v", voice, "--", word])
        .output()
        .map_err(|e| format!("espeak-ng: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "espeak-ng: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

fn espeak_all(voice: &str, words: &[String]) -> Result<Vec<String>, String> {
    let threads = 8;
    let chunk = words.len().div_ceil(threads).max(1);
    std::thread::scope(|s| {
        let handles: Vec<_> = words
            .chunks(chunk)
            .map(|part| s.spawn(move || part.iter().map(|w| espeak(voice, w)).collect::<Vec<_>>()))
            .collect();
        let mut out = Vec::with_capacity(words.len());
        for h in handles {
            for r in h.join().map_err(|_| "an espeak-ng thread panicked")? {
                out.push(r?);
            }
        }
        Ok(out)
    })
}

/// The match must be the same as in `ryn_tts::engine::piper_ids`.
fn piper_dropped(ipa: &str, keys: &HashSet<String>, longest: usize) -> Vec<char> {
    let chars: Vec<char> = ipa.chars().collect();
    let mut dropped = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let found = (1..=longest.min(chars.len() - i))
            .rev()
            .find(|&len| keys.contains(&chars[i..i + len].iter().collect::<String>()));
        match found {
            Some(len) => i += len,
            None => {
                dropped.push(chars[i]);
                i += 1;
            }
        }
    }
    dropped
}

enum Inventory {
    Piper(HashSet<String>, usize),
    Kokoro(HashSet<char>),
}

impl Inventory {
    fn dropped(&self, ipa: &str) -> Vec<char> {
        match self {
            Inventory::Piper(keys, longest) => piper_dropped(ipa, keys, *longest),
            Inventory::Kokoro(vocab) => ipa.chars().filter(|c| !vocab.contains(c)).collect(),
        }
    }
}

fn inventory(folder: &Path, engine: Engine) -> Result<Option<Inventory>, String> {
    let read = |name: &str| {
        let path = folder.join(name);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok::<_, String>((path, text))
    };
    match engine {
        Engine::Piper => {
            let (path, text) = read("model.onnx.json")?;
            let json: serde_json::Value =
                serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            let keys: HashSet<String> = json["phoneme_id_map"]
                .as_object()
                .ok_or_else(|| format!("{}: no phoneme_id_map", path.display()))?
                .keys()
                .cloned()
                .collect();
            let longest = keys.iter().map(|k| k.chars().count()).max().unwrap_or(1);
            Ok(Some(Inventory::Piper(keys, longest)))
        }
        Engine::Kokoro => {
            let (path, text) = read("tokenizer.json")?;
            let vocab = ryn_tts::engine::kokoro_vocab(&text)
                .map_err(|e| format!("{}: {e:?}", path.display()))?;
            Ok(Some(Inventory::Kokoro(vocab.keys().copied().collect())))
        }
        Engine::Pocket => Ok(None),
    }
}

type Symbols = BTreeMap<char, (usize, Vec<String>)>;

type Drops = BTreeMap<(String, String), Result<Symbols, String>>;

fn dropped_symbols(
    inventory: &Inventory,
    texts: &[String],
    phonemes: impl Fn(&str) -> Result<String, TtsError>,
) -> Result<Symbols, String> {
    let marks = ['¿', '¡', '«', '»', '“', '”', '„', '‘', '’', '…'];
    let mut symbols = Symbols::new();
    for t in texts {
        let p = phonemes(t).map_err(|e| format!("“{t}”: {e:?}"))?;
        for c in inventory.dropped(&p) {
            if marks.contains(&c) {
                continue;
            }
            let e = symbols.entry(c).or_default();
            e.0 += 1;
            if e.1.len() < 3 && !e.1.contains(t) {
                e.1.push(t.clone());
            }
        }
    }
    Ok(symbols)
}

struct Sample {
    word: String,
    count: usize,
    plus: String,
    espeak: String,
    distance: usize,
}

struct LanguageResult {
    tag: &'static str,
    espeak: &'static str,
    source: String,
    words: usize,
    differ: usize,
    distance: usize,
    phonemes: usize,
    samples: Vec<Sample>,
    changes: Vec<((String, String), usize)>,
}

fn changes(a: &str, b: &str) -> Vec<(String, String)> {
    let (a, b) = (ipa::units(a), ipa::units(b));
    let (n, m) = (a.len(), b.len());
    let mut d = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in d[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=n {
        for j in 1..=m {
            d[i][j] = (d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]))
                .min(d[i - 1][j] + 1)
                .min(d[i][j - 1] + 1);
        }
    }
    let mut out = Vec::new();
    let (mut i, mut j) = (n, m);
    while i > 0 || j > 0 {
        if i > 0 && j > 0 && d[i][j] == d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]) {
            if a[i - 1] != b[j - 1] {
                out.push((a[i - 1].clone(), b[j - 1].clone()));
            }
            i -= 1;
            j -= 1;
        } else if i > 0 && d[i][j] == d[i - 1][j] + 1 {
            out.push((a[i - 1].clone(), String::new()));
            i -= 1;
        } else {
            out.push((String::new(), b[j - 1].clone()));
            j -= 1;
        }
    }
    out
}

pub fn show(tag: &str, text: &str) -> Result<(), String> {
    let piper = phonemes::for_piper(tag, None).and_then(|p| p.phonemes(text));
    let kokoro = phonemes::for_kokoro(tag).and_then(|p| p.phonemes(text));
    let voice = LANGUAGES
        .iter()
        .find(|l| l.tag.eq_ignore_ascii_case(tag))
        .map_or_else(|| catalog::primary(tag), |l| l.espeak.to_owned());
    println!("text:      {text}");
    println!("piper:     {:?}", piper.map_err(|e| e.to_string()));
    println!("kokoro:    {:?}", kokoro.map_err(|e| e.to_string()));
    println!("espeak-ng: {:?}", espeak(&voice, text));
    Ok(())
}

pub fn run(opts: &Options) -> Result<(), String> {
    prepare_report(&opts.out)?;
    let mut results = Vec::new();
    let mut drops = Drops::new();
    for lang in LANGUAGES {
        let primary = catalog::primary(lang.tag);
        let mut counts: HashMap<String, (usize, usize)> = HashMap::new();
        let mut used = Vec::new();
        for book in lang.books {
            let path = opts.corpus.join(book);
            let Some(format) = ryn_formats::detect_format(&path) else {
                return Err(format!("{}: unknown format", path.display()));
            };
            let text = ryn_formats::extract_text(&path, format)
                .map_err(|e| format!("{}: {e}", path.display()))?;
            for (w, (a, l)) in word_counts(&text) {
                let e = counts.entry(w).or_default();
                e.0 += a;
                e.1 += l;
            }
            used.push(format!("`corpus/{book}`"));
        }
        let source = if used.is_empty() {
            for (w, (a, l)) in word_counts(&sentences(&primary).join("\n")) {
                let e = counts.entry(w).or_default();
                e.0 += a;
                e.1 += l;
            }
            "no book in `corpus/`: the words of the test sentences".to_owned()
        } else {
            used.join(", ")
        };
        let list = frequent(&counts, opts.words);
        let words: Vec<String> = list.iter().map(|(w, _)| w.clone()).collect();
        eprintln!("{}: {} words from {source}", lang.tag, words.len());

        let plus = phonemes::for_piper(lang.tag, None).map_err(|e| e.to_string())?;
        let ours: Vec<String> = words
            .iter()
            .map(|w| {
                plus.phonemes(w)
                    .map_err(|e| format!("{} “{w}”: {e:?}", lang.tag))
            })
            .collect::<Result<_, _>>()?;
        let theirs = espeak_all(lang.espeak, &words)?;

        let mut result = LanguageResult {
            tag: lang.tag,
            espeak: lang.espeak,
            source,
            words: words.len(),
            differ: 0,
            distance: 0,
            phonemes: 0,
            samples: Vec::new(),
            changes: Vec::new(),
        };
        let mut change_counts: HashMap<(String, String), usize> = HashMap::new();
        for (i, (word, count)) in list.iter().enumerate() {
            let a = ipa::normalize(&ours[i]);
            let b = ipa::normalize(&theirs[i]);
            let d = ipa::distance(&a, &b);
            result.phonemes += ipa::units(&b).len();
            result.distance += d;
            if d > 0 {
                result.differ += 1;
                for c in changes(&a, &b) {
                    *change_counts.entry(c).or_default() += 1;
                }
                if result.samples.len() < 15 {
                    result.samples.push(Sample {
                        word: word.clone(),
                        count: *count,
                        plus: a,
                        espeak: b,
                        distance: d,
                    });
                }
            }
        }
        let mut cc: Vec<_> = change_counts.into_iter().collect();
        cc.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        cc.truncate(10);
        result.changes = cc;
        results.push(result);

        let mut texts: Vec<String> = words.clone();
        texts.extend(sentences(&primary).iter().map(|s| (*s).to_owned()));
        for voice in catalog::voices() {
            let ours = voice.tag == lang.tag
                || (lang.tag == "en-US" && catalog::primary(voice.tag) == "en");
            if !ours {
                continue;
            }
            let Some(pack) = catalog::pack(voice.pack) else {
                continue;
            };
            let key = (pack.id.to_owned(), voice.tag.to_owned());
            if drops.contains_key(&key) {
                continue;
            }
            let folder = opts.tools.join("tts").join("packs").join(pack.id);
            let symbols = match inventory(&folder, pack.engine) {
                Ok(None) => continue,
                Ok(Some(inv)) => {
                    let phonemizer = match pack.engine {
                        Engine::Kokoro => phonemes::for_kokoro(voice.tag),
                        _ => phonemes::for_piper(voice.tag, None),
                    }
                    .map_err(|e| e.to_string())?;
                    dropped_symbols(&inv, &texts, |t| phonemizer.phonemes(t))
                }
                Err(e) => Err(e),
            };
            if let Err(e) = &symbols {
                eprintln!("{} {}: not checked: {e}", pack.id, voice.tag);
            }
            drops.insert(key, symbols);
        }
    }
    let report = report(&results, &drops);
    std::fs::write(&opts.out, report).map_err(|e| format!("{}: {e}", opts.out.display()))?;
    eprintln!("wrote {}", opts.out.display());
    Ok(())
}

fn pct(a: usize, b: usize) -> String {
    format!("{:.1} %", 100.0 * a as f64 / b.max(1) as f64)
}

fn report(results: &[LanguageResult], drops: &Drops) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "### Difference per language\n");
    let _ = writeln!(
        s,
        "| Language | espeak-ng voice | Words | Words that differ | Mean edit distance per word | Phonemes that differ | Word list |"
    );
    let _ = writeln!(s, "|---|---|---:|---:|---:|---:|---|");
    for r in results {
        let _ = writeln!(
            s,
            "| {} | `{}` | {} | {} | {:.2} | {} | {} |",
            r.tag,
            r.espeak,
            r.words,
            pct(r.differ, r.words),
            r.distance as f64 / r.words.max(1) as f64,
            pct(r.distance, r.phonemes),
            r.source
        );
    }
    for r in results {
        let _ = writeln!(s, "\n### Samples in {}\n", r.tag);
        let _ = writeln!(
            s,
            "| Word | Times | piper-plus-g2p | espeak-ng | Distance |"
        );
        let _ = writeln!(s, "|---|---:|---|---|---:|");
        for x in &r.samples {
            let _ = writeln!(
                s,
                "| {} | {} | {} | {} | {} |",
                x.word, x.count, x.plus, x.espeak, x.distance
            );
        }
        let _ = writeln!(
            s,
            "\nThe most frequent changes (piper-plus-g2p → espeak-ng):\n"
        );
        let list: Vec<String> = r
            .changes
            .iter()
            .map(|((a, b), n)| {
                let a = if a.is_empty() { "∅" } else { a };
                let b = if b.is_empty() { "∅" } else { b };
                format!("{a} → {b} ({n})")
            })
            .collect();
        let _ = writeln!(s, "{}", list.join(", "));
    }
    let _ = writeln!(s, "\n### Symbols that a voice drops\n");
    let _ = writeln!(s, "| Pack | Tag | Symbol | Times | Examples |");
    let _ = writeln!(s, "|---|---|---|---:|---|");
    for ((pack, tag), symbols) in drops {
        let symbols = match symbols {
            Ok(symbols) => symbols,
            Err(e) => {
                let _ = writeln!(s, "| `{pack}` | {tag} | not checked: {e} | – | |");
                continue;
            }
        };
        if symbols.is_empty() {
            let _ = writeln!(s, "| `{pack}` | {tag} | none | 0 | |");
        }
        for (c, (n, examples)) in symbols {
            let shown: Vec<String> = examples
                .iter()
                .map(|e| {
                    let short: String = e.chars().take(40).collect();
                    format!("“{short}”")
                })
                .collect();
            let _ = writeln!(
                s,
                "| `{pack}` | {tag} | `{}` U+{:04X} | {n} | {} |",
                c.escape_debug(),
                *c as u32,
                shown.join(", ")
            );
        }
    }
    s
}

#[cfg(test)]
#[path = "compare_tests.rs"]
mod tests;
