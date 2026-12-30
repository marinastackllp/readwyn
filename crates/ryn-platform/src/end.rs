use std::io::Write;

/// The end of each process that can load the model of a voice. `exit` runs the C++ destructors of
/// ONNX Runtime while another thread can still use a model: that thread then crashes the process.
pub fn end(status: i32) -> ! {
    // `_exit` does not write what `print!` holds back.
    let _ = std::io::stdout().flush();
    #[cfg(target_os = "macos")]
    crate::languages::finish_writes();
    #[cfg(unix)]
    // SAFETY: `_exit` takes a status and only ends the process.
    unsafe {
        libc::_exit(status)
    }
    // Windows ends the other threads before the destructors of a library run.
    #[cfg(not(unix))]
    std::process::exit(status)
}

#[cfg(all(test, unix))]
#[path = "end_tests.rs"]
mod tests;
