# BF: observed index layout

Initial specification: 2026-10-09.
Last documentation review: 2026-12-12.

Status: implementation model established through local research; not a general Jade
Engine specification.

Reproducible implementation: `src/ReJade.BF.psm1`. Validation procedure:
`tests/Test-BF.ps1`. Both are included in this project. See the dated BF
observation record for the local dataset used to verify this model.

| Offset/position | Size | Interpretation used by the tools |
| --- | ---: | --- |
| File offset 0 | 4 | Unsigned little-endian header size |
| File offset 4 | variable | Consecutive index entries |
| `4 + HeaderSize` | variable | Data area |

Each index entry has five unsigned little-endian 32-bit fields, followed by the
filename bytes:

| Field | Current interpretation |
| --- | --- |
| EntryOffset | Preserved; exact meaning not independently established |
| DataOffset | Offset relative to the data area |
| DataLength | Number of stored bytes to extract |
| Unknown | Preserved without interpreting it |
| FileNameLength | Number of filename bytes |

`AbsoluteDataStart = 4 + HeaderSize + DataOffset`.
`AbsoluteDataEnd = AbsoluteDataStart + DataLength` (exclusive).
The index must end exactly at the data area. No decompression is performed.

The initial reader accepts ASCII filenames and trims trailing NUL bytes. It
rejects other filename bytes rather than guessing an encoding. Extraction
rejects duplicate/colliding names, absolute paths, traversal, Windows device
names, existing output roots and reparse points in existing output ancestors.
It does not claim protection against concurrent hostile filesystem changes.

Unknowns: other BF variants, general filename encoding, compression in other
archives, the semantics of EntryOffset/Unknown and archive reconstruction.
Do not infer support for `prince.bf` from success on `POPData.BF`.

## Native index

In jade-archive, `identify(&mut reader, limits)` seeks to zero. A BIG
signature and complete 68-byte header yield `Container::Big(version)`,
even for unsupported versions. Only the [v37 reader](BIG.md#native-rust-reader)
checks that layout. Versions 34 and 38 are unsupported. Short reads can
return an I/O error. There is no POPData magic or version field in this
profile. Without BIG magic the probe requires a complete valid POPData
index. An unknown layout can fail a structural or budget check. A
structural match cannot establish provenance. The final cursor position
is unspecified.

Use `PopIndex::with_limits(reader, limits)` to select this index directly.
The PC GOG profile requires a nonempty table, printable ASCII names with
one final NUL and nonempty text. Entry count follows from the byte extent.
The first word of each record matched its table-relative position on this
sample. It and the fourth word are retained without semantic checks.
There is no demonstrated BIG-style key. Absolute ranges use 64-bit sums.
Table bytes and entry count use the corresponding Limits fields. Payload
budgets do not apply. Names are untrusted display metadata. No extraction,
content validation or decoding is provided by this Rust index.
See the [comparison](../observations/2026-12-23-native-archive-index.md).

## Stored content

Use `PopArchive::with_limits(reader, limits)` to retain the validated
index and stream together. Select a zero-based ordinal from
`archive.index().entries` and call `archive.read_stored(ordinal)`.
Each read seeks to the absolute start and returns exactly the declared
length, including any format signature. Keep the underlying file stable.
The byte range is [4 + table_bytes + data_offset, start + length).
The stored byte limit applies per read. An invalid ordinal, insufficient
budget, seek error or short read fails the operation. No BIG framing,
name lookup or decompression is applied.

See the [content comparison](../observations/2026-12-24-native-archive-content.md).
