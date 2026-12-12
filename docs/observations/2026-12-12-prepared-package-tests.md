# Prepared package tests on Windows, 2026-12-12

At a4f6faa, all 14 Package cases selected exactly one ignored jade-assets
test each. The complete generated/tsot menu passed 11 twice. Three
comparisons failed twice with the complete menu. All 14 passed with the
profiles in the [matrix](../validation-inventory.md#ignored-rust-matrix)
using unchanged RJ files in separate directories. The three early cases
also passed against existing December 4 OJ step and walk exports.
Only the documentation changed between campaigns. No test was blocked
or reclassified. All runs were CPU-only on Windows x86_64.

## Reading the profiles

Each profile describes a small sufficient set for this particular merged
menu. Extensions below share the menu stem. Actor + sheath reads just
menu.actor and menu.sheath. Base includes menu.rjscene, actor, placement
and leaf. The leaf is required by a blend-7 draw even for movement tests.
Placement maps the actor into a larger vertex buffer. An isolated actor
scene lacks that balcony mapping. The origins case also needs matching
light slots and bone assignments. A successful minimal run exercises
fewer optional features than the complete scene.

| Profile | Add to preceding row | Behavior enabled |
|---|---|---|
| Base | As above | Grounded upload |
| Step | step | Finite start |
| Walk | walk, stop, rest | Continuous clips |
| Blend | blend | Transition words |
| Release | release | Filtered release |
| Stationary | turn7, turn8, turn10 | Stationary turns and run cadence |
| Moving | turn11, turn12, turn13 | Moving turns and bridges |
| Rapid | turn14 | Rapid reversal |

Scene::load probes same-stem siblings. Keep groups together. For “only”
rows stop at the indicated stage. All other Package rows also passed with
the complete menu, including its idle, equipment and effect siblings.
Neither UI nor profile nor actor-integration.json is read by these tests.

## Controlled comparisons

* Adding Walk to Step breaks pose equality on pause (step.rs:494) and
  the eight-direction distance bound (line 543, 1.744988 within 2e-5).
  The finite clip should hold its terminal pose and reset. Continuous
  locomotion instead advances into other phases.
* Adding Blend to Walk breaks line 435. The unblended expectation sums
  bone 62 at start frame 6, six walk endpoints and frame 7.5, with
  distance error below 0.001. Transition weighting changes travel.
  See [source clips](2026-12-04-prince-source-step.md) and
  [transition weights](2026-12-04-prince-locomotion-blend.md).
* The running-loop test failed with Blend and Release at blend.rs:769,
  then passed with Stationary. Step::speed uses run_rate for phase 1
  when turns are present. The test samples around 10/12 s and checks
  both position continuity and single application of translation to
  within 1e-4. See [motion fidelity](2026-12-11-prince-motion-fidelity.md),
  [turns](2026-12-11-prince-native-turns.md) and
  [rapid interruption](2026-12-11-prince-rapid-turn.md).
* The balcony check uses the [native height](2026-11-15-prince-ground-placement.md)
  1.3420553 within 1e-6 at five times. Cached sheath transforms equal
  direct replay even on irregular seeks. Receiver origins changed 938
  vertices with maximum RGB delta 0.000043988228 and unchanged geometry.

These checks establish bounded regression properties, including transition
continuity and repeated presentation schedules. The embedded height gives
one independent constraint. None reads a fresh original-game trace.
The other 20 ignored cases still need separate evidence (13 Mixed,
five Native, two Python). No graphics or cross-platform result is implied.

## Replay one case

Use PowerShell 7.6 from engine/ in a fresh session. Choose the exact name
and variable from the matrix. For the complete menu, for example,

~~~powershell
$scene = (Get-Item -LiteralPath '../reports/generated/tsot/menu/menu.rjscene' -ErrorAction Stop).FullName
$env:REJADE_BALCONY_SCENE = $scene
$name = 'actor::tests::source_grounded_balcony_upload'
~~~

For the sheath case set REJADE_ACTOR_FIXTURE to the absolute menu.actor
path. For the two Step tests or the Walk test, create a fresh directory
using the following lines instead of the balcony example. Set $stage to
'Walk' for continuous locomotion or change $name for the second Step case.

~~~powershell
$stage = 'Step'
$source = Get-Item -LiteralPath '../reports/generated/tsot/menu' -ErrorAction Stop
$dest = New-Item -ItemType Directory -Path ("../reports/package-" + [guid]::NewGuid()) -ErrorAction Stop
$extensions = @('rjscene','leaf','actor','placement','step')
if ($stage -eq 'Walk') { $extensions += 'walk','stop','rest' } elseif ($stage -ne 'Step') { throw 'Unknown stage' }
foreach ($ext in $extensions) { [IO.File]::Copy((Join-Path $source.FullName "menu.$ext"), (Join-Path $dest.FullName "menu.$ext"), $false) }
$scene = Join-Path $dest.FullName 'menu.rjscene'
if ($stage -eq 'Walk') { $env:REJADE_WALK_SCENE = $scene } else { $env:REJADE_STEP_SCENE = $scene }
$name = if ($stage -eq 'Walk') { 'actor::step::tests::original_continuous_walk_stop_restart_and_frame_rates' } else { 'actor::step::tests::original_step_pause_terminal_and_reset' }
~~~

Run the chosen case and check the exact result. Close the temporary
session afterwards. Never remove siblings from an existing package.

~~~powershell
$result = cargo test -p jade-assets --lib $name --locked -- --ignored --exact --color never
$code = $LASTEXITCODE
$result
if ($code -ne 0 -or $result -notcontains 'running 1 test' -or $result -notcontains "test $name ... ok" -or -not ($result -match '^test result: ok\. 1 passed;')) { throw "Expected one passing test for $name (Cargo exit $code)" }
~~~
