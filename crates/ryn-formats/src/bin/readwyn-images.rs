#![cfg_attr(not(test), warn(clippy::unwrap_used))]

fn main() {
    ryn_formats::svg::process::serve()
}
