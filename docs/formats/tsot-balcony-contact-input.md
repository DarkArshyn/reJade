# TSoT PC balcony collision input

This is a bounded view of the existing decoded menu bundle, external to
the scene package. It does not change any interchange format. The
[reader](../../engine/crates/jade-assets/src/balcony.rs) uses little-endian
fields and byte offsets relative to each payload. The viewer accepts the
4,469,220-byte FF000CB9 stream. Each record has a u32 payload length,
marker 0xEEFFC099 and u32 key, then the payload. Conflicting copies of
a selected key are rejected.

| Key | Bytes | Fields used in the measured variant |
| --- | ---: | --- |
| 30000CD9 | 217215 | GAO name length at 16, name at 20, four rows of four f32 at 59. Only XYZ lanes are used. Identity basis and translation at 107. Last u32 references 30000D18. |
| 30000D18 | 8 | Two u32 values, 0xFF01 and 0x30000D19. |
| 30000D19 | 4614 | CC000228 at 0, bytes 05 09, 84 positions at 10 and 130 normals at 1022, each array preceded by its u32 count. Each vector is three f32 values. |
| CC000228 | 1184 | 59 u32 keys following a u32 count, then 59 entries of 16 bytes. The measured key 368 at 232 selects the low u16 at 1152, zero here. |

The mesh has one group at offset 2582 (u32 count), followed by 130
(u16), zero (u16) and key 368 (u32). Triples of u16 position indices
begin at 2594. The reader only consumes faces 10, 11, 12 and 42.
It does not interpret the 1,240 bytes after the index triples.
The group key selects a property independently of the face number.
See the [property investigation](../observations/2026-12-02-prince-property-table.md)
and [contact measurements](../observations/2026-12-17-balcony-contacts.md).
