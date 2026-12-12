# TSoT menu preparation and reproducibility, 2026-12-12

Windows x86_64, main at 338b27a7dbd3ffa76cbad4fcbd0d97fe51dffef5
plus the pending [reference study](2026-12-12-independent-reference-validation.md)
and its preparation and inventory edits. The earlier 32/34 result stands
for that experiment. This follow-up uses recovered evidence. No changes
to Rust, file formats, thresholds or dependencies.

## Recovery

Two copies of each file had the expected SHA-256 and length. One of each
was copied exclusively to ignored reports/native-references/tsot/fixtures/
and verified again. Use the existing REJADE_FIXTURE_CAPTURE and
REJADE_FIXTURE_CLOCK file variables. For REJADE_FIXTURE_SCENE use the
historical menu-fixtures-20261110/menu.ojscene or a new directory with
copies of menu.rjscene, menu.leaf, menu.fixtures and the historical
fixture-native-mesh.bin sibling. The viewer does not read the latter.

| File | Structure | Historical OJ and fresh RJ replay |
|---|---|---|
| hangfire-weights2-modifiers.bin | 99200 bytes, 62 ordered pairs of 800-byte events, flags 21 then 4 | 41664 corners, max local error 5.9604645e-8, bound 1e-6 |
| fixture-sync-events.bin | 172944 bytes, 4804 rows of 36 bytes | Four modifiers, 1201 consecutive updates each, exact before/after phases from zero |

The [modifier study](2026-11-10-hangfire-lighting.md), [clock study](2026-11-10-vulkan-fixtures.md),
event ordering and measured values support the GOG attribution. The
clock test consumes only its recording. Duplicate hashes establish copy
identity. No new game session or independent authentication was involved.

## Preparation experiments

The [recipe](../formats/tsot-preparation-manifest.md) orders existing
producers using their actual inputs. First, fresh geometry, camera,
environment and isolated actor exports reproduced all 22 merged binaries
before motion. Full runs then used retained decoded inputs, followed by
new archive extractions. The final run used the [documented chain](../resource-preparation.md#rebuild-the-diagnostic-menu)
and an isolated 94-file capture subset (one bindings file, 46 draw text
files, 46 constants files and one pixel-shader marker). Preserve names.
This proves sufficiency for this export, not minimality for other research.

* Four freshly decoded BIG bundles matched their retained hashes. All
  78 retained BF menu files matched the new extraction. The twelve font
  exports had identical source MFT and glyph CSV bytes. Atlas PNG encodings
  differed but all RGBA pixels matched. Only SourcePath and AtlasSHA256
  changed in font JSON. UI4 matched exactly after rebuilding the pages
  without an old UI report. The code retains historical layout choices.
* Levels describe the demonstrated chain. A starts from original archives,
  B from already extracted inputs, C adds retained historical evidence,
  D selects prepared bytes, E lacks a demonstrated conversion. The
  initial decoded runs were B or C. The final classification below uses
  the archive run and conservatively propagates historical dependencies
  even where some output fields are source-derived.

| Final files | Production before final staging | Level | Comparison |
|---|---|---|---|
| 14 environment sidecars | Generated from decoded menu and copied through assembly | A | 14 exact |
| Native UI4 | Generated from BF pages, fonts and BIG camera via UI0001 | A | 1 exact |
| Actor, sheath, actororigins | Generated in isolated capture-assisted export, then copied | C | 3 exact |
| Scene, placement, actorlight, reflection, swordmips | Assembled or rebased, including source grounding | C | 5 exact |
| Idle and 12 action clips | Generated from actor-compatible source tracks | C | 13 exact |
| Blend | Generated directly from decoded descriptors | A | 1 exact |

All 37 runtime binaries matched in size, header, SHA-256 and byte content.
Final copying adds no extra regenerated files to this count. The eight
D profile directories contained 82 verified copies in total. Assembly
metadata actor-integration.json differed only in menu, actor and the
source path. The personal menu.rjmenu is mutable state and was excluded.
No canonical package was used as a fallback. The full scene still needs
historical draw evidence. The 29-sample idleposes file remains level E
for regeneration. Recover the exact palette selection, time origin,
inverse-bind and local-rotation conversion before attempting a new
comparison. It is validation-only.

## Validation

PowerShell 7.6.11, Python 3.12.16 and Rust/Cargo 1.99.1. All 239 public
Python tests passed (228 plus 11 new checks), as did 398 standard
PowerShell/C# checks, Rust formatting, locked check, test and build.
94 default Rust tests passed with 34 ignored. Separate exact invocations
selected and passed 14 Package, 13 Mixed, five Native and two Python
tests. The Python comparisons kept their paired isolated actor. Native
trace-only tests do not exercise rebuilt packages. See the [matrix](../validation-inventory.md#ignored-rust-matrix).

The fresh merged scene has 20542 triangles and 53 texture layers.
A validation smoke run with an isolated UI4 copy and legacy-unorm
presented 80 frames with zero validation errors. The balcony integration
checked five repeatable fixed poses and a 600-frame live run with zero
validation errors. The blur comparison had maximum channel error 1.
Flight on/off changed 374, 263, 0 and 0 pixels at 0, 4, 8 and 12 seconds.
These bounded checks do not certify every Camera02 transition, material,
movement or original-game frame. No Linux or macOS execution here.
Targeted SHA-256 checks covered 2579 distinct paths, including intermediate
extraction results checked from their creation. This was not a disk audit.
