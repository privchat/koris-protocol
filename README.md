# koris-protocol

Koris Binary 1 payloads for Rust and the reference vectors for Kotlin/Native.
msgtrans supplies framing, compression, request IDs and timeouts. Koris assigns
the operation byte and encodes only the business payload. The only direct dependencies
are `base64`, `serde` and `serde_json`. Raft uses a separate peer protocol.

Install [0.1.0](https://crates.io/crates/koris-protocol/0.1.0) with `cargo add koris-protocol@=0.1.0`. For networking use `koris-client`.

See the [wire specification](SPEC.md), [field IDs](src/fields.rs) and
[golden vectors](vectors.tsv). Run `cargo test --locked` for conformance and
`cargo run --locked --release --example codec_cost` for the codec benchmark.
The legacy format exists only as a benchmark comparison. Never log credentials,
session proofs or raw key values.
