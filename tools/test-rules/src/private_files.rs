//! `ryn-private-files`: the program of `tools/private-files`. It brings the private files
//! of Readwyn to this machine ([`ryn_test_rules::private`]; `docs/build-and-test.md`, "The
//! private files").

use std::process::ExitCode;

use ryn_test_rules::{private, tree};

const USAGE: &str = "\
tools/private-files fetch   bring the private files that this checkout needs to this machine,
                            and print their folder
tools/private-files path    print the folder of the private files, or the cause of its absence

The file tools/private-files.commit names the commit of the private repository that this
checkout needs. A fetch needs access to that repository.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = match args.as_slice() {
        [command] if command == "fetch" => private::fetch(&tree::tool_root()),
        [command] if command == "path" => private::folder(),
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match done {
        Ok(folder) => {
            println!("{}", folder.display());
            ExitCode::SUCCESS
        }
        Err(reason) => {
            eprintln!("tools/private-files: {reason}");
            ExitCode::FAILURE
        }
    }
}
