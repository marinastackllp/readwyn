//! Converts each PDF of the corpus with Readwyn, measures it, and compares it with the
//! calibre baseline. Writes the summary to `docs/conversion/pdf-report.md`, and prints one
//! line for each book: its measures, its time, and the same of the baseline. The corpus is
//! `corpus/pdf` of the private files (`ryn_test_rules::private`), or the folder of
//! `--corpus`.
//!
//! Usage: `cargo run --release -p ryn-pdf-eval --bin pdf-report -- [--only N,N]
//! [--out DIR] [--no-write] [--corpus DIR]`. Build it in release mode: the summary
//! counts the books that convert faster than calibre, condition 8 of
//! `docs/conversion/pdf.md` section 9.
//!
//! The conversions run one at a time, so the times do not disturb each other.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Instant;

use ryn_pdf_eval::Measures;
use serde_json::Value;

struct Row {
    number: u64,
    title: String,
    ours: Measures,
    seconds: f64,
    base: Measures,
    base_engine: String,
    base_seconds: f64,
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn pct(v: f64) -> String {
    format!("{:.2}", v * 100.0)
}

fn opt(v: Option<f64>) -> String {
    v.map_or("–".to_owned(), |v| format!("{:.3}", v))
}

fn mean(values: impl Iterator<Item = Option<f64>>) -> Option<f64> {
    let values: Vec<f64> = values.flatten().collect();
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value_of = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let only: Option<Vec<u64>> =
        value_of("--only").map(|s| s.split(',').filter_map(|n| n.parse().ok()).collect());
    let out_dir = value_of("--out").map(PathBuf::from);
    let write = !args.iter().any(|a| a == "--no-write");

    let corpus = value_of("--corpus").map_or_else(
        || ryn_test_rules::private::tool_file("corpus/pdf"),
        PathBuf::from,
    );
    let read = |name: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(corpus.join(name)).expect(name))
            .expect("JSON")
    };
    let manifest = read("manifest.json");
    let baseline = read("baseline.json");
    let mut rows = Vec::new();
    for entry in manifest.as_array().expect("array") {
        let number = entry["number"].as_u64().unwrap_or(0);
        if only.as_ref().is_some_and(|o| !o.contains(&number)) {
            continue;
        }
        let Some(base) = baseline["books"]
            .as_array()
            .and_then(|b| b.iter().find(|b| b["number"].as_u64() == Some(number)))
        else {
            eprintln!("{number}: no baseline");
            continue;
        };
        let pdf = std::fs::read(corpus.join(entry["pdf"].as_str().unwrap_or(""))).expect("the PDF");
        let reference =
            std::fs::read(corpus.join(entry["epub"].as_str().unwrap_or(""))).expect("the EPUB");
        let start = Instant::now();
        let conversion = match ryn_convert::convert(&pdf) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("{number}: conversion failed: {e}");
                continue;
            }
        };
        let seconds = start.elapsed().as_secs_f64();
        if let Some(dir) = &out_dir {
            std::fs::create_dir_all(dir).expect("the output folder");
            std::fs::write(dir.join(format!("{number}.epub")), &conversion.epub).expect("write");
        }
        let ours = match ryn_pdf_eval::measure(&pdf, &reference, &conversion.epub) {
            Ok(m) => m,
            Err(e) => {
                eprintln!("{number}: {e}");
                continue;
            }
        };
        let base_measures: Measures =
            serde_json::from_value(base["measures"].clone()).expect("measures");
        let row = Row {
            number,
            title: entry["title"].as_str().unwrap_or("").to_owned(),
            ours,
            seconds,
            base: base_measures,
            base_engine: base["engine"].as_str().unwrap_or("").to_owned(),
            base_seconds: base["seconds"].as_f64().unwrap_or(0.0),
        };
        let mark = if row.ours.word_error_rate <= row.base.word_error_rate {
            " "
        } else {
            "!"
        };
        println!(
            "{mark}{:>6} WER {:>6} vs {:>6}  F1 {:.3} vs {:.3}  H {} vs {}  T {} vs {}  I {} vs {}  {:.2}s vs {:.1}s  {}",
            number,
            pct(row.ours.word_error_rate),
            pct(row.base.word_error_rate),
            row.ours.paragraph_f1,
            row.base.paragraph_f1,
            opt(row.ours.heading_recall),
            opt(row.base.heading_recall),
            opt(row.ours.toc_coverage),
            opt(row.base.toc_coverage),
            opt(row.ours.image_coverage),
            opt(row.base.image_coverage),
            row.seconds,
            row.base_seconds,
            row.title.chars().take(40).collect::<String>()
        );
        rows.push(row);
    }
    if rows.is_empty() {
        return;
    }

    let words: usize = rows.iter().map(|r| r.ours.reference_words).sum();
    let ours: usize = rows.iter().map(|r| r.ours.word_errors).sum();
    let theirs: usize = rows.iter().map(|r| r.base.word_errors).sum();
    let at_or_below = rows
        .iter()
        .filter(|r| r.ours.word_error_rate <= r.base.word_error_rate)
        .count();
    let within = rows
        .iter()
        .filter(|r| r.ours.word_error_rate <= r.base.word_error_rate + 0.005)
        .count();
    let faster = rows.iter().filter(|r| r.seconds < r.base_seconds).count();
    type Get = fn(&Measures) -> Option<f64>;
    let measures: [(&str, Get); 4] = [
        ("paragraph-break F1", |m| Some(m.paragraph_f1)),
        ("heading recall", |m| m.heading_recall),
        ("TOC coverage", |m| m.toc_coverage),
        ("image coverage", |m| m.image_coverage),
    ];
    let mut means = Vec::new();
    for (name, get) in measures {
        let both: Vec<&Row> = rows
            .iter()
            .filter(|r| get(&r.ours).is_some() && get(&r.base).is_some())
            .collect();
        let a = mean(both.iter().map(|r| get(&r.ours)));
        let b = mean(both.iter().map(|r| get(&r.base)));
        means.push((name, a, b, both.len()));
    }
    println!(
        "total WER {} vs {}; at or below {at_or_below}/{}; within 0.5 pp {within}/{}; faster {faster}/{}",
        pct(ours as f64 / words as f64),
        pct(theirs as f64 / words as f64),
        rows.len(),
        rows.len(),
        rows.len()
    );
    for (name, a, b, n) in &means {
        println!("mean {name}: {} vs {} ({n} books)", opt(*a), opt(*b));
    }
    if !write || only.is_some() {
        return;
    }

    let calibre = baseline["calibre"].as_str().unwrap_or("calibre");
    let mut md = String::new();
    md.push_str("# PDF conversion report\n\n");
    let _ = writeln!(
        md,
        "This file compares Readwyn's PDF to EPUB 3 conversion with the calibre baseline on the {} PDFs of `corpus/pdf/`. `docs/conversion/pdf.md` defines the corpus, the baseline, and the measures. `cargo run --release -p ryn-pdf-eval --bin pdf-report` makes this file. `tools/pdf-baseline` writes the baseline to `corpus/pdf/baseline.json`. The baseline comes from {calibre}.\n",
        rows.len()
    );
    md.push_str("## Summary\n\n| Measure | Readwyn | Baseline | Condition |\n|---|---|---|---|\n");
    let _ = writeln!(
        md,
        "| Total word error rate (%) | {} | {} | Readwyn ≤ baseline: {} |",
        pct(ours as f64 / words as f64),
        pct(theirs as f64 / words as f64),
        if ours <= theirs { "met" } else { "not met" }
    );
    // Books where calibre gave no book within its time limit weigh much in the total.
    let given: Vec<&Row> = rows.iter().filter(|r| r.base_engine != "none").collect();
    if given.len() < rows.len() {
        let words: usize = given.iter().map(|r| r.ours.reference_words).sum();
        let ours: usize = given.iter().map(|r| r.ours.word_errors).sum();
        let theirs: usize = given.iter().map(|r| r.base.word_errors).sum();
        let left_out: Vec<String> = rows
            .iter()
            .filter(|r| r.base_engine == "none")
            .map(|r| format!("pg{}", r.number))
            .collect();
        let _ = writeln!(
            md,
            "| Total word error rate (%) without the books where calibre gave no book ({}) | {} | {} | (for information) |",
            left_out.join(", "),
            pct(ours as f64 / words as f64),
            pct(theirs as f64 / words as f64)
        );
    }
    for (name, a, b, n) in &means {
        let met = match (a, b) {
            (Some(a), Some(b)) => a >= b,
            _ => true,
        };
        let _ = writeln!(
            md,
            "| Mean {} ({n} books) | {} | {} | Readwyn ≥ baseline: {} |",
            name,
            opt(*a),
            opt(*b),
            if met { "met" } else { "not met" }
        );
    }
    let _ = writeln!(
        md,
        "| Books with a word error rate ≤ baseline | {at_or_below} of {} | | At least 45: {} |",
        rows.len(),
        if at_or_below >= 45 { "met" } else { "not met" }
    );
    let _ = writeln!(
        md,
        "| Books with a word error rate ≤ baseline + 0.5 percentage points | {within} of {} | | All: {} |",
        rows.len(),
        if within == rows.len() {
            "met"
        } else {
            "not met"
        }
    );
    let _ = writeln!(
        md,
        "| Books converted faster than calibre | {faster} of {} | | All: {} |",
        rows.len(),
        if faster == rows.len() {
            "met"
        } else {
            "not met"
        }
    );
    md.push_str("\nThe baseline engine `none` means that calibre gave no book within the time limit (`docs/conversion/pdf.md` section 4).\n");
    md.push_str("\nEach mean counts only the books where Readwyn and the baseline both have the measure (`docs/conversion/pdf.md` section 5).\n");
    let path = root().join("docs/conversion/pdf-report.md");
    std::fs::write(&path, md).expect("write the report");
    println!("wrote {}", path.display());
}
