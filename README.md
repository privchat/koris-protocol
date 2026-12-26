# koris-protocol

Koris Binary 1 payloads for Rust and the reference vectors for Kotlin/Native.
msgtrans supplies framing, compression, request IDs and timeouts. Koris assigns
the operation byte and encodes only the business payload. No runtime, Raft,
protobuf or storage dependencies are needed by this crate.

See the [wire specification](SPEC.md), [field IDs](src/fields.rs) and
[golden vectors](vectors.tsv). Run `cargo test --locked` for conformance and
`cargo run --locked --release --example codec_cost` for the codec benchmark.
The legacy format exists only as a benchmark comparison. Never log credentials,
session proofs or raw key values.
