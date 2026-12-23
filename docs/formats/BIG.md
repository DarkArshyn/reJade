# BIG v37: bounded index inspection

Date: 2026-10-09. External reference: Swyter's
[BIG template, version 2023.01.30](https://github.com/Swyter/poptools/blob/c1535e8df1e0e0a4336ba813ec041d0bc86f0ed8/pop_prince_bf.bt).
See `references/poptools.md` for provenance. Local checks are recorded in
`docs/observations/2026-10-09-big.md`.

The implemented model distinguishes BIG from POPData.BF:

| Byte offset | Observed interpretation |
| --- | --- |
| 0 | Four-byte signature 42 49 47 00 |
| 4 | Little-endian UInt32 version; only 37 is accepted |
| 8 | Little-endian UInt32 index entry count |
| 68 | Start of numeric entries, each an offset/ID pair of UInt32 values |
| Referenced block offset | UInt32 stored length followed by payload bytes |

PayloadOffset is BlockOffset + 4. EndOffset is exclusive and includes the
declared payload length. Unknown header words are preserved by offset; their
meaning is not inferred. Payloads are not decoded.

Names are read from bounded 84-byte metadata records, associated by index ordinal.
The table begins at `68 + 8 * Capacity`, where Capacity is the UInt32 at header
offset 32. This is distinct from the active entry count. The supported metadata
model requires the word at 36 to be 1 and the declared index offset at 52 to be
68. Other descriptor layouts retain numeric results with a diagnostic and no
invented names. Other BIG versions and byte orders remain refused.

| Relative record offset | Meaning used by the reader |
| --- | --- |
| 0 | Raw size word; low 31 bits compared with the block prefix |
| 4, 8, 12, 16 | UInt32 values exported by relative offset; see [links and folders](#record-links-and-folders) |
| 20 | 64-byte name slot with NUL termination |

The size high bit is retained separately, not treated as proof of compression.
Names are accepted only when non-empty, NUL-terminated and printable ASCII.
Whitespace is not trimmed. Invalid names retain all 64 raw bytes as hexadecimal
and receive a diagnostic. No synthetic filename replaces missing evidence.
Metadata outside the file or overlapping indexed blocks is not decoded.

External research reference: FulGerNet/pop-bf-lab, revision
`76ac78a10751a08fda67e8d5f711171e6f2d9605` (2026-09-27),
[archive reader](https://github.com/FulGerNet/pop-bf-lab/blob/76ac78a10751a08fda67e8d5f711171e6f2d9605/bf_lab/archives.py).
The table arithmetic was independently checked against the local PC GOG file.

## Record links and folders

Added 2026-12-23 from the PC GOG archive only. The PowerShell reader does not
interpret these fields. See the [recorded checks](../observations/2026-12-23-native-big-reader.md).

A second table of 84-byte records follows the file records. It starts at
`68 + 92 * Capacity` and holds one record per folder. The UInt32 at header
offset 12 is the number of folders.

| Relative offset | File record | Folder record |
| --- | --- | --- |
| 0 | Size word | Index of the last file in the folder |
| 4 | Index of the next file in the same folder | Index of the last subfolder |
| 8 | Index of the previous file in the same folder | Index of the next folder with the same parent |
| 12 | Index of the containing folder | Index of the previous folder with the same parent |
| 16 | Possible Unix time in seconds (unconfirmed) | Index of the parent folder |
| 20 | 64-byte name slot | 64-byte name slot |

`FFFFFFFF` means none. Header offsets 44 and 48 repeat the file and folder
counts, and offset 64 holds `Capacity - 1`. The other header words remain
uninterpreted.

Blocks start at multiples of 2,048 bytes. The length prefix and payload together
fill whole multiples of 2,048 bytes, so the stored length includes filler.

## Native Rust reader

[`jade-archive`](../../engine/crates/jade-archive/src/lib.rs) reads the same
bounded v37 layout without PowerShell. It has no dependencies and no unsafe code,
and opens the archive for reading only. Entries are selected by ID.
`read_stored` returns the exact stored payload. `read` also decodes the
[block envelope](POP-LZO.md).

The Rust reader accepts one table with the index at byte 68. It checks active
tables, file bounds, names, unique IDs, containing folders and parent links
(including cycles). Opening alone does not check sibling links, last-child
fields or repeated counts. Unknown words remain uninterpreted. It compares the full
size word with the prefix at read time. A set high bit has no assigned meaning.

For N files, D directories and capacity C, protected half-open ranges are
[0, 68), [68, 68 + 8N), [68 + 8C, 68 + 8C + 84N) and
[68 + 92C, 68 + 92C + 84D). Each resource includes its four-byte prefix,
even for an empty payload. Intersection with any active range is rejected.
Unused slots are not active metadata. Adjacent ranges, exact aliases and
partial overlaps between resources are allowed. Each read checks its own
bounds and prefix. This policy does not establish that aliases occur in Jade.

Use `archive.path(id)?` for display only. The reader resolves the ID locally.
`BigArchive::new` uses ReJade defaults. Override them with `with_limits`.
They are policy choices for this reader, not properties of the format.

| Budget | Default |
| --- | ---: |
| Active table bytes, excluding the fixed header | 64 MiB |
| Files / directories | 500,000 / 100,000 |
| Stored bytes per read | 64 MiB |
| Blocks per envelope | 2,048 |
| Decoded output per envelope | 256 MiB |

Counts bound parsed metadata separately from temporary table buffers.
Stored input, descriptors and output may coexist. Limits do not cap total
process memory or the sum of results retained by a caller.

The envelope is recognized without the `99 C0 FF EE` marker. The block chain
must be consistent from the first byte and end with an explicit zero/zero pair;
otherwise `read` returns the stored bytes. On the PC GOG archive this selects
the same 3,302 resources as the marker probe. All had only zeros after the
terminator. The reader ignores trailing bytes regardless of value. It limits
decoded blocks to 128 KiB and checks stored lengths against the payload.

Unrecognized framing includes truncated chains and cannot reliably distinguish
damage from raw bytes. Use `read_framed` to require framing. Recognized LZO
errors and budget failures propagate through both reads. `envelope::blocks`
is a convenience probe that also returns None on a limit error. Use
`try_blocks` to distinguish that error. `decode` requires the exact chain
for the supplied bytes. For custom limits use `decode_framed`.
See [independent checks](../observations/2026-12-23-big-reader-hardening.md).

From `engine/`:

```shell
cargo run --release -p jade-archive --example big_archive -- PATH_TO_PRINCE_BF
cargo run --release -p jade-archive --example big_archive -- PATH_TO_PRINCE_BF FF024957 NEW_FILE
```

The first command lists IDs, stored lengths and folder paths. The second writes
one decoded resource and refuses to overwrite an existing file.

## Tool contract

`tools/Read-BIG.ps1` returns Summary, HeaderHex, HeaderFields, Entries and
Diagnostics. It uses a read-only stream and does not load the whole archive
into memory. Computing the SHA-256 still reads the full file.

Malformed headers, unsupported versions and an index that cannot fit cause an
error. Individual invalid block ranges, duplicate IDs and overlapping blocks
remain in the report with diagnostics. Invalid metadata names or mismatched
lengths also receive diagnostics. Overlap is an observation, not proof of
corruption. Zero-length payloads and an empty index are supported.

With OutputDirectory, reports include index.csv, header-fields.csv,
header-hex.txt, summary.json and diagnostics.json. The directory must be new.
No extraction, decompression or archive rewriting is performed.

## Stored extraction contract

`tools/Extract-BIG.ps1` selects exactly one entry by unsigned decimal ID or a
quoted hexadecimal ID. It copies exactly `StoredLength` bytes from
`PayloadOffset`, excluding the four-byte size prefix. No decompression or
payload interpretation is performed. The metadata size high bit is preserved.

The destination must be new. Output under the project's `game` directory or
through a reparse point is refused. The filename is `XXXXXXXX.stored.bin`,
derived from the ID; embedded names never become paths. Any archive diagnostic,
including duplicate IDs, prevents extraction. Missing IDs fail before writing.

A read-only source handle remains open during indexing and copying; on Windows
it denies concurrent write/delete access. Copying uses a 64 KiB buffer. The
archive SHA-256 requires a full source read. The payload is hashed during copy,
then the output is read back to check its hash and length. `extraction.json`
records the name, ID, source range, raw size metadata, archive and payload
hashes. EndOffset is exclusive. `Verified` describes copy integrity only.

Existing outputs are never overwritten. An I/O failure may leave partial
output; no verified manifest is written before copy verification succeeds.
Use a fresh directory when retrying. Generated game resources remain local.

## PC GOG index checks

PrinceJunkie's reader and the [hardening work](../observations/2026-12-23-big-reader-hardening.md)
remain the basis for BIG access. Call `archive.validate_gog_index()?` after
opening to require the observed single-root layout. This checks counts at
44 and 48 against 8 and 12, the root at 20, and complete reciprocal lists
within each directory. It walks backwards from the last file and last
child (folder offsets 0 and 4). Each next link must point to the successor
already visited, starting with 0xFFFFFFFF. The initial element has no
predecessor. File links are at 4 and 8, directory links at 8 and 12.
The root has no siblings or parent. Disconnected entries fail coverage.
This check is linear and reads no payloads.

`header_words()` preserves all 17 little-endian words. Counts and links
do not establish edition, timestamps or the meaning of the high size bit.
See [family identification](BF.md#native-index) and the [Windows comparison](../observations/2026-12-23-native-archive-index.md).

## Byte ranges for stored reads

All ranges here are half-open byte intervals. For an indexed entry with
payload offset P and length N, the little-endian prefix occupies [P−4,P)
and the stored bytes occupy [P,P+N). The reader checks the entire size
word against the file record. For each validated Block with relative
offset B and stored length S, the descriptor occupies [P+B−8,P+B)
and its data occupies [P+B,P+B+S). Logical offsets accumulate decoded
lengths from zero. Equal lengths identify verbatim blocks. The last
stored block ends at T. The zero pair occupies [T,T+8) and the remaining
tail occupies [T+8,P+N). Neither contributes decoded bytes.

See the [content comparison](../observations/2026-12-24-native-archive-content.md).
