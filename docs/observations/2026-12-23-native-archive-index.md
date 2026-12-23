# Native archive indexing on Windows (2026-12-23)

The PC GOG copies of The Sands of Time were checked on Windows x86_64
MSVC with the pinned Rust 1.99.1 toolchain. This extends the
[PrinceJunkie contribution](2026-12-23-native-big-reader.md) and
[reader hardening](2026-12-23-big-reader-hardening.md).

Two consumer runs reproduced the earlier BIG inventory. All 3,308 IDs,
metadata records and stored payloads matched. The 24 folders and their
lists passed both the [profile check](../formats/BIG.md#pc-gog-index-checks)
and an independent walk. All 3,302 decoded hashes agreed and six raw
outputs were unchanged. The 7,442 compressed and 19 verbatim blocks
produced 604,645,164 bytes, or 605,269,780 including raw outputs.

The separate [POPData index](../formats/BF.md#native-index) had 80 entries
in 4,179 table bytes. The data area began at 4,183. Names, all five words
and ranges agreed with the PowerShell reader and a direct byte walk
in both runs. No POPData content was decoded. The input was 3,984,093
bytes with SHA-256
`73ac4ab25de546de84b4fac14ce590e30177cdf023f9576cd00d8957ca21ffce`.

The workspace passed formatting, locked checks, 140 default tests,
one doctest and strict Clippy. Of 43 ignored tests, two were run separately.
From engine/ set REJADE_PRINCE_BF and REJADE_POPDATA to absolute paths
to the respective original archives and run

~~~text
cargo test --locked -p jade-archive --test original_archive -- decodes_every_entry --ignored --exact
cargo test --locked -p jade-archive --test popdata -- indexes_original_popdata --ignored --exact
~~~

These checks do not cover viewer loading, resource resolution, other
editions, Linux or macOS.
