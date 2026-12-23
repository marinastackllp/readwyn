//! The checks of this crate: fuzz regressions, security proofs, and mutation gaps. One
//! binary for the crate, so that it links once.

mod ureq_client_gzip_body_limit;
mod ureq_client_https_only;
