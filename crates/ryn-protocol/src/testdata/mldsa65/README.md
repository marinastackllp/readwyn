# Known-answer vectors of ML-DSA-65

The unit tests of `crates/ryn-protocol/src/keys.rs` check the ML-DSA-65 of `aws-lc-rs` with these vectors. Each file holds one hexadecimal value.

Source: the ACVP test vectors of NIST, https://github.com/usnistgov/ACVP-Server at commit `975de31eb83d87039ec88934fdc47d8c312b892d` (a work of the United States government), folder `gen-val/json-files/`.

| File | Value |
|---|---|
| `keygen-26.seed`, `keygen-26.pk` | `ML-DSA-keyGen-FIPS204/internalProjection.json`, test group 2 (ML-DSA-65), test 26: the seed and the public key that FIPS 204 key generation makes from it. |
| `siggen-44.pk`, `siggen-44.message`, `siggen-44.signature` | `ML-DSA-sigGen-FIPS204/internalProjection.json`, test group 3 (ML-DSA-65, external interface, pure, deterministic), test 44: the public key, the message, and the signature, with an empty context. |
