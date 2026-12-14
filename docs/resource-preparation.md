# TSoT PC GOG resource preparation and consolidation

**Status, 2026-12-12.** The current runtime inputs are local `menu/` and `ui/`
under `reports/generated/tsot`. A clone alone can run synthetic tests.

[Developer setup and existing-report commands](../README-dev.md#native-menu-workflow)
cover only part of production. In particular, the scene command there
prepares scenery before actor assembly. No archive-only rebuild is proven.

The [cross-platform campaign](observations/2026-12-13-cross-platform-consolidation.md) at 05bb02f matched 37/37 runtime files on Windows and
Manjaro and 36/37 on Apple Silicon. Only the merged scene differed.
The corrected producer preserves the common world height when all three
support vertices have exactly equal Z. Slopes still use interpolation.
By December 14 all three hosts had independently reproduced all 37 Full
files from the corrected sources and the required inputs. This result
covers the tested PC GOG menu package. Check the scene SHA-256 after
a fresh Full run on each host. Never substitute a reference scene.

## Rebuild the diagnostic menu

Use PowerShell 7.6 from the repository root and the configured Python
interpreter. The [v1 contract](formats/tsot-preparation-manifest.md)
separates the fixed 22-step recipe from private paths. The original
archives stay read-only. Use a fresh run ID. Run the blocks in order in one script. The second preference makes nonzero native exits terminating errors alongside PowerShell errors.

~~~powershell
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$idRun = [guid]::NewGuid().ToString('N')
$root = (New-Item -ItemType Directory "reports/prepare-inputs-$idRun").FullName
foreach ($id in 'FF000CB9','FF030FA9','FF05C7FE','FF0C0226') { & ./tools/Extract-BIG.ps1 -Path ./game/TSoT-GOG/prince.bf -Id "0x$id" -OutputDirectory "$root/$id-stored" | Out-Null; & ./tools/Expand-POPLzo.ps1 -Path "$root/$id-stored/$id.stored.bin" -OutputDirectory "$root/$id" | Out-Null }
& ./tools/Extract-BF.ps1 -Path ./game/TSoT-GOG/POPData.BF -All -OutputDirectory "$root/bf" | Out-Null
foreach ($size in 10,12,14,16,18,20,22,24,26,28,36,48) { & ./tools/Read-MFT.ps1 -Path "$root/bf/menu/fonts/atlantis mf regular $size.mft" -OutputDirectory "$root/fonts/$size" | Out-Null }
$inputs = @{ menu = @{path="$root/FF000CB9/decoded.bin"}; assets = @{path="$root/bf/menu"}; fonts = @{path="$root/fonts"} }
@{schema_version=1; inputs=$inputs} | ConvertTo-Json -Depth 5 | Set-Content "$root/ui.json" -Encoding utf8
python src/prepare_tsot.py "$root/ui.json" "reports/prepare-ui-$idRun" --profile UI --plan
python src/prepare_tsot.py "$root/ui.json" "reports/prepare-ui-$idRun" --profile UI
~~~

For UI alone, only the FF000CB9 iteration is necessary. For Full, set
$actorCapture to the actual historical draw folder. The following example
uses the retained directory described below. Keep its basename intact.

~~~powershell
$actorCapture = (Get-Item -LiteralPath 'reports/prince-source-inputs/captures/sword-reflectionb' -ErrorAction Stop).FullName
$inputs.capture = @{path=$actorCapture}
foreach ($id in 'FF030FA9','FF05C7FE','FF0C0226') { $inputs[$id.ToLowerInvariant()] = @{path="$root/$id/decoded.bin"} }
@{schema_version=1; inputs=$inputs} | ConvertTo-Json -Depth 5 | Set-Content "$root/full.json" -Encoding utf8
$run = "reports/prepare-full-$idRun"
python src/prepare_tsot.py "$root/full.json" $run --plan
python src/prepare_tsot.py "$root/full.json" $run
python src/prepare_tsot.py "$run/menu" "reports/prepare-step-$idRun" --copy --profile Step
python src/prepare_tsot.py "$run/menu" "reports/prepare-walk-$idRun" --copy --profile Walk
~~~

Check each native exit code and run.json before consuming outputs.
Keep the manifest, paths and logs private. See the [validation matrix](validation-inventory.md#ignored-rust-matrix)
for selecting exact tests. Never remove siblings from a complete package.

### Executed dependencies

1. BIG extraction and POP LZO expansion produce the decoded menu and
   three actor inputs. BF extraction supplies the menu tree. Read-MFT
   exports font.json, glyphs.csv and atlas.png per size. These manual
   PowerShell steps preserve their own extraction records.
2. The geometry and Camera02 branches independently consume FF000CB9.
   The camera preview includes its own diagnostic assembly. Materials
   consume scene.obj, scene.json, PNG stages, poses.json and FF000CB9.
   Geometry uses yaw/pitch zero and 59.37908° vertical FOV. Export uses
   time zero, animated UV, normal masonry fog and the decoded palm source.
3. build_menu_pages calls Read-MFT and Export-DDSPreview with pwsh to
   regenerate menus-assets under pages/. The initial UI uses this
   catalog, extracted assets and the menu camera. UI4 uses those pages,
   textures, MGM tracks, UI0001 camera tail and the separate font tree.
   No historical experiment.json or comparison screenshot is needed for
   this route. Research widgets and previews may have other prerequisites.
4. The isolated actor requires three bundles and historical state.
   Assembly joins scenery and actor with decoded placement and lighting.
   Its menu glob only sees the checked scenery stage. Actor, sheath,
   origins and effect siblings are copied from newly generated files.
   Reflection, sword mips, actorlight, placement and scene are assembled.
5. The isolated actor anchors idle and action exports. Step, walk, stop,
   rest and release select actions 16, 4, 17, 1 and 3. Turn suffixes give
   their action IDs. Blend reads source transition maps. These stages can
   run independently of assembly. Final selection enforces cumulative
   groups because Scene::load probes siblings. The prepared target
   contains menu/menu.rjscene and ui/menu.rjui for Full. No profile,
   native capture, comparison poses or validation mesh is installed.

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
| Font atlases | Read-MFT.ps1 -Path … -OutputDirectory … for sizes 10,12,14,16,18,20,22,24,26,28,36,48 | Each size folder needs font.json, glyphs.csv and atlas.png. Check SizeWord and ASCII coverage in export_native_menu.py |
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

## Longer-term preparation contract

The [v1 driver](formats/tsot-preparation-manifest.md) covers downstream generation and verified profile copies. The following broader proposal remains future work.

On Windows the fixed driver already rebuilds UI4 in a fresh destination,
runs Full with the 94 historical Prince inputs and projects eight profiles.
PowerShell handles extraction and font decoding outside the graph.
The driver checks selected inputs again before reporting success.
The archive-to-runtime proposal below would extend that boundary.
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
| Before release | Native Linux and macOS | Case, toolchain and driver differences | Repeat public tests, preparation, profile isolation, private comparisons, Vulkan and interactive checks |
| Later | Prince draw inputs | Full still requires historical evidence | Derive equivalent inputs from archives and compare all 37 files |
| Later | Independent references | Incomplete idle pose conversion provenance | Preserve the separate native and Python comparisons and document conversion evidence |

The final archive-only gate requires a clean clone and supported game files
alone, with no inherited reports or captures. Until then label partial builds.
Continue menu and Prince collision research, resource foundations, direct
menu loading, first playable area and later game studies in roadmap order.

## Reference roles

The [independent reference campaign](observations/2026-12-12-independent-reference-validation.md)
records the tested pairings and private paths. Read the columns as roles
in these workflows. Some inputs serve more than one role.

| Data and producer | Preparation consumer | Runtime consumer | Validation consumer and scope |
|---|---|---|---|
| Original PC GOG archives → extraction and decoding | Menu3D FF000CB9 and Prince bundles feed scene, mesh, motion and lighting tools | None directly here | Source checks and Python reconstruction share decoded resources |
| Native actor draw bindings, state, constants and shader markers | export_prince_preview and prince_actor_lighting select geometry and material state, light parameters and fixed-material flags | Derived actorlight and scene only | Python RGB reuses those parameters. Separate animation-state draws check palettes. Keep capture identities distinct |
| Isolated actor, sheath, actorlight and manifest from export_prince_animation | Assembly copies actor and sheath, adjusts lights and uses decoded placement. Idle and step exporters validate actor compatibility | Actor and relevant sidecars, never the manifest | Python positions share draw order and influence logic. Lighting uses exported weights and normals. Rust reads the paired actor |
| Source actions, skeleton and transition maps → idle, step and movement blend exporters | Prepare complete groups for the selected profile | Actor movement and idle controllers | Turn and pelvis comparisons use the [profile ladder](observations/2026-12-12-prepared-package-tests.md). Observed release behavior informed channel selection |
| Decoded menu → export_engine_materials via export_rain_controls, export_mesh_flight and export_fixture_controls | Source records, geometry, draw indices and weights | Scene, leaf and enabled effect siblings | Flight and particle tests use selected effect data. The separate fixture mesh repeats source bytes |
| GOG idle rotations, controller, stages, decisions, selection and GPU matrices | No direct input to the motion exporters found | None | Actor and movement comparisons. Keep parent palettes, clocks and helper versions to audit derived files |
| GOG modifier events, vertex buffers, descriptors, particles, flight rows and RNG/state streams | No direct input to the examined effect exporters found | None | Native replay and Mixed comparisons. Captured state conditions the predicted draw |
| Python poses and lightingposes from integration scripts | No package requirement | None | Differential XYZ and RGB inputs. Preserve the reference generation separately from Rust output |
| Logs, fit reports, integrity inventories and old research folders | Historical evidence unless an explicit dependency above applies | None | Traceability, never substitute outputs for missing native samples |

For future separation, keep originals read-only, decoded inputs and
capture-dependent preparation identifiable, and generated/tsot for runtime
data. Retain historical reports and archive member paths. Keep optional
comparisons as distinct logical sets, with fresh validation outputs per
run. No directory move is required. A move of the actor capture must
preserve its basename-derived file prefixes. A move of comparison data
must preserve the actor sibling rules, fixture mesh filename and complete
draw triplets or provide isolated copies. Redirect the corresponding
[matrix variables](validation-inventory.md#ignored-rust-matrix). Do not
stage comparison files through the broad menu assembly glob.

Record original and decoded hashes, producer revision and options, ordered
inputs, capture version and clock, derived reference lineage, package
generation, required and excluded siblings, validation-only files,
expected sample counts and output boundaries before automating this.
Existing Python outputs can be reproduced with the retained inputs.
Archive-only preparation, idle reference conversion and regeneration of
the original capture sessions remain unverified.
