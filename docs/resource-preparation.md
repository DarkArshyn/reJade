# TSoT PC GOG resource preparation and consolidation

**Status, 2026-12-12.** The current runtime inputs are local `menu/` and `ui/`
under `reports/generated/tsot`. A clone alone can run synthetic tests.

[Developer setup and existing-report commands](../README-dev.md#native-menu-workflow)
cover only part of production. In particular, the scene command there
prepares scenery before actor assembly. No archive-only rebuild is proven.

## Dependency map

All game inputs, extracted or decoded bytes, generated images, reports,
native measurements and packages stay private. Tools and synthetic tests
are in Git. Use a new local directory per attempt and never run an export
against the only copy of a report. PowerShell paths below are under `tools/`
(7.6 LTS, managed C# helpers), Python paths under `src/` (NumPy, Pillow,
Tk imports for preview modules). See [resource commands](../README-dev.md#resource-workflows).
The following edges describe existing producers, not a single runnable job.

| Stage | Inputs and parameters | Output, consumer and validation |
|---|---|---|
| BF | Read-BF.ps1 -Path POPData.BF, Extract-BF.ps1 -Path … -Entry … -OutputDirectory … | Stored menu MGM, DDS and fonts. Resolve links with Read-MGM and Resolve-MGMResources. Check names, extents and hashes before UI work |
| BIG | Read-BIG.ps1 -Path prince.bf -OutputDirectory …, Extract-BIG.ps1 -Path … -Id … -OutputDirectory … | Stored bytes per archive ID. Read-BIGCompression inspects envelopes. Expand-POPLzo.ps1 -Path … -OutputDirectory … produces decoded.bin. Preserve trailing bytes separately |
| Geometry | assemble_menu_scene.py source output --yaw 0 --pitch 0 --fov 59.37908, source = decoded FF000CB9 | scene.obj, scene.json, material and stage PNGs. Compare accepted objects, UVs and [sky study](observations/2026-10-30-sky-moon.md) |
| Camera | preview_camera02_transition.py source output, same bundle | poses.json and previews. Check matching source hash, first pose and [transition evidence](observations/2026-10-26-camera02-transition-preview.md) |
| Environment | export_engine_materials.py geometry poses output --animate-uv --palm-source source | SCN005 plus [environment files](formats/environment-diagnostic-sidecars.md). Validate source agreement, layers, draw spans and sidecar bindings. export_engine_scene.py is an earlier SCN001 route |
| UI metadata | Compare-MFTMenu.ps1 -AssetRoot … -ReferenceImage … -OutputDirectory … -PythonPath …, Export-MenuPages.ps1 -AssetRoot … -OutputDirectory … -PythonPath … → build_menu_pages.py | experiment.json and menus-assets/catalog.json with associated images and fonts. Screenshot comparison and documented text overrides belong to research. Verify the complete report composition separately |
| Font atlases | Read-MFT.ps1 -Path … -OutputDirectory … for sizes 10,12,14,16,18,20,22,24,26,28,36,48 | Each size folder needs font.json and atlas.png. Check SizeWord and ASCII coverage in export_native_menu.py |
| Initial UI | export_engine_ui.py report source output --asset-root menu | UI0001 includes camera computed from 30000CF0/CF1 via decode_camera02_tracks and sample_camera02_animation. Check 541 samples |
| Native UI | export_native_menu.py report initial-bundle output --fonts root --asset-root menu | UI0004 consumes camera tail, sprites, MGM tracks and fonts. Validate [cursor and dimensions](formats/engine-native-ui-interchange.md), scene agreement and exact EOF |
| Actor | export_prince_animation.py capture output --sources decoded-files | Calls export_prince_preview, prepares isolated prince.rjscene, actor, sheath, lighting, origins and sword files. Check component hashes and bindings with integration_prince_resources.py |
| Assembly | assemble_prince_balcony.py menu-scene isolated-scene decoded-menu output | Merged scene, placement, rebased sidecars and actor-integration.json. Check integration_prince_balcony.py against original inputs |
| Motion | export_prince_idle.py and export_prince_step.py actor output --sources decoded-files, step also takes --action ID. export_prince_movement_blend.py output --sources decoded-files | Write siblings by [action and extension](formats/actor-diagnostic-sidecars.md). Check timing, groups, skeleton and transition words |
| Runtime | jade-assets Scene::load, NativeMenu::load and jade-viewer | Read scene family and UI. No research reports, original executable, captured palettes or Python needed for playback. Isolate writable profiles |

For optional Rust tests, preserve the [motion profiles](observations/2026-12-12-prepared-package-tests.md).
A complete menu changes the finite-step and unblended walk experiments.
Copy only the listed files into fresh directories for those comparisons.
Keep the merged scene's leaf and placement even in a CPU-only replay.

Decoded data can be checked against [menu records](observations/2026-10-16-menu3d-records.md)
and [actor bundle hashes](observations/2026-11-13-prince-resource-preview.md).
The three recovered decoded.bin files under reports/prince-source-inputs/bundles
matched those SHA-256 values in this audit. Historical extraction supports
regeneration of all three by ID. The audit did not re-extract them.

* `FF0C0226` supplies Prince, skeleton, face, hair and shared textures.
  `FF030FA9` supplies costume, `FF05C7FE` equipment. These are archive IDs,
  distinct from inner keys. `prince_resources.py` COMPONENTS lists the
  twelve component keys. Resources.get deduplicates identical payloads
  and rejects ambiguity, excluding short declarations for full textures.
* prince_animation and prince_attachments resolve skeletal and rigid
  inputs. Sword mip source `13006B64` ends in a stored 8×8 level cropped
  to 8×4. Idle uses `330010E9`. Step looks up descriptors via `2D000ACC`,
  then the selected channel key and rate. Preserve opaque instruction
  tails as evidence. Placement uses checkpoint `0F0053D9` and prince_ground
  collision intersection. This establishes initial height only.
* `export_prince_preview.py:17–39,93` and `prince_actor_lighting.py` still
  consume native evidence. The recovered captures/sword-reflectionb
  folder uses its basename for the bindings text and draw text prefix.
  Indexed 800×600 target rows select state, texture stages and mesh.
  Each selected constants file holds 256×4 little-endian floats.
  Presence of a .ps sibling gates reflection. The packed tint and texture
  are source-derived. Preserve the marker even though this branch never
  reads the shader code. The minimal-copy experiment in
  `tests/integration_prince_resources.py:52–60` excludes streams, indices
  and captured textures for preview. It does not certify every exporter.
  Keep all original evidence, including binaries, private.
* Assembly substitutes source ambient and named lights using
  `prince_scene_lights`. Generated light terms retain captured provenance
  even though the placed direction updates with the camera. The captured
  draw state and constants remain blockers. No independent archive-only
  derivation of the complete capture subset has been demonstrated.
  Native idle palettes, particle draws, movement traces and GPU references
  in the [validation inventory](validation-inventory.md) are comparison
  inputs. Preserve their provenance independently of export inputs.

## Portability findings

The developer examples currently reference `menu3d-focused-*`, `menu-sky-moon-20261030`,
`camera02-transition-20261026`, `menu-effects-fix-*` and `native-ui-fonts-20261029`.
The historical effects report still records a former checkout and a
personal screenshot path. Since the pre-publication fix, Screens uses
the explicit extracted menu root or checkout-relative
`reports/POPData-extracted/menu`. Both UI exporters and the complete
simulation still require menus-assets but do not consult experiment.json.
The prototype still needs experiment.json. menu_report.py matches
MGM basenames across Windows and POSIX path styles. menu_viewer and
options_viewer read the selected extraction and verify SHA-256 against
that metadata. Pass --asset-root (PowerShell -AssetRoot) to override the
same checkout-relative default. An invalid override fails without trying
the historical path. styled_menu_pages only compares report and catalog
hashes. Retain generated layouts, images and fonts with their reports.

The assembly glob in `assemble_prince_balcony.py:45–48` can copy unrelated
same-stem files and retain legacy headers on copied sidecars. Stage only
known inputs in fresh folders. The assembler rewrites selected bindings,
not every copied signature. A mixed package may load successfully.
The current reference files have RJ signatures.

Expect byte stability for bounded extraction on identical verified bytes.
For Python image operations and numeric conversions record exact library
versions, options and input order. Absolute paths in JSON make byte equality
of reports unreliable. Native events and GPU timings are measurements.
Windows evidence does not establish portable paths, case, image rounding
or shader builds on Linux or macOS.

## Proposed preparation contract

Retain the existing README entry points. Start with a small declarative
list of inputs, steps and expected outputs. Manual calls remain useful
for diagnosis but leave implicit order and mixed directories. PowerShell
can reuse archive modules directly. A thin Python driver is preferable
once prerequisites are explicit because most downstream producers already
use Python. Invoke PowerShell explicitly for archives and avoid a second
decoder. A manifest records evidence, without implementing a build language.
Defer native replacements to the [runtime decision](decisions/0002-runtime-direction.md).

Proposed inputs are game ID, edition, read-only game root, fresh output
root, tool paths, optional capture/evidence roots, stage selection and
explicit resume policy. Reject unsupported hashes, missing files, aliases
into game or historical roots, ambiguous records and unrecognized outputs
before writes. Never launch, patch or download game files. No implicit
tool installs. Stage privately, verify, then promote only to an unused
destination. Report stage, ID, expected and actual version/hash and
the dependency blocking progress. Do not silently reuse legacy paths.

Keep `menu/` and `ui/` stable. Use `extracted/` only for stored bytes, `decoded/`
for expanded bundles, prepared/ for geometry, poses and font reports,
`actor/` for isolated output when retained. A local `manifest.json` should
record schema, game and edition, relative paths, archive and entry hashes,
inner keys, tool and library versions, source revision plus dirty input
hashes, parameters, dependency edges, format revisions, output lengths
and hashes, status (completed, skipped, blocked or failed) and limitations.
Invalidate descendants on changed keys or failed output verification.
Compare full hashes for same-generation builds and separately report
signature-aware legacy comparisons. Keep asset identity independent of
exchange encoding for later direct loading and other games.

## Consolidation gates in priority order

| When | Scope and dependency | Risk and reason | Validation and acceptance |
|---|---|---|---|
| Before publication, high | Review candidate tree and .gitignore with current untracked files | Sidecars and virtual environments outside ignored roots could leak | Dry-run paths, diff checks and binary review. Include replacements and docs only, no private artifacts |
| After, high | build_menu_pages.py and prototype tools with extracted BF assets | Screenshot dependency and generated report requirements | Rebuild menus-assets without inherited reports and compare the complete UI |
| After, high | export_prince_preview.py, prince_actor_lighting.py, assemble_prince_balcony.py with verified BIG inputs | Hidden capture dependencies and excess copies | Allowlist sidecars, test missing markers and isolate minimal inputs. Require equivalent 37 payloads and no unrelated files |
| After, medium | Profile portability checks | Filesystem semantics differ | Replay protection tests on Linux and macOS, including dangling links |
| After, medium | tests, jade-assets and tools with fixture manifest | False passes or loss of independent comparisons | Preserve test names, reject empty references, separate package and native jobs, log missing fixtures |
| After, medium | Optional preparation driver and local manifest after inputs stabilize | Stale cache, unsupported editions | Two clean roots, changed-input invalidation, no game writes, identical outputs, explicit blocked capture stages |
| After, medium | engine and developer guides on Windows, Linux x86_64 and macOS ARM64 | Case, runtime and compiler drift | Record build, default tests, strict Clippy diagnostics, Vulkan smoke and interactive profile checks per host |

The final archive-only gate requires a clean clone and supported game files
alone, with no inherited reports or captures. Until then label partial builds.
Continue menu and Prince collision research, resource foundations, direct
menu loading, first playable area and later game studies in roadmap order.
