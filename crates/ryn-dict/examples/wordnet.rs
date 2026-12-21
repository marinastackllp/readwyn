//! Builds the index of Open English WordNet from a WN-LMF file on disk and measures it.
//!
//! `cargo run -p ryn-dict --release --example wordnet -- FILE DIR [WORD...]`
//!
//! FILE is a WN-LMF file of Open English WordNet (plain or gzip). DIR gets the folder
//! `WordNet`. The example prints the time of the build, the size of the file and of the
//! index, the time of a lookup of each WORD, and its entry.

use std::time::Instant;

use ryn_dict::Dictionary;
use ryn_dict::wordnet::WordNet;

fn main() {
    let mut args = std::env::args().skip(1);
    let (Some(file), Some(dir)) = (args.next(), args.next()) else {
        eprintln!("usage: wordnet FILE DIR [WORD...]");
        std::process::exit(2);
    };
    let dir = std::path::PathBuf::from(dir);
    // The install makes only the folder of WordNet in `dir`.
    std::fs::create_dir_all(&dir).expect("the folder of the dictionaries");
    let dictionary = WordNet::new(&dir);
    let offline = dictionary
        .offline()
        .expect("Open English WordNet is downloaded");
    let size = std::fs::metadata(&file).expect("the file").len();
    let start = Instant::now();
    let mut data = std::fs::File::open(&file).expect("the file");
    offline.install(&mut data).expect("the build");
    println!(
        "built in {:.1?}: file {} bytes, index {} bytes ({:.3} of the file)",
        start.elapsed(),
        size,
        offline.disk_size(),
        offline.disk_size() as f64 / size as f64
    );
    for word in args {
        let start = Instant::now();
        let lookup = dictionary.look_up(&word, 0);
        println!("{word}: {:.2?}", start.elapsed());
        println!("{lookup:#?}");
    }
}
