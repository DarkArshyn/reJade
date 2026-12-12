# reJade project identity and interchange migration

Date: 2026-12-12.

Status: project identity migration implemented and validated on Windows.
Post-migration Linux and macOS validation remains pending.

## Objective

The project originally developed under the name OpenJade was renamed to
**reJade** to establish a distinct identity and avoid potential confusion
with another independent project targeting Ubisoft's Jade Engine.

The rename preserves the existing research, source code, technical
architecture, development roadmap and Git history.

The project's objectives remain:

- Understanding and documenting proprietary resource formats across different
  Jade Engine games.
- Identifying shared engine mechanisms and game-specific variations.
- Independently reimplementing original engine functionality.
- Preserving the original games and their artistic and gameplay identity.
- Modernizing their runtime environment.
- Supporting modern computing platforms through a portable native implementation.

Dedicated modding support and custom-content creation are outside the current
development roadmap.

See [Project identity and independence](../../README.md#project-identity-and-independence)
and [Project objectives and scope](../../README.md#project-objectives-and-scope).

## Initial repository state

The migration started from the existing repository baseline:

```text
d11a4f4 fix: correct Prince root motion, running cadence and release transitions
```

The existing repository and local research resources were copied from
`C:\OpenJade` to `C:\reJade` on 2026-12-11.

The copy retained the existing `.git` directory, source files, original local
game resources and historical research results.

Rust build artifacts and Python bytecode cache directories were excluded from
the copy.

The original working directory was retained separately as a pre-migration
reference.

The copied repository was checked before the migration. Its Git history,
working-tree baseline and repository integrity were retained.

The migration was performed in the copied working directory without rewriting
Git history.

## Naming conventions

The migration introduced the following project-specific naming conventions:

| Context | Historical | Current |
| --- | --- | --- |
| Public project name | OpenJade | reJade |
| Internal PascalCase identifiers | OpenJade | ReJade |
| Lowercase identifiers | openjade | rejade |
| Local reference checkout | `C:\OpenJade` | `C:\reJade` |
| PowerShell modules | `OpenJade.*.psm1` | `ReJade.*.psm1` |
| PowerShell functions | `*-OpenJade*` | `*-ReJade*` |
| Managed C# namespace | `OpenJade` | `ReJade` |
| Java script classes | `OpenJade*` | `ReJade*` |
| Environment variables | `OPENJADE_*` | `REJADE_*` |
| Local Python environment | `.venvs/openjade` | `.venvs/rejade` |

The existing Rust workspace crate names remain unchanged:

- `jade-assets`
- `jade-render`
- `jade-render-vulkan`
- `jade-viewer`

The current diagnostic executable remains `jade-viewer`.

A separate future runtime executable is an architectural proposal, not part
of this migration.

Original Jade Engine resource formats, original resource identifiers and game
filenames are not renamed.

## Interchange format migration

The project's locally generated interchange formats were renamed independently
of the original game formats.

| Package | Historical extension | Current extension |
| --- | --- | --- |
| Scene | `.ojscene` | `.rjscene` |
| User interface | `.ojui` | `.rjui` |
| Menu preferences | `.ojmenu` | `.rjmenu` |
| External graphics settings | `.ojsettings` | `.rjsettings` |

Interchange signatures were migrated from the historical `OJ` prefix to `RJ`.

Examples:

| Format | Historical signature | Current signature |
| --- | --- | --- |
| Scene revision 1 | `OJSCN001` | `RJSCN001` |
| Scene revision 2 | `OJSCN002` | `RJSCN002` |
| Scene revision 3 | `OJSCN003` | `RJSCN003` |
| Scene revision 4 | `OJSCN004` | `RJSCN004` |
| Scene revision 5 | `OJSCN005` | `RJSCN005` |
| UI revision 1 | `OJUI0001` | `RJUI0001` |
| UI revision 2 | `OJUI0002` | `RJUI0002` |
| UI revision 3 | `OJUI0003` | `RJUI0003` |
| UI revision 4 | `OJUI0004` | `RJUI0004` |
| Menu preferences | `OJMNU001` | `RJMNU001` |
| External graphics settings | `OJSET001` | `RJSET001` |
| Actor data | `OJACT001` | `RJACT001` |
| Movement blend data | `OJBLD001` | `RJBLD001` |
| Actor lighting | `OJALIT01` | `RJALIT01` |
| Actor lighting origins | `OJAORG01` | `RJAORG01` |
| Actor placement | `OJAPL001` | `RJAPL001` |
| Sheath constraints | `OJSHT001` | `RJSHT001` |
| Sword reflection | `OJREFL01` | `RJREFL01` |
| Sword mipmaps | `OJSWMP01` | `RJSWMP01` |

Environmental and other diagnostic sidecar signatures were migrated using
the same naming convention.

The migration preserves existing structural revisions and binary layouts.

Sidecar filename extensions remain unchanged where they do not contain the
former project identity.

### Historical compatibility

Supported readers accept explicitly recognized historical and current
signatures while retaining their revision-specific parsing and validation
requirements.

The compatibility implementation does not rely on unrestricted signature
prefix replacement.

New exports use the current reJade signatures.

The graphics settings bridge retains an explicit compatibility exception:
new `.rjsettings` files use `RJSET001`, while explicitly selected
`.ojsettings` files retain `OJSET001`.

Historical research packages are preserved without modifying their original
filenames, signatures or recorded hashes.

Selected historical packages and compatible mixed-generation packages were
successfully exercised during migration validation.

## Validation environment

Post-migration validation was performed on Windows x86_64 using an AMD Radeon
RX 9070 XT.

The research toolchain targets PowerShell 7.6 LTS and uses managed C# components
for selected byte-level decoding and image-processing operations.

The recorded Python environment included:

| Component | Version |
| --- | --- |
| Python | 3.15.0 |
| Pillow | 12.3.0 |
| NumPy | 2.5.4 |
| Tk | 9.0 |

The recorded Rust environment included:

| Component | Version |
| --- | --- |
| rustc | 1.99.1 |
| cargo | 1.99.1 |
| Clippy | 0.1.99 |

These versions describe the recorded validation environment, not minimum
supported version requirements.

## PowerShell and managed C# validation

The migrated PowerShell modules were imported successfully.

All eight modules and fourteen exported public functions were available.

PowerShell syntax validation passed for all 39 inspected scripts and modules.

The migrated managed C# components include:

- `src/ReJade.Dds.cs`
- `src/ReJade.Lzo1x.cs`

The research toolchain validation included synthetic fixtures and original
resources from the local PC GOG edition of *Prince of Persia: The Sands of Time*.

| Test suite | Synthetic checks | Checks with original resources |
| --- | ---: | ---: |
| BF | 68 | 150 |
| BIG | 33 | 38 |
| BIG compression | 25 | 34 |
| BIG extraction | 37 | 42 |
| DDS preview | 36 | 101 |
| MFT | 34 | 59 |
| MFT text preview | 14 | 39 |
| MGM | 54 | 73 |
| MGM resource links | 30 | 44 |
| POP-LZO | 44 | 46 |
| Text DAT | 23 | 26 |
| **Total** | **398** | **652** |

The 652 checks include the synthetic checks and must not be added to them.

Selected original-resource validation results:

- 80 BF entry ranges validated.
- 3,308 BIG entries inspected.
- 3,302 recognized compressed-resource candidates.
- 7,461 recognized POP-LZO blocks decoded, including 7,442 compressed blocks
  and 19 verbatim blocks.
- 63 original DDS textures inspected.
- 68 exact RGBA comparisons against the independent Pillow decoder.
- 199 MGM resource references resolved.

The optional native miniLZO differential comparison was not repeated during
this migration.

The historical native reference validation remains documented separately.

## Java and Ghidra validation

Eighteen Java analysis scripts were migrated to the `ReJade` class and
filename convention.

Filename and class-name correspondence was checked for all eighteen scripts.

A targeted Ghidra Headless analysis was performed using:

- Ghidra 12.1.4.
- Eclipse Temurin JDK 21.0.12.1+1.

The migrated camera-analysis workflow successfully exported analysis and
decompilation results for the functions at:

- `0045f2a0`
- `00463e10`

The original executable and its analysis snapshot retained the same SHA-256
hash.

```text
6587D499F4EA6D0895179F74487045BC2C82A9D4E08A0A5046C1FB88EE3B6EC9
```

The analysis report recorded `GameExecuted=False`.

This verifies the selected migrated static-analysis workflow, not execution
coverage of all eighteen Java scripts.

## Python validation

The migrated Python source and test files underwent syntax validation.

| Validation | Result |
| --- | ---: |
| Python files parsed through AST validation | 187/187 |
| Default Python unit tests | 216 passed |
| Failed unit tests | 0 |

Two GUI-oriented integration scripts were separated from default unit-test
discovery to avoid treating interactive or externally prepared integration
workflows as self-contained unit tests.

Their integration roles remain distinct from the default synthetic test suite.

Selected package readers, exporters and integration workflows were adapted to
the new signatures and extensions.

AST validation establishes syntactic validity, not complete runtime execution
coverage of every Python script.

## Native Rust engine validation

The native Rust workspace was validated using the existing crate organization.

| Validation | Result |
| --- | --- |
| Formatting | Passed |
| Workspace compilation checks | Passed |
| Workspace build | Passed |
| Default workspace tests | 90 passed |
| Failed tests | 0 |
| Ignored tests | 34 |

The ignored tests were not counted as passed.

They include tests requiring prepared source resources, native reference data
or other explicitly configured validation fixtures.

### Existing Clippy diagnostics

Strict Clippy validation reported 17 diagnostics in the existing animation
and movement implementation.

The same diagnostics were reproduced against the preserved pre-migration
working directory.

| Source file | Diagnostics |
| --- | ---: |
| `actor/blend.rs` | 8 |
| `actor/release.rs` | 2 |
| `actor/turn.rs` | 7 |
| **Total** | **17** |

The diagnostic categories were:

| Category | Count |
| --- | ---: |
| `needless_range_loop` | 6 |
| `excessive_precision` | 3 |
| `chunks_exact_to_as_chunks` | 8 |

These diagnostics were not corrected as part of the identity migration.

Their reproduction against the pre-migration source tree establishes that
the observed diagnostics were already present before the rename.

It does not establish that the workspace contains no additional diagnostics
that could become visible after those issues are addressed.

## Resource regeneration

The migration included regeneration of the locally prepared reference menu
resources using the migrated exporters.

This covered:

- Scene geometry, materials and textures.
- Supported environmental effects.
- Native UI and font resources.
- Skeletal actor data.
- Equipment constraints.
- Actor lighting and receiver origins.
- Sword reflection and native mipmaps.
- Actor placement.
- Idle animation.
- Locomotion clips.
- Movement-blend parameters.

Previously extracted original resource bundles and private native capture
data were recovered and copied into a dedicated local source-input directory.

The recovered source bundles were checked against their recorded hashes.

Historical source resources and reports were retained separately from the
newly generated packages.

This regeneration does not establish that the complete reference menu can
already be reproduced from a clean checkout and original game archives alone.

Some preparation stages still depend on previously generated research data
and private native captures.

## Binary payload equivalence

The regenerated packages were compared against their corresponding historical
OpenJade packages.

The comparison excluded the first eight bytes containing the interchange
signature.

All remaining bytes were required to match exactly.

| Package group | Comparisons | Result |
| --- | ---: | --- |
| Final assembled menu scene | 1 | Identical |
| Associated scene and actor sidecars | 35 | Identical |
| Native UI package | 1 | Identical |
| **Total** | **37** | **37/37 identical** |

The regenerated reference scene uses `RJSCN005`.

Its recorded file size is 51,643,804 bytes.

The regenerated native UI package uses `RJUI0004`.

Its recorded properties are:

| Property | Value |
| --- | ---: |
| Sprite entries | 1,152 |
| Atlas images | 6 |
| Camera samples | 541 |
| File size | 6,369,606 bytes |

The native UI payload SHA-256, excluding the eight-byte interchange signature,
is:

```text
a59fa2578702ecee383f767a1ec276a03bd869666ce0027fa2f89fa8d0e7d395
```

The comparisons establish byte-level equivalence for the selected regenerated
reference packages, excluding their renamed signatures.

They do not establish complete original-engine behavioral equivalence or
original-game pixel parity.

## Vulkan runtime validation

Selected Vulkan runtime configurations were exercised using historical,
current and compatible mixed-generation packages.

The validation included scene loading, native UI loading, actor rendering,
supported environmental effects and selected interactive runtime paths.

The cumulative recorded results were:

| Validation | Result |
| --- | ---: |
| Vulkan validation sessions | 17 |
| Presented frames | 20,096 |
| Reported Vulkan validation errors | 0 |

These results apply to the exercised configurations and runtime paths.

An error-free Vulkan validation run does not establish complete rendering
fidelity, exhaustive animation coverage or general gameplay correctness.

The legacy graphics settings bridge was also exercised using the migrated
settings convention.

Local menu-profile creation and persistence were tested using the new
`.rjmenu` extension and `RJMNU001` signature.

Complete regression coverage of profile migration and startup-selection
behavior remains a separate validation concern.

## Current reference package organization

The current locally generated reference menu package is organized under:

```text
reports/generated/tsot/
├── menu/
│   ├── menu.rjscene
│   └── associated scene and actor sidecars
└── ui/
    └── menu.rjui
```

The operational reference package does not require the historical
`.idleposes` native comparison fixture for ordinary viewer execution.

That fixture is associated with an optional differential validation test
rather than the runtime package itself.

The canonical local launch command, from `engine/`, is:

```shell
cargo run -p jade-viewer -- --scene ../reports/generated/tsot/menu/menu.rjscene --menu ../reports/generated/tsot/ui/menu.rjui --color-pipeline legacy-unorm --validation
```

The reference package is generated locally and is not distributed with
the repository.

See [generated resource organization](../../reports/README.md).

## Documentation migration

The following active documentation areas were updated to reflect the new
project identity, naming conventions, validation results and current
resource organization:

- Main project README.
- Developer guide.
- Native engine guide.
- Format specifications.
- Architecture decisions.
- External research references.
- Generated resource documentation.

The format specifications now distinguish current reJade signatures from
supported historical OpenJade signatures.

Some implemented binary layouts still require more complete documentation,
particularly newer scene and UI revisions and selected diagnostic sidecars.

The 190 existing dated research observations were preserved during the
documented migration.

A dedicated [research observations guide](README.md) was introduced to
explain the former project identity and historical naming conventions.

Pre-publication update: the former JPG was replaced by
`src/img/rejade-banner.png` in the main README. Subsequent profile,
temporary-file and UI root checks are recorded in the
[validation inventory](../validation-inventory.md). The migration
measurements above retain their original scope.

## Remaining work

The migration does not introduce a new native gameplay implementation or
change the project's architectural direction.

Remaining technical and maintenance objectives include:

- Complete the interchange format specifications using the actual producers,
  readers and validation tests.
- Audit remaining obsolete operational references and documentation links.
- Establish a consolidated, reproducible resource-preparation workflow.
- Separate current runtime resources from historical experiments and private
  reference fixtures.
- Classify and review unit tests, integration tests and ignored differential
  tests.
- Address the existing Clippy diagnostics without introducing unverified
  behavioral changes.
- Repeat relevant validation on Linux and macOS.
- Continue Prince movement and collision research.
- Progress toward native loading of original game resources.

The existing evidence-driven development roadmap remains authoritative.

## Conclusion

The reJade migration preserves the continuity of the original project while
establishing its distinct identity and updated interchange conventions.

The migrated research toolchain, regenerated reference packages and native
engine were successfully validated within the recorded Windows test scope.

The selected reference packages retained identical binary payloads apart
from their renamed interchange signatures.

Supported historical resources remain available for comparison and
regression testing.

The project remains an experimental engine reimplementation. No game is
currently playable through reJade.

## Related documentation

- [Project overview](../../README.md)
- [Developer guide and migration validation](../../README-dev.md#rejade-migration-validation)
- [Native engine guide](../../engine/README.md)
- [Format specifications](../formats/)
- [Architecture direction and roadmap](../decisions/0002-runtime-direction.md)
- [Historical research documentation policy](README.md)
- [Generated resource organization](../../reports/README.md)
