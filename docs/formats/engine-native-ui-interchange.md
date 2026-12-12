# Native UI interchange

These are reJade interchange formats, not original Jade Engine resource formats.

The native UI packages contain locally prepared interface assets, bitmap fonts,
sprite metadata and Camera02 samples. Local menu preferences use a separate
text-based format.

## Signature compatibility

The OpenJade-to-reJade migration on 2026-12-12 renamed the interchange signatures and primary package extensions without changing their structural revisions.

| Revision | Current signature | Historical signature |
| --- | --- | --- |
| UI revision 1 | `RJUI0001` | `OJUI0001` |
| UI revision 2 | `RJUI0002` | `OJUI0002` |
| UI revision 3 | `RJUI0003` | `OJUI0003` |
| UI revision 4 | `RJUI0004` | `OJUI0004` |
| Menu preferences revision 1 | `RJMNU001` | `OJMNU001` |

New UI exports use the `.rjui` extension. New local menu preference files use `.rjmenu`.

Supported historical `.ojui` and `.ojmenu` files remain readable for compatibility and regression testing.

Historical resource packages should retain their original filenames and signatures.

See the [migration validation results](../../README-dev.md#rejade-migration-validation).

## RJUI0001 — initial UI and camera bundle

The initial UI interchange format is described in the
[scene interchange specification](engine-scene-interchange.md#menu-bundle-and-runtime-playback).

The format remains supported for historical compatibility and regression testing.
It is not the current native menu sprite format.

In `engine/crates/jade-assets/src/ui.rs` and `src/export_engine_ui.py`,
the eight-byte tag precedes u32 5, then five pages, each with a u32
button count (1..8) and that many records of u32 action (0..8) and
four finite f32 rectangle edges (ordered within 805 by 605). Next comes
u32 layer count, four per normal or hovered frame, combined scene limit
128, then 512-square RGBA8 slots and the camera count/table described
below. All scalars are little-endian. The historical 76 layers depend
on the button counts.

## RJUI0002 — native menu sprite bundle

All integers/floats are little-endian u32/f32. The reader requires a
512x512-slot scene and limits input to 32 MiB. See [implementation evidence](../observations/2026-10-28-native-menus.md).

1. Eight ASCII bytes `RJUI0002`.
2. Atlas count (1..16), original MFT size word as f32 (1..256), entry count (100..2048).
3. Each entry: name byte count (1..32), UTF-8 name, atlas index, x, y, width, height
   as five u32 values; glyph bearing x/y and advance as three f32 values.
4. Atlas pixels: atlas count * 512 * 512 * 4 bytes, straight-alpha RGBA.
5. Camera sample count (541), then 541 * 13 f32 values: position, right, up,
   forward, vertical FOV. These reuse the preceding Camera02 research export.

Required names: `c32` through `c126`, `panel`, `logo`, `cursor`, `eax`, `field`,
`up`, `down`, `bar`, `minus`, `plus`, `handle`. Atlas entries have two transparent
texels of packing separation. Names must be unique; metrics have magnitude at most 512 and nonempty rectangles must fit their
atlas. Floats must be finite; camera axes must be unit length, FOV bounded, and
the first sample must match the loaded scene. No trailing bytes are accepted.
Validation completes before appending pixels/dimensions to the scene.

Runtime quads use the existing nine-float vertex layout and are capped at 65,536
vertices by the renderer. UI draw order is preserved. Current samplers use linear/base
level independently of scene filtering (nearest before 2026-10-29). The current runtime uses only ASCII
glyphs; this does not establish general MFT character encoding or font semantics.

## RJUI0003 — native dimensions and multiple font variants

The magic is RJUI0003. After the existing atlas count, base font size and entry
count, add one u32 width/height pair per image, followed by a u32 font-count and
that many strictly increasing u32 sizes (1..128, at most sixteen). The current reader applies the same 2,048 cap to revisions 2–4. The sprite entries and Camera02 tail retain their earlier layout.
Glyph names are now `f<size>_c<code>` for ASCII 32..126 for every listed font size.
All widget names remain required. No pixels are mutated during loading.

Each image occupies a fixed 512*512*4 transport slot. Its packed RGBA rows use the
declared width; unused slot bytes are padding. Dimensions must be nonzero and at
most 2048 each, with area no larger than 512*512. Thus the 1024x256 logo occupies
one slot without resampling. Scene images still use the scene's transport row
stride; UI images use their declared width. UV normalization uses each image's
dimensions. RJUI0002 defaults to 512x512 images and its single font as before.

The recorded revision-3 export contains 1,151 entries in six images
(five 512x512 atlases and one 1024x256 logo). Glyph gutters are transparent white to avoid dark interpolation
fringes. Variant selection uses the actual 4:3 viewport scale and is a reJade
policy, not evidence of the original game's selection algorithm.

## RJUI0004 — current native menu bundle

Revision 4 is used by the current reJade reference menu package.

The regenerated bundle validated on 2026-12-12 contains 1,152 sprite entries,
six atlas images and 541 camera samples. Its file size is 6,369,606 bytes.

Its binary payload was verified to be identical to the corresponding historical
`OJUI0004` package, excluding the eight-byte interchange signature.

Both signatures remain supported by the native UI reader.

Revision 4 retains the full revision-3 sequence, requires a sprite named
`cursor_glow` and appends exactly 60 bytes after the camera table.
These are 15 little-endian finite f32 values, in order:

* Frame rate in (0,120], then width and height in (0,800].
* Four triples of frame index and two image alpha values in [0,255].
  The first index is zero and indices strictly increase.

`src/export_native_menu.py` (export and cursor_track_bytes) copies the last 28136 bytes of
an initial UI bundle after checking its magic and camera count. It
derives two synchronized linear tracks from pop4common.mgm CURSOR,
scales the first rectangle by 800/640 and 600/480 and adds test.dds.
The reader checks the encoded keys independently of the source XML.
See `engine/crates/jade-assets/src/native_ui.rs:229–398` for the
32 MiB cap, combined layer limit 128, exact EOF and initial camera
component tolerance 0.001. The 541 samples are mandatory. The atlas
and sprite totals above describe this export only. The revision-3
wide-image test and `tests/check_native_ui_resources.py` do not cover
the new cursor tail. `tests/test_native_cursor.py` checks the 60-byte
encoding with synthetic MGM keyframes, independently of pixel checks.

## RJMNU001 — independent local menu preferences

ASCII text, at most 8 KiB: magic line `RJMNU001`, twenty space-separated bounded
setting indexes, profile count, active index or `-`, profile names, thirty-six
keyboard labels, eighteen gamepad labels. Every field occupies its own line
except the setting indexes. Profiles are unique case-insensitively, trimmed,
1..20 printable ASCII characters; binding labels can be empty and are at most
20 characters. No extra lines are accepted. Profiles do not contain game state.

See `native_ui.rs` MAX, state_text and restore. The twenty inclusive
maxima in wire order are 4,100,2,1,1,2,2,1,1,3,1,100,100,100,2,1,1,100,1,1.
The reader splits that line on whitespace. There are 0..5 profiles and
any active index is zero-based and below the count.

`engine/apps/jade-viewer/src/main.rs:783–805` derives both siblings
from the UI stem regardless of UI extension. An existing current file
wins. If selected content fails loading or restoration, startup fails
without retrying the legacy file. Absence of both leaves defaults.
An explicit gamma overrides both restored values. The pre-publication update uses symlink_metadata in profile_present.
Only NotFound allows fallback. Other errors and nonregular entries
(including dangling symlinks) fail selection. restore_native_state
propagates read and parse errors.

On a save request outside smoke mode, only the current path is targeted.
Failures appear in the menu and stderr. save_native_state checks the
extension and rejects game/profiles components case-insensitively on
both the supplied path and canonical parent, including first saves
through directory aliases. Existing files must be regular and have
either known magic. A same-directory PID temporary is exclusively
created, written, synced and renamed. A creation collision leaves
the existing temporary untouched. Use a private directory. These checks
cannot prevent concurrent path substitution or identify every external
installation. Windows tests cover a junction and an exclusively locked
file. Unix symlink checks require a Unix test run.

The [graphics bridge](graphics-settings-interchange.md) is separate.
