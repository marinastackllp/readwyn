#![no_main]

use libfuzzer_sys::fuzz_target;

/// The stack of the conversion thread of `ryn_convert::convert` (`STACK` in
/// `crates/ryn-convert/src/lib.rs`). The target runs the conversion on a thread of the
/// same size, so that a stack overflow that the app cannot have is not a finding.
const STACK: usize = 512 * 1024 * 1024;

fuzz_target!(|data: &[u8]| {
    let data = data.to_vec();
    let worker = std::thread::Builder::new()
        .stack_size(STACK)
        .spawn(move || {
            for kind in [
                ryn_convert::fuzz_api::OpfKind::Epub2,
                ryn_convert::fuzz_api::OpfKind::Oeb,
            ] {
                if let Ok(package) = ryn_convert::fuzz_api::opf_convert(&data, kind) {
                    let _ = package.write();
                }
            }
        })
        .expect("a conversion thread");
    let _ = worker.join();
});
