mod support;

use support::writers::{Output, Writer};

const REJECTED: [(&str, &str); 1] = [("Mobipocket mobigen.exe", "section 3.4 rule 6: not used")];

#[test]
#[cfg_attr(
    not(target_os = "macos"),
    ignore = "a macOS test group: the writers of section 3.4 are macOS tools"
)]
fn every_candidate_writer_runs_from_the_command_line() {
    let dir = tempfile::tempdir().unwrap();
    let spec = ryn_fixtures::books::BookSpec::new("Writer Check", "An Author");
    let input = dir.path().join("book.epub");
    std::fs::write(&input, ryn_fixtures::books::epub(&spec)).unwrap();
    let mut accepted = Vec::new();
    let mut rejected: Vec<(String, String)> = REJECTED
        .iter()
        .map(|(n, r)| ((*n).to_owned(), (*r).to_owned()))
        .collect();
    for writer in Writer::ALL {
        if !writer.binary().exists() {
            rejected.push((
                writer.name().to_owned(),
                format!(
                    "{} is missing; run tools/fetch-tools",
                    writer.binary().display()
                ),
            ));
            continue;
        }
        let mut problems = Vec::new();
        for &output in writer.outputs() {
            match writer.run(output, &input) {
                Ok(bytes) => {
                    let kind = ryn_convert::classify(&bytes);
                    let expected = match output {
                        Output::Mobi6 => matches!(kind, Ok(ryn_convert::SourceKind::Mobi(6))),
                        Output::Azw3 => matches!(kind, Ok(ryn_convert::SourceKind::Azw3)),
                        Output::Combo => matches!(kind, Ok(ryn_convert::SourceKind::Combo)),
                    };
                    if !expected {
                        problems.push(format!("{output:?} output is {kind:?}"));
                    }
                }
                Err(e) => problems.push(format!("{output:?}: {e}")),
            }
        }
        if problems.is_empty() {
            accepted.push(writer.name().to_owned());
        } else {
            rejected.push((writer.name().to_owned(), problems.join("; ")));
        }
    }
    println!("Accepted writers:");
    for w in &accepted {
        println!("  {w}");
    }
    println!("Rejected writers:");
    for (w, reason) in &rejected {
        println!("  {w}: {reason}");
    }
    assert_eq!(
        accepted,
        vec!["calibre ebook-convert", "kindling-cli", "leotaku/mobi"],
        "rejected: {rejected:?}"
    );
}
