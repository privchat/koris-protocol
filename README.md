# koris-protocol

Shared Rust payloads for Koris v1. The server exposes the same types under
`koris::protocol`. No async runtime, storage, Raft or protobuf dependencies.

msgtrans types 1, 2 and 3 carry requests, watch pushes and session probes.
Request and reply JSON must fit in 1 MiB. A command has an operation, an
object body and an optional secret token. Never log raw commands.
See [the wire tests](src/lib.rs) and the [Koris spec](https://github.com/privchat/Koris/blob/main/SPEC.md).
