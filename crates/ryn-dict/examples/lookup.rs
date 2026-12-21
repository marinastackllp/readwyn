//! Looks up the word at a position of a text and prints the readings and their entries.
//!
//! Usage: `lookup TEXT [POSITION]`. POSITION counts characters; it is 0 if left out.

fn print_parts(parts: &[ryn_api::PartOfSpeech], indent: &str) {
    for part in parts {
        println!(
            "{indent}[{}] {}",
            part.name,
            part.label.as_deref().unwrap_or("")
        );
        for sense in &part.senses {
            let print = |s: &ryn_api::Sense, mark: String| {
                println!(
                    "{indent}  {mark} {{{}}} {} :: {}",
                    s.label.as_deref().unwrap_or(""),
                    s.text,
                    s.example.as_deref().unwrap_or("-")
                )
            };
            print(sense, sense.number.map_or("-".into(), |n| n.to_string()));
            for sub in &sense.subsenses {
                print(sub, "  •".into());
            }
        }
    }
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let Some(text) = arguments.first() else {
        eprintln!("usage: lookup TEXT [POSITION]");
        std::process::exit(2);
    };
    let position = arguments.get(1).and_then(|p| p.parse().ok()).unwrap_or(0);
    let dictionaries = ryn_dict::system();
    if dictionaries.names().is_empty() {
        eprintln!("no dictionary on this system");
        std::process::exit(1);
    }
    let started = std::time::Instant::now();
    let lookup = dictionaries.look_up(text, position);
    eprintln!("{:?}", started.elapsed());
    let Some(lookup) = lookup else {
        println!("nothing at {position}");
        return;
    };
    for reading in &lookup.readings {
        println!("== {:?} {}..{}", reading.text, reading.start, reading.end);
        let Some(entry) = &reading.entry else {
            println!("no entry");
            continue;
        };
        println!(
            "{} | {} |",
            entry.headword,
            entry.pronunciation.as_deref().unwrap_or("")
        );
        print_parts(&entry.parts, "");
        if let Some(parent) = &entry.parent {
            println!("parent: {}", parent.headword);
        }
        for phrase in &entry.phrases {
            println!(
                "phrase: {} | {} |",
                phrase.term,
                phrase.pronunciation.as_deref().unwrap_or("")
            );
            print_parts(&phrase.parts, "    ");
            if let Some(origin) = &phrase.origin {
                println!("    origin: {origin}");
            }
        }
        for d in &entry.derivatives {
            println!("derivative: {} {}", d.word, d.part_of_speech);
        }
        println!("origin: {}", entry.origin.as_deref().unwrap_or("-"));
    }
}
