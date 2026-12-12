# Independent reference validation, 2026-12-12

Revision 338b27a7dbd3ffa76cbad4fcbd0d97fe51dffef5, Windows x86_64,
Rust and Cargo 1.99.1, Python 3.12.16 and PowerShell 7.6.11. This CPU
campaign examined the 20 optional cases outside Package. **18 passed,
two lacked inputs** (12/13 Mixed, 4/5 Native, 2/2 Python). Each invocation
selected one exact test. Replays with alternate inputs below count once.
No classification, assertion, runtime or dependency changed.

Use the [matrix](../validation-inventory.md#ignored-rust-matrix) for full
names, variables and sibling rules. The names below are unique within
jade-assets. Thresholds are strict upper bounds unless marked otherwise.
Paths in this note are relative to private reports/. Preserve historical
inputs. Use new directories for every extraction or generated reference.

## Prince

| Function | Inputs and sampling | Observed maximum or count | Criterion |
|---|---|---|---|
| source_idle_native_rotations_and_sheath | RJ actor, idle, sheath plus historical idleposes | 29 poses, worst RMS 5.8428e-5 | RMS < 2e-4, sheath replay < 1e-4 |
| source_pose_parity | Isolated actor, matching sheath and poses | XYZ 7.748604e-7 | < 2e-5 |
| source_lighting_parity | Same actor and sheath, actorlight and lightingposes | RGB 1.013279e-6 | < 2e-5 and fixed vertices present |
| native_action16_weight_and_displacement | Four stages per complete positive-dt update | 136 updates, 5.845213e-6 | 136 and displacement error < 6e-6 |
| original_gpu_pelvis_removes_actor_trajectory | Rapid, actions 7/10/11/13/14, tick divided by 15 | 237 matrices, 1.0091066e-4 | 237 and residual < 2e-4 |
| original_rates_and_exit_frames | Input, controller and action 3 stages | 47 rates, 6 exact exits, 6.190876e-6 | < 7e-6 and exact modes |
| native_stationary_decisions_and_root_rotation | Stationary, decisions and stages | 4 decisions, 79 rotations, 6.516828e-7 rad | frames 1895/3039/4187/4584, angle < 1e-4, >50 rotations < 2e-4 |
| original_moving_selection_and_root | Moving, decisions, selection and stages | 13 decisions, 10 moving, 200 samples, 8.34465e-7 rad | exact selection counts, >100 samples < 2e-4 |
| captured_rapid_selection_and_rotation | Rapid, decisions, selection and stages | 2 reversals, 59 rotations, 8.34465e-7 rad | two action-14 routes, ≥50 samples < 2e-4 |
| original_flat_run_cadence | Rapid capture alone | 490 pairs, 9.536743e-7 | 490 and rate error < 2e-6 |

### Locating the references

* Copy menu.actor, menu.idle and menu.sheath from generated/tsot/menu
  beside a copy of menu-prince-rapid-20261211/menu.idleposes. Select the
  copied actor. Eight historical packages had identical idleposes hashes.
  The [idle study](2026-11-24-prince-idle-vulkan.md) reports matching
  selection-relative timing and RMS. Each f64 time precedes 34 local
  3×3 rotations. **Provenance not established for the exact conversion**
  from raw palettes to this file. Require a nonempty sample set separately.
  The checks at 18.7/23.7 s and cached versus replayed sheath at 18.5,
  18.7, 25, 40 and 80 s also exercise internal properties.
* Point ROOT_CAPTURE (all variable suffixes here take REJADE_) directly
  at prince-root-probe-20261126/prince-root-stages.bin. The
  [GOG trace](2026-11-26-prince-root-motion.md) compares weighted changes
  across primary evaluation to outgoing velocity times recorded dt.
  Both sides use the same event, limiting this to the measured relation.
* RELEASE_CAPTURE takes prince-compare-20261204-r2. Preserve frame order,
  input and controller records for the [keyboard branch](2026-12-10-prince-action3-release.md).
  TURN_CAPTURE takes prince-turn-select-20261210, MOVING_TURN_CAPTURE
  takes prince-turn-moving-20261211 (the December 10 moving folder
  recorded stationary behavior), RAPID_CAPTURE takes
  prince-turn-rapid-20261211-auto. Pair TURN_SCENE with the indicated
  [RJ profile](2026-12-12-prepared-package-tests.md). These are
  [observed decisions](2026-12-11-prince-native-turns.md) and
  [timed keyboard reversals](2026-12-11-prince-rapid-turn.md).
  Flat cadence checks the 12..16 clamped update, without terrain.
* BODY_REFERENCE takes prince-motion-fidelity-20261211/body-reference.bin.
  The private compare_native_body_root.py reads 4188-byte GPU records
  from body-palette.bin and derives ticks from stage deltas and rates.
  It reconstructs the observed pelvis via inverse bind and stores action,
  tick and 16 observed floats. Package tracks enter the analysis, while
  the stored matrix comes from the palette. Shared geometry and clock
  choices constrain independence. Historical absolute paths and a private
  helper prevent a portable rebuild as-is. See [motion fidelity](2026-12-11-prince-motion-fidelity.md).
  The release, three turn and body manifests record the same executable
  SHA-256 and completed sessions. This does not authenticate every earlier
  capture or extend these findings to other game editions.

### Regenerating the Python comparisons

From the repository root in a fresh PowerShell 7.6 session with NumPy
and the project Python dependencies, use the historical isolated
prince-light-origins-20261117 package. The scripts write beside the actor.
Do not pass the historical directory as their output.

~~~powershell
$env:PYTHONPATH = (Resolve-Path src).Path
$out = (New-Item -ItemType Directory -Path ("reports/pose-" + [guid]::NewGuid()) -ErrorAction Stop).FullName
foreach ($file in 'prince.actor','prince.sheath','prince.actorlight','manifest.json') { Copy-Item -LiteralPath "reports/prince-light-origins-20261117/$file" -Destination $out -ErrorAction Stop }
$sources = '0xFF030FA9','0xFF05C7FE','0xFF0C0226' | ForEach-Object { (Get-Item -LiteralPath "reports/prince-source-inputs/bundles/$_-decoded/decoded.bin" -ErrorAction Stop).FullName }
python tests/integration_prince_animation.py reports/prince-animation-20261114/prince-animation-state $out "$out/fit.json" --sources @sources
python tests/integration_prince_lighting.py $out --sources @sources
$env:REJADE_ACTOR_FIXTURE = Join-Path $out 'prince.actor'
~~~

Check each exit code. From engine/ use one exact matrix name per call,
for example

~~~powershell
$name = 'actor::tests::source_pose_parity'
$result = cargo test -p jade-assets --lib $name --locked -- --ignored --exact --color never
$code = $LASTEXITCODE
$result
if ($code -ne 0 -or $result -notcontains 'running 1 test' -or $result -notcontains "test $name ... ok") { throw "Expected one pass for $name" }
~~~

Both historical and regenerated comparisons passed at 0, 0.5, 1, 1.7,
2, 3 and 4 seconds over 8799 vertices. The 739148-byte poses matched
exactly. Only OJCLR001 became RJCLR001 in the 739160-byte lightingposes.
Counts, times and all numeric payload bytes matched. See the
[layouts](../formats/actor-diagnostic-sidecars.md#comparison-files-outside-runtime).

Animation consumes basename-prefixed bindings, draws and clock files.
Its separate [palette check](2026-11-14-prince-skeletal-animation.md)
fits 11 frames on a 0..20 tick grid in 0.01 increments (worst RMS
8.6484e-5). The expected XYZ instead use manifest draw order, original
faces, shared exporter influences, skeleton and sheath evaluation.
Lighting reads packaged weights, local points, normals, light parameters
and fixed-material flags, then evaluates a Python shader formula with
source animation. The two Python implementations exercise Rust evaluation
against shared inputs. Neither establishes action timing or rendered pixel
parity. The isolated actor and sheath matched the current merged payloads
after their eight-byte headers. The light payload differed, as expected
after assembly. Keep this pairing explicit.

## Environment

The seven scene-based flight and particle checks passed both with the
complete RJ scene and with fresh copies of only menu.rjscene, menu.leaf
and the indicated sidecar. Rain vertices require no scene. For archived
captures select the directory containing the files after extraction,
preserving each draw's basename. The matrix defines the V triplets.

| Function | Private input under reports/ | Result and limit |
|---|---|---|
| gog_turns | menu-mesh-flight-evidence-20261104/flight-captures.zip, paths | 7136 frames per instance, ≥50 s and ≥6 switches, worst position 0.030645 < 0.15 and heading 0.64194° < 2° |
| gog_wings | Same archive, study | 132000 corners per instance, exact XY/UV, local Z max 1.193e-7 < 0.01 and RMS ≤2.038e-8 < 2e-4 |
| native_captured_vertices | rain-appearance-20261103 | 18 draws, 4602 corners, bit-exact XYZ |
| native_splash_corners | splash-draw-20261104 | 72 draws, 4326 corners, max 4.769e-7 < 0.002 |
| native_bird_corners | menu-fauna-evidence-20261104/native-captures.zip, birds-track/ | 78 draws, 3258 corners, max 4.769e-7 < 0.002 |
| native_pollen_draws | menu-pollen-evidence-20261104/pollen-capture.zip | 106 draws, 12678 corners, max 7.630e-6 < 2e-5 |
| native_pollen_birth_and_motion | Same archive, RNG and states | 45 births, 51827 updates, 26 transitions, position 7.630e-6 < 2e-5, velocity 1.193e-7 < 1e-6 |
| native_fog_draws | fog-life-evidence-20261105/fog-life-captures.zip, fog-life/ | 204 draws, 21348 corners, max 7.630e-6 < 0.002 |
| native_fixture_chain | Missing hangfire-weights2-modifiers.bin | Blocked. Need 62 ordered pairs, flags 21 then 4, 41664 corners, local error < 1e-6 |
| native_fixture_clock | Missing fixture-sync-events.bin | Blocked. Need four sequences of 1201 consecutive updates, exact phase bits from zero |

[Flight](2026-11-04-menu-mesh-flight.md) uses three instances matched by
scale, captured intervals and submitted geometry. The draw tests rebuild
six corners per particle from captured state and descriptor colors,
checking UV bits, packed colors and XYZ against the captured vertex buffer.
Scene-based cases take billboard axes from the sidecar. This conditions
the comparison on observed inputs. [Rain](2026-11-03-rain-appearance.md)
uses marker frames 20–22, 120–122 and 240–242. Keep
[splash](2026-11-04-splash-emitter-link.md), [bird](2026-11-04-menu-birds-and-flies.md),
[pollen](2026-11-04-vulkan-pollen.md) and [fog](2026-11-08-vulkan-fog-cursor.md)
series separate. Pollen motion uses recorded random inputs and previous
states. It checks sizes within 1e-6 and lifetime within 2e-6, without
claiming synchronization of the game's global random stream.

For [fixture replay](2026-11-10-vulkan-fixtures.md), recover the original
[modifier observations](2026-11-10-hangfire-lighting.md) and startup event
stream first. The historical menu-fixtures-20261110 directory has the
required mesh sibling. It matches the 2212-byte decoded 2E004CC0 record
used by both fixture objects. This verifies a shared source for weights,
while independent deformation outputs remain missing. A clock or
frequency file alone cannot supply per-modifier phase events. No game,
graphics session or new capture was run. See the
[dependency map](../resource-preparation.md#reference-roles) for remaining work.
