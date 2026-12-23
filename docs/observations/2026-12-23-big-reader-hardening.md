# BIG v37 reader hardening (2026-12-23)

This follow-up preserves [PrinceJunkie's original results](2026-12-23-native-big-reader.md)
and builds on merge `77ee06c`. See the [reader contract](../formats/BIG.md#native-rust-reader).

On Windows x86_64 MSVC with Rust 1.99.1, the baseline reproduced three debug
panics in path lookup, descriptor arithmetic and LZO output arithmetic.
The revised API resolves a local ID instead of accepting an Entry in path.
It returns a Result. Decoding revalidates the chain. LZO appends at most one
128 KiB block per call. Allocation and policy failures can return Error::Limit.
The default reader still returns stored bytes for unrecognized framing.

The GOG prince.bf input had SHA-256
`733c12c4896231b28302f9d257aa92bca033760b0d80679d6876d0fa580628c2`.
A separate consumer compared all 3,308 IDs, names, offsets, stored lengths
and payloads with the original archive and historical index. All 24 folders
and their links were checked independently. The 3,302 decoded resource hashes
matched the managed decoder. Six unframed resources were unchanged. The
7,442 compressed and 19 verbatim blocks yielded 604,645,164 bytes, or
605,269,780 bytes including the six stored outputs. The historical probe
counts the terminating pair in its suffix after a short final block.
The Rust reader consumes that pair. The eight-byte accounting difference
did not change decoded bytes.

The workspace passed formatting, locked checks, 133 default tests, one
documentation example and strict Clippy. Of 42 ignored tests, only
`decodes_every_entry` was run separately. The historical BIG and POP LZO
suites passed 38 and 46 checks respectively. No new differential mutation
campaign, runtime integration or native Linux or macOS validation was performed.
