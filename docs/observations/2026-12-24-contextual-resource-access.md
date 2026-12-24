# Contextual resource access, 2026-12-24

The standalone `jade_assets::resources` module uses [native archive reads](2026-12-24-native-archive-content.md).
The viewer still uses prepared packages. No resource access is added to
Session, frame preparation or presentation.

## Identity and lookup

Bind a stable reader to a caller-verified archive SHA-256 using
`Source::new`. The digest is a provenance assertion by the caller.
A BIG selector is a full 32-bit key. A POPData selector is a local
zero-based ordinal. Display names do not participate in lookup.
`framed` requires a BIG envelope and `pop` reads stored POPData bytes.
A missing selector yields None. Archive errors propagate.

`Content::index` accepts decoded BIG data and a record count limit.
Starting at zero, each record has a little-endian payload length,
marker 0xEEFFC099 and local key, followed by exactly that many bytes.
Headers occupy 12 bytes. Empty payloads are valid occurrences. A bad
marker, partial header, invalid extent or budget failure stops indexing.
Offsets in the bundle refer to decoded bytes. The parent identifies the
outer resource and its stored range remains available through the content.

`Bundle::resolve` compares the entire local key within a supplied bundle.
It reports a unique occurrence, absence, ambiguity or missing context.
Use the parent and header offset to distinguish repeated keys. No
insertion order, suffix match or inferred global priority breaks ties.

## Ordinary WOW requests

One PC GOG code path with a zero mode argument forms a BIG candidate
from a root key K using `0xFF000000 | ((K >> 8) & 0xF0000) | (K & 0xFFFF)`.
This projection loses information. The explicit `Source::wow` operation
checks the entire bundle and requires the first record to have the
requested full key, a .wow tag and no duplicate of that key. These
checks are application policy. A mismatch is an error. There is no
fallback from an exact archive lookup to this operation.

| BIG key | First local key |
| --- | --- |
| FF000CB9 | 30000CB9 |
| FF020CB9 | 32010CB9 |
| FF0C0CB9 | 3C000CB9 |

## Evidence and limits

Two Windows runs checked the 342 BIG names containing `_wow_` in
the PC GOG sample. All first keys were distinct. The projection and
full-root verification reproduced all 342 parent identities and decoded
contents. Each of the 15 tagged words in the measured menu WOL matched
one of those roots. This does not establish which resources the game
loads or how it chooses its mode.

The [menu stream](2026-10-16-menu3d-records.md) contains 633 records
with 518 distinct keys. Of those keys, 102 repeat. The three local links
in the [balcony input](../formats/tsot-balcony-contact-input.md) each
resolve uniquely in this parent. The property key belongs to a separate
table. These checks cover no general scene construction, replacement
policy, cross-title mapping or native loading order.
