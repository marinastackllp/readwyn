fn main() {
    let path = std::env::args().nth(1).expect("a file");
    let bytes = std::fs::read(path).expect("read");
    print!("{}", ryn_convert::dump(&bytes));
}
