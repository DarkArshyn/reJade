# Validation inventory, 2026-12-12

See [developer commands](../README-dev.md#testing-and-validation).
This inventory records the Windows pre-publication follow-up, the subsequent clean-checkout cross-platform validation and the current automated test inventory.

See [downward support and vertical drift](observations/2026-12-23-native-support-and-vertical-drift.md) for the scope of the three support tests.

See [contextual resource access](observations/2026-12-24-contextual-resource-access.md) for the scope of the five resource tests.

Discovery counts, assertions, executed tests and passes are distinct.

Historical pass counts are recorded in the [migration log](observations/2026-12-12-rejade-migration.md).

## Pre-publication follow-up

Windows runs passed 222 Python tests and 94 Rust tests with 34 ignored.
The Windows file-lock test and Unix dangling-link test are mutually
exclusive. The latter was not run. Four valid isolated viewer smoke
sessions reported a combined software count of 320 frames with zero reported validation errors.
Invalid selected current and legacy files failed startup as expected.
Smoke suppresses saves. Disk replacement and preference round trips
are tested separately. Both UI stages were rebuilt with explicit assets
and the entire native UI file matched the reference, including its header.

Keep generated sidecars private. The .step and .blend patterns also
match unrelated files. Prefer constructing synthetic fixtures in tests.
If a reviewed synthetic file must be tracked, use a narrow path exception
after provenance review rather than weakening the global exclusions.

## Clean-checkout cross-platform validation

Validated on 2026-12-12 using commit
`2c3dd02eb44bb79eb4b4b4e360fb0fd4ad3d553e`.

| Platform | PowerShell/C# checks | Python tests | Rust tests passed | Rust tests ignored |
| --- | ---: | ---: | ---: | ---: |
| Windows x86_64 | 398 | 222 | 94 | 34 |
| Manjaro Linux x86_64 | 398 | 222 | 94 | 34 |
| macOS ARM64 | 399 | 222 | 94 | 34 |

All final campaigns completed without test failures.

The additional macOS PowerShell check covered five exact synthetic DDS
RGBA comparisons against Pillow through an explicitly selected Python
interpreter.

Windows and Unix platform-specific profile protection tests passed on
their respective platforms.

All three native Rust workspace builds succeeded without source or
Cargo.lock changes.

The macOS build produced a non-blocking future incompatibility warning
in the transitive dependency `block v0.1.6` under Rust 1.100.0.

The 34 ignored Rust tests still require private resources, prepared
packages or native reference data.

Live Vulkan rendering, original-resource validation and private fixture
coverage were outside the scope of this campaign.

See the [complete validation report](observations/2026-12-12-clean-checkout-validation.md).

## Default and optional suites

The [Windows candidate](observations/2026-12-12-consolidation-validation.md)
adds seven preparation tests to the earlier 239. They cover capture selection,
file set changes, mutation and producer identity, independent branches,
archive metadata, malformed contracts and late copy changes. Repeat the
[recipe](resource-preparation.md#rebuild-the-diagnostic-menu) in fresh roots,
compare all 37 files and use the eight profiles with the exact matrix below.
All 34 passed separately on Windows. The later [cross-platform campaign](observations/2026-12-13-cross-platform-consolidation.md) records all three platforms at 05bb02f.
The [corrected candidate](observations/2026-12-13-cross-platform-consolidation.md#native-results-on-2026-12-14)
passed 1,030 distinct checks per host across all three platforms.
The 652 inclusive checks include the 399 synthetic checks. Add 249 Python,
95 default Rust and 34 explicitly selected Rust cases. Count syntax checks,
stress runs, integrations and binary comparisons separately.

* Keep 67 `tests/test_*.py` modules, 249 test methods and 249 discovered
  cases. No game inputs or live GPU expected. Use Python with NumPy,
  Pillow and Tk imports available. Camera and balcony parsers exercise
  bounded evidence, menu tests cover state, projection, effects and
  exports, Prince tests isolate animation, resources and grounding.
  Keep malformed data and rejected hypotheses as regression cases.
* Keep 11 `tests/Test-*.ps1` suites under PowerShell 7.6 with managed
  decoders. Historical synthetic / inclusive original check totals:
  BF 68/150, BIG 33/38, compression 25/34, extraction 37/42,
  DDS 36/101, MFT 34/59, text preview 14/39, MGM 54/73, links
  30/44, POP-LZO 44/46, DAT 23/26. Thus 398 baseline public checks
  or 652 with private resources in the recorded campaign.
  Preserve archive boundaries separately from decompression.
  Compare-DDSReference.py adds a Pillow oracle.
  The optional synthetic Pillow comparison adds one counted check
  covering five exact RGBA comparisons, increasing the public total
  to 399. This was validated on macOS ARM64 on 2026-12-12.
  tests/reference/Build-LzoReference.ps1 and oracle.c need separate
  native tools and miniLZO for optional differential coverage.
* The Windows inventory contains 193 Rust tests across 33 files,
  with 150 default tests and 43 ignored tests requiring private fixtures.
  Default tests exercise CPU logic including renderer math, window
  policy, parsing and state. A workspace build needs its shader
  toolchain. The public Rust workspace suite has been validated from
  fresh reJade checkouts on Windows x86_64, Linux x86_64 and macOS ARM64,
  with 94 passing tests and 34 ignored tests per platform on 2026-12-12.
  Live Vulkan validation and private fixture coverage remain separate.

| engine/ path | Tests compiled per host | Ignored |
|---|---:|---:|
| apps/jade-viewer/src/direction_input.rs | 1 | 0 |
| apps/jade-viewer/src/main.rs | 9 | 0 |
| crates/jade-assets/src/actor.rs | 24 | 9 |
| crates/jade-assets/src/actor/sheath.rs | 1 | 0 |
| crates/jade-assets/src/actor/step.rs | 8 | 3 |
| crates/jade-assets/src/actor/step/blend.rs | 7 | 6 |
| crates/jade-assets/src/actor/step/release.rs | 2 | 2 |
| crates/jade-assets/src/actor/step/turn.rs | 9 | 7 |
| crates/jade-assets/src/actor/tsot_idle.rs | 2 | 0 |
| crates/jade-assets/src/balcony.rs | 13 | 4 |
| crates/jade-assets/src/support.rs | 3 | 0 |
| crates/jade-assets/src/curtain_field.rs | 1 | 0 |
| crates/jade-assets/src/fixtures.rs | 5 | 2 |
| crates/jade-assets/src/flight.rs | 4 | 2 |
| crates/jade-assets/src/lib.rs | 15 | 0 |
| crates/jade-assets/src/native_mips.rs | 3 | 0 |
| crates/jade-assets/src/native_ui.rs | 12 | 0 |
| crates/jade-assets/src/palms.rs | 2 | 0 |
| crates/jade-assets/src/rain.rs | 14 | 6 |
| crates/jade-assets/src/reflection.rs | 1 | 0 |
| crates/jade-assets/src/resources.rs | 5 | 0 |
| crates/jade-assets/src/settings.rs | 3 | 0 |
| crates/jade-assets/src/ui.rs | 4 | 0 |
| crates/jade-render-vulkan/src/draw_order.rs | 6 | 0 |
| crates/jade-render-vulkan/src/frame_timing.rs | 1 | 0 |
| crates/jade-render-vulkan/src/uv_motion.rs | 2 | 0 |
| crates/jade-render-vulkan/src/window.rs | 2 | 0 |
| crates/jade-archive/src/big.rs | 12 | 0 |
| crates/jade-archive/src/envelope.rs | 6 | 0 |
| crates/jade-archive/src/lzo.rs | 8 | 0 |
| crates/jade-archive/src/popdata.rs | 6 | 0 |
| crates/jade-archive/tests/original_archive.rs | 1 | 1 |
| crates/jade-archive/tests/popdata.rs | 1 | 1 |

The original contribution added 14 default tests and one ignored test.
[Reader hardening](observations/2026-12-23-big-reader-hardening.md) added nine
default tests. The [index follow-up](observations/2026-12-23-native-archive-index.md)
adds seven default tests and one ignored test. [Stored reads](observations/2026-12-24-native-archive-content.md) add two default tests. The totals include these files and exclude the compile-only
documentation example.

The viewer's main.rs contains ten test attributes. Windows compiles the
locked-profile case and Unix compiles the dangling-profile case, so each
host runs nine tests from that file.

The [2026-12-15 movement replay](observations/2026-12-15-camera-relative-movement.md)
includes three new public tests in `actor::step::tests`:

* `camera_axes_and_diagonals` checks rotated and non-orthogonal axes.
* `camera_horizontal_threshold_is_strict_per_axis` checks degenerate axes and threshold boundaries.
* `camera_matches_world_through_rotated_placement` compares independent actors through movement and reset.

The 98 public tests in that replay include these three. Together with 34 private cases
they make 132 Rust tests per host. Across three hosts the candidate ran
294 public and 102 private cases (396 executions). The 285 baseline
executions, 702 sample comparisons, 36 integrations and three independent
smokes are separate. The temporary trace test is outside this inventory.

The [actor evaluation follow-up](observations/2026-12-15-actor-evaluation.md)
passed 99 default and 36 individually selected private tests on Windows.
The synthetic case `actor::tests::fractional_sheath_queries_preserve_whole_steps`
runs by default. The two new Package cases below reuse Blend. Native
Manjaro and macOS validation is deferred for this addition.

The [CPU preparation candidate](observations/2026-12-16-actor-preparation.md)
adds `actor::tests::actor_preparation_requests_only_the_required_view_inputs`.
Windows passed 100 default and 36 private tests. Differential probes and
repeated targeted runs are outside those totals.

The [CPU session](observations/2026-12-17-cpu-session.md) adds
`actor::tests::session_prepares_actor_and_advances_effects_once_per_attempt`
and the private `actor::tests::session_preserves_history_between_commands`.
Windows passed 101 default and 37 private tests on 2026-12-17.
Native Manjaro and macOS replays are pending.

The [balcony contact diagnostic](observations/2026-12-17-balcony-contacts.md)
adds four synthetic tests and one private comparison. On Windows,
105 default and ten individually selected private tests passed.
The remaining 28 private tests were not rerun.

The [side retry experiment](observations/2026-12-18-balcony-side-retry.md)
adds two public and two private tests. Windows passed 107 public tests
and 12 distinct private tests, including two separate runs of the native
retry test with different captures. The other 28 private tests were deferred. Before replaying the native
retry test, verify all three streams against the same capture's SHA-256
manifest. File sizes alone cannot establish provenance.

The [contact scheduling replay](observations/2026-12-19-contact-scheduling.md)
adds three public tests and one private test. The initial Windows run
passed 110 public tests and four distinct private tests. The remaining
37 private tests were deferred. The integrated Windows build passed all nine
public balcony tests and the private scheduling test.
Verify the extended capture against its
private manifest before running the scheduling test.

The [lower-sphere follow-up](observations/2026-12-20-native-interactive-contact-activation.md)
reports offline measurements on the Windows GOG build. It adds no tests.

## Explicit Python integration scripts

34 files, outside unittest discovery. Prefix each name with
`tests/integration_` and append .py. Inputs below are argument names,
not guaranteed complete commands. Inspect each entry point for defaults
and outputs. Keep src importable. Use private data and fresh directories,
including writable copies for pose writers. These are not clean-clone
checks. CPU image comparisons need no live GPU even when the evidence
came from one. Tk needs a display. Vulkan runs need a viewer, driver,
validation support and, for PPM capture, the LunarG screenshot layer.
See [Windows integration results](observations/2026-12-12-integration-workflows.md).

| Subject | Inputs and options | Runtime | Recommendation |
|---|---|---|---|
| actor_head_texture | source capture baseline | CPU | Research-only |
| actor_head_vulkan | scene reference output --viewer | Vulkan | Keep |
| actor_light_terms | captures | CPU | Research-only |
| ambient_shader | capture scene | CPU | Research-only |
| camera02_generated_light | capture output | CPU | Research-only |
| cursor_fog | captures menu textures | CPU | Research-only |
| effects_style | report [--asset-root] | Tk CPU | Keep |
| fog_cursor_lifecycle | captures menu scene mgm | CPU | Research-only |
| gamma_bridge | --scene --menu --report --output [--asset-root] [--viewer] [--settings-format] | Tk Vulkan | Keep |
| generated_light_pixels | source poses output --viewer --profile | Vulkan | Keep |
| hangfire_modifiers | capture menu | CPU | Research-only |
| light_contributions | captures sources | CPU | Research-only |
| light_receivers | captures sources --previous | CPU | Research-only |
| menu_additive | scene output --viewer | Vulkan | Keep |
| menu_blur | scene output --viewer | Vulkan | Keep |
| menu_fauna | capture_root | CPU | Research-only |
| menu_vegetation | scene capture_directory | CPU | Research-only |
| menu_widgets | report | Tk CPU | Keep |
| prince_animation | capture package output --sources | CPU | Research-only |
| prince_attachments | capture output --sources | CPU | Research-only |
| prince_balcony | menu actor merged source capture output | CPU | Research-only |
| prince_balcony_poses | scene output --viewer | Vulkan | Keep |
| prince_lighting | package --sources | CPU | Keep |
| prince_resources | capture --sources --output | CPU | Research-only |
| prince_scene_lights | source capture output | CPU | Research-only |
| prince_sheath | capture output --sources | CPU | Research-only |
| prince_vulkan | scene output --viewer --seconds | Vulkan | Keep |
| rain_appearance | directory | CPU | Research-only |
| rain_vulkan | scene output --viewer --effect | Vulkan | Keep |
| receiver_origins | capture manifest output | CPU | Research-only |
| splash_appearance | directory | CPU | Research-only |
| sword_material_slots | capture manifest | CPU | Research-only |
| sword_mips | capture manifest | CPU | Research-only |
| sword_reflection | capture manifest --camera | CPU | Research-only |

The eight viewer integrations accept an optional --viewer. The default
is the checkout's engine/target/debug/jade-viewer (.exe on Windows).
All require a new output directory below reports/ without parent traversal
or redirected paths. Choose a fresh name on retries. The ten updated
integration entry points reject optimized Python because assertions are
part of their checks. Other research scripts may still rely on assertions.

Keep separate widget focus and styling checks. Gamma requires UI0001
and a matching scene, while sprite menus reject --settings. See the
[bridge contract](formats/graphics-settings-interchange.md).
The vegetation check also requires the scene's matching manifest.json
and independent plant-motion-clock.bin and plant-motion-vb.bin.
Keep check_native_ui_resources.py for v3 RGBA checks. The new
test_native_cursor.py covers only the v4 wire encoding. Research-only
rows still depend on bounded evidence. No retirement proposed.

## Ignored Rust matrix

Every row belongs to jade-assets. The two ignored jade-archive tests
are [decodes_every_entry](observations/2026-12-23-native-big-reader.md)
and [indexes_original_popdata](observations/2026-12-23-native-archive-index.md).
For the jade-assets rows, from engine/ set each listed variable
to an absolute private path, then substitute the full first column in
`cargo test -p jade-assets --lib MODULE::tests::NAME --locked -- --ignored --exact --color never`.
Require one selected test. The names point to the source under
`crates/jade-assets/src` (module segments become directories). Ignore
reasons are missing private inputs, not GPU requirements. No live game
or GPU is needed to compare archived bytes.

* **Package** — 18 private tests with no external comparison files.
  [Profiles, results and exact replay commands](observations/2026-12-12-prepared-package-tests.md) cover the original 14.
  On Windows the complete RJ menu passed 11. The three “only” rows
  require earlier motion profiles. All 14 passed with the listed inputs.
  The native balcony height is embedded in the test.
* **Mixed** — Parameterize. Use the generated scene or actor plus independent
  GOG evidence. **Native** — Research-only. Requires independent evidence
  alone. Neither class can regenerate the oracle from the viewer.
* **Python** — Parameterize. Use a matching isolated export and its
  [Python comparison files](formats/actor-diagnostic-sidecars.md#comparison-files-outside-runtime).
  The merged lighting may differ. The final package alone is insufficient.
* SCENE variables take menu.rjscene and its profile-specific siblings
  (placement, origins, effects and movement as relevant). ACTOR_FIXTURE
  takes menu.actor or isolated prince.actor. See the [preparation map](resource-preparation.md).
  Package production still requires private inputs. The original Package campaign
  audited the other 20 rows statically. Missing or unmatched captures block replay.
* S = prince-compare-stages.bin (512-byte rows), D = turn-decisions.tsv,
  T = prince-compare-select.txt. V = directory of prefixed .vb files
  with .particles (48-byte rows) and .descriptor (0x164 bytes) siblings.
  Multi-file capture variables take directories. Single stage S for rapid
  cadence is also directory-relative. Keep original clocks and order.

The [follow-up replay](observations/2026-12-12-independent-reference-validation.md)
qualified all 20 remaining rows on Windows. Mixed passed 12 of 13,
Native 4 of 5 and Python 2 of 2. Both fixtures::tests cases were
blocked by missing recordings. All other rows passed, including a
separate replay of the 14 Package cases. No category changed.
Use the linked observation for exact historical input sets, sampling,
measured values and Python regeneration. For this merged scene the
seven flight and particle scene tests also passed with only the scene,
leaf and the listed effect sibling. The Python rows use an isolated
actor with matching sheath. Keep references outside runtime packages.

| Exact module and function | Environment | Additional files or format | Class |
|---|---|---|---|
| `actor::tests::source_idle_native_rotations_and_sheath` | `REJADE_ACTOR_FIXTURE` | idle + sheath + idleposes | Mixed |
| `actor::tests::initial_blend_uses_last_evaluated_pose` | `REJADE_BLEND_SCENE` | Blend | Package |
| `actor::tests::converged_movement_retains_pose_history_across_reset` | `REJADE_BLEND_SCENE` | Blend | Package |
| `actor::tests::session_preserves_history_between_commands` | `REJADE_BLEND_SCENE` | Blend | Package |
| `balcony::tests::captured_schedule` | `REJADE_BALCONY_CONTACTS`, `REJADE_RETRY_CAPTURE` | Decoded FF000CB9 and SHA-256 verified targeted PC exit capture directory (integrator, primitive, attribution, records and stages) | Mixed |
| `balcony::tests::native_retry_positions` | `REJADE_BALCONY_CONTACTS`, `REJADE_CONTACT_RECORDS`, `REJADE_CONTACT_STAGES`, `REJADE_CONTACT_PRIMITIVES` | Decoded FF000CB9 plus matching records, stages and primitive streams from either sphere attribution or exit conditions | Mixed |
| `balcony::tests::side_retry_changes_motion_until_reset` | `REJADE_BALCONY_CONTACTS`, `REJADE_FULL_SCENE`, `REJADE_FULL_UI` | Decoded FF000CB9, Full scene and matching native UI | Package |
| `balcony::tests::native_balcony_faces` | `REJADE_BLEND_SCENE`, `REJADE_BALCONY_CONTACTS`, `REJADE_CONTACT_BRANCHES`, `REJADE_CONTACT_ATTRIBUTION`, `REJADE_CONTACT_RECORDS` | Blend, decoded FF000CB9, exit branches (256 B), sphere attribution (160 B), corrected object records (128 B) | Mixed |
| `actor::tests::source_grounded_balcony_upload` | `REJADE_BALCONY_SCENE` | Base | Package |
| `actor::tests::source_cached_sheath_matches_replay` | `REJADE_ACTOR_FIXTURE` | Actor + sheath | Package |
| `actor::tests::source_lighting_parity` | `REJADE_ACTOR_FIXTURE` | sheath + actorlight + lightingposes | Python |
| `actor::tests::source_receiver_origins_affect_only_mapped_colors` | `REJADE_ORIGIN_SCENE` | Base + actorlight + actororigins | Package |
| `actor::tests::source_pose_parity` | `REJADE_ACTOR_FIXTURE` | poses + matching optional sheath | Python |
| `actor::step::tests::original_continuous_walk_stop_restart_and_frame_rates` | `REJADE_WALK_SCENE` | Walk only | Package |
| `actor::step::tests::original_step_pause_terminal_and_reset` | `REJADE_STEP_SCENE` | Step only | Package |
| `actor::step::tests::original_eight_directions_equal_distance_and_no_turn_jump` | `REJADE_STEP_SCENE` | Step only | Package |
| `actor::step::blend::tests::original_pose_continuity_interruption_phase_and_timebase` | `REJADE_BLEND_SCENE` | Blend | Package |
| `actor::step::blend::tests::native_action16_weight_and_displacement` | `REJADE_ROOT_CAPTURE` | prince-root-stages.bin, 512 B rows | Native |
| `actor::step::blend::tests::rapid_transition_retains_pose_and_accumulated_position` | `REJADE_TURN_SCENE` | Rapid | Package |
| `actor::step::blend::tests::original_gpu_pelvis_removes_actor_trajectory` | `REJADE_TURN_SCENE` `REJADE_BODY_REFERENCE` | Rapid + body-reference.bin, 72 B rows | Mixed |
| `actor::step::blend::tests::running_loop_has_no_body_reset_or_double_translation` | `REJADE_TURN_SCENE` | Stationary | Package |
| `actor::step::blend::tests::release_inside_continuation_does_not_restart_running` | `REJADE_TURN_SCENE` | Moving | Package |
| `actor::step::release::tests::original_rates_and_exit_frames` | `REJADE_RELEASE_CAPTURE` | inputs.tsv, controller.bin (32 B), S | Native |
| `actor::step::release::tests::original_release_pose_and_presentation_independence` | `REJADE_RELEASE_SCENE` | Release | Package |
| `actor::step::turn::tests::native_stationary_decisions_and_root_rotation` | `REJADE_TURN_CAPTURE` `REJADE_TURN_SCENE` | Stationary + D + S | Mixed |
| `actor::step::turn::tests::original_turn_stop_and_continue_without_position_reset` | `REJADE_TURN_SCENE` | Stationary | Package |
| `actor::step::turn::tests::original_moving_selection_and_root` | `REJADE_MOVING_TURN_CAPTURE` `REJADE_TURN_SCENE` | Moving + D + S + T | Mixed |
| `actor::step::turn::tests::moving_turn_continuity_and_presentation_clock` | `REJADE_TURN_SCENE` | Moving | Package |
| `actor::step::turn::tests::captured_rapid_selection_and_rotation` | `REJADE_RAPID_CAPTURE` `REJADE_TURN_SCENE` | Rapid + D + S + T | Mixed |
| `actor::step::turn::tests::rapid_interrupts_bridge_and_resumes_without_release` | `REJADE_TURN_SCENE` | Rapid | Package |
| `actor::step::turn::tests::original_flat_run_cadence` | `REJADE_RAPID_CAPTURE` | S | Native |
| `fixtures::tests::native_fixture_chain` | `REJADE_FIXTURE_SCENE` `REJADE_FIXTURE_CAPTURE` | fixtures + hangfire-weights2-modifiers.bin (pairs of 800 B rows) + fixture-native-mesh.bin beside scene | Mixed |
| `fixtures::tests::native_fixture_clock` | `REJADE_FIXTURE_CLOCK` | fixture-sync-events.bin (36 B rows) | Native |
| `flight::tests::gog_turns` | `REJADE_FLIGHT_SCENE` `REJADE_FLIGHT_CAPTURES` | flight + flight-paths-all.bin (76 B rows) | Mixed |
| `flight::tests::gog_wings` | `REJADE_FLIGHT_SCENE` `REJADE_FLIGHT_CAPTURES` | flight + flight-study-all.bin (2452 B rows) | Mixed |
| `rain::tests::native_captured_vertices` | `REJADE_RAIN_CAPTURES` | V rain-v- | Native |
| `rain::tests::native_splash_corners` | `REJADE_SPLASH_CAPTURES` `REJADE_SPLASH_SCENE` | splash + V splash-draw- | Mixed |
| `rain::tests::native_bird_corners` | `REJADE_BIRD_SCENE` `REJADE_BIRD_CAPTURES` | birds + V birds-track- | Mixed |
| `rain::tests::native_pollen_draws` | `REJADE_POLLEN_SCENE` `REJADE_POLLEN_CAPTURES` | pollen + V pollen-native- | Mixed |
| `rain::tests::native_pollen_birth_and_motion` | `REJADE_POLLEN_SCENE` `REJADE_POLLEN_CAPTURES` | pollen + pollen-native-rng.bin + pollen-native-states.bin | Mixed |
| `rain::tests::native_fog_draws` | `REJADE_FOG_SCENE` `REJADE_FOG_CAPTURES` | fog + V fog-life- | Mixed |

## Complementary recovery and preparation run

After the 32-pass reference campaign, both missing recordings were
recovered. See [recovery and preparation](observations/2026-12-12-resource-preparation-reproducibility.md)
for the filenames, observed results and private staging rules. The two
fixture cases passed on historical and fresh inputs as applicable.
All 34 exact private tests passed separately from 94 public Rust tests.
The rebuilt menu matched 37 runtime binaries. This Windows run also
passed 398 PowerShell/C# checks and 239 Python tests. The 11 new
test_prepare_tsot.py cases cover graph and schema rejection, planning,
profiles, redirected paths, hashes, producer failures, missing outputs
and sprite path safety. They require no game files.

## Other evidence

Keep the three jade-assets examples (actor_continuity, actor_timing,
generated_light_parity) separate from pass counts. Record build profile,
hardware, frame counts and presentation waits for performance work.
Viewer smoke and interactive profile, resize and visual comparisons need
their own validation logs. tools/Show-MenuPrototype.ps1 and
Show-MenuSimulation.ps1 are manual previews. Treat `src/probe_*`, `inspect_*`,
`audit_*` and comparison scripts as research evidence until each has a
stable oracle. `tools/Invoke-NativeCameraAnalysis.ps1:52` invokes
`ReJadeCameraEntryPoints.java` on a snapshot. All 18 Java scripts are
research tools, not 18 passing tests. The recorded environment used Ghidra 12.1.4 and JDK 21.

Prefer suite labels and a fixture manifest over moving files. Consolidate
temporary directory handling and common launchers first. Check discovery
names and counts, preserve original thresholds and retain both synthetic
and independent negative controls. A visual smoke test cannot replace
a numerical comparison, nor can a Python exporter round trip establish native parity.
