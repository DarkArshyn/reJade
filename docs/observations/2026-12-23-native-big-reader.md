# Native BIG v37 reader (2026-12-23)

## Scope

`jade-archive` is a proposal for the bounded native byte access in step 2 of the
[migration plan](../decisions/0002-runtime-direction.md#incremental-migration-proposal),
limited to BIG v37 and the POP block envelope. POPData.BF is not included. No
existing crate depends on it, and it does not interpret decoded resources.

Input: PC GOG `prince.bf`, 410,720,256 bytes, SHA-256
`733C12C4896231B28302F9D257AA92BCA033760B0D80679D6876D0FA580628C2`.

The decoder was written from the
[Linux LZO stream description](https://docs.kernel.org/staging/lzo.html), and the
archive code from [BIG v37](../formats/BIG.md) and inspection of the file. No
decoder source was copied.

## Comparison with existing tools

The repository's PowerShell tools ran unchanged with PowerShell 7.6.11 on Windows.

| Compared value | Reference | Equal |
| --- | --- | ---: |
| ID, name and stored length | `Read-BIG.ps1`, `index.csv` | 3,308 of 3,308 |
| Stored payload SHA-256 | `Test-POPLzo.ps1`, `decoded-resources.csv` | 3,302 of 3,302 |
| Decoded resource SHA-256 | `Test-POPLzo.ps1`, `decoded-resources.csv` | 3,302 of 3,302 |
| Decoded bytes of each compressed block | `lzo1x_decompress_safe`, Ubuntu liblzo2 2.10 | 7,442 of 7,442 |

The 19 verbatim blocks are covered by the resource hashes. Six entries have no
block envelope and are returned as stored: `versiontag.bin`, `ps2.ico`,
`size.grs`, `WOLInfo.bin`, `DefCon_Background.bin` and `DefCon_Wheel.bin`.

A separate 20-second run damaged the 243 compressed blocks shorter than 3,000
stored bytes with random bit flips, byte changes, insertions, truncations and
wrong output lengths, then compared both decoders:

| Outcome over 24,846,643 damaged inputs | Count |
| --- | ---: |
| Both accept, identical output | 3,410,362 |
| Both reject | 21,426,406 |
| Only liblzo2 accepts | 9,875 |
| Only `jade-archive` accepts | 0 |
| Both accept, different output | 0 |

Every input accepted only by liblzo2 failed on the end marker. `jade-archive`
requires the canonical `11 00 00`, as the existing C# decoder does. The
comparison program links liblzo2 and is not included in the repository.

## Layout findings

Observed in this archive only; the [format notes](../formats/BIG.md#record-links-and-folders)
give the offsets.

- The folder table has 24 records and one root, `ROOT`. 3,304 of the 3,308 files
  are in `ROOT/Bin`.
- Next and previous links agree in both directions for all files and folders.
  Following each folder's last file backwards reaches every file exactly once,
  and each file names that folder.
- The word at relative offset 16 of a file record, read as Unix time, ranges from
  2003-09-11 18:57:57 to 2003-11-11 09:18:57 UTC. The time interpretation rests
  on that plausible range.
- Blocks are contiguous and in index order up to the end of the file. Each starts
  at a multiple of 2,048 bytes and fills whole multiples of 2,048 bytes.
- All 3,302 envelopes end with an explicit zero/zero pair. Every byte after it is
  zero, at most 2,040 bytes per entry. This is consistent with filler up to the
  next 2,048-byte boundary.
- The size word's high bit is clear in every file record.

## Checks and limits

The synthetic tests need no game data. They cover damaged headers, tables,
links, names and length prefixes, every truncation of a small archive's tables,
inconsistent block chains, and invalid or truncated LZO1X streams.

| Check | Environment | Result |
| --- | --- | --- |
| `cargo fmt`, strict Clippy, `cargo test --workspace --locked` | Ubuntu 24.04 under WSL 2, Rust 1.99.1 | 124 unit tests and one documentation example passed, 42 ignored |
| `jade-archive` default and private tests | Same | 14 of 14 and 1 of 1 passed |
| `jade-archive` default and private tests | Windows 11, `x86_64-pc-windows-gnu` built with Rust 1.100.1 | 14 of 14 and 1 of 1 passed |

The MSVC target, native Linux and macOS were not tested. The other 41 ignored
tests were not run. Other BIG versions, other releases of the game and
big-endian archives are refused or untested.

Private replay, from `engine/` with `REJADE_PRINCE_BF` set to the archive's
absolute path:

```shell
cargo test --release -p jade-archive --locked --test original_archive -- --ignored --exact decodes_every_entry
```

Expected: 3,308 entries, 24 folders, 3,302 envelopes with 7,442 compressed and
19 verbatim blocks, and 604,645,164 decoded bytes.
