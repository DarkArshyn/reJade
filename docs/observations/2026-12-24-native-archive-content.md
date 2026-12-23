# Native archive content reads, 2026-12-24

## Scope and method

This Windows check covers the PC GOG release of The Sands of Time.
It extends PrinceJunkie's BIG reader and the [index comparison](2026-12-23-native-archive-index.md).
Two runs compared Rust reads against direct file slices, the PowerShell
indexes and the historical POP LZO decoder. The comparison used full
keys, lengths and SHA-256 digests. It did not load a world or interpret
asset formats.

## BIG v37

All 3,308 stored payloads matched the 410,720,256-byte original at
their indexed ranges. The 24 folders and the file metadata agreed.
Of these payloads, 3,302 contained complete chains with 7,442 compressed
and 19 verbatim blocks. Their output totaled 604,645,164 bytes.
Including the six unchanged payloads gave 605,269,780 bytes and the
same inventory as the earlier comparison.

All chains ended in a short final block followed by a zero pair.
The historical decoder counted that eight-byte pair in its remainder.
The current tail starts after the pair. Both counts exclude the decoded
output. Every observed tail contained only zeros, at most 2,040 bytes.
This observation does not impose a new validation rule.

| Full key | Remainder including pair | Tail after pair |
| --- | ---: | ---: |
| FD3F0142 | 905 | 897 |
| FF024957 | 747 | 739 |
| FF0B5CEA | 2,016 | 2,008 |

The six unrecognized payloads were 0B00572C, F402E7E7, F402E7E8,
03090337, 0D0A899F and 0D00C9B6. Automatic reads returned the stored
bytes and strict reads failed. An incomplete chain can also look raw.
Once framing is recognized, LZO errors propagate. Limits are Rust
safeguards for individual operations. They do not bound process memory.

## POPData

The 3,984,093-byte package has a 4,179-byte table after its size word.
All 80 ranges were consecutive from byte 4,183 through EOF. The reader
returned each range unchanged. The names end in DDS (63), MFT (12),
MGM (3) and DAT (2). All DDS ranges begin with the four-byte DDS
signature. Subtracting four from their lengths would lose content.
No type-specific header removal or decompression is inferred.

The new tests cover local ordinal selection, repeated reads, exact and
insufficient budgets, seek failure and early EOF. This sample establishes
neither the semantics of unknown fields nor support for other editions,
name resolution, nested dependencies or native scene construction.
